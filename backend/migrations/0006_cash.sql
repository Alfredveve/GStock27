-- 0006 : caisse — sessions par caissier/dépôt, mouvements d'espèces (append-only).
-- Espèces attendues = Σ cash_movements.amount ; écart de clôture = compté − attendu.

CREATE TABLE cash_sessions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    status          TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    opening_float   NUMERIC NOT NULL CHECK (opening_float >= 0),
    opened_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_at       TIMESTAMPTZ,
    closed_by       UUID REFERENCES users (id) ON DELETE RESTRICT,
    expected_cash   NUMERIC,
    counted_cash    NUMERIC CHECK (counted_cash IS NULL OR counted_cash >= 0),
    difference      NUMERIC,
    closing_note    TEXT,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT cash_sessions_close_consistent CHECK (
        (status = 'closed') = (closed_at IS NOT NULL AND closed_by IS NOT NULL
                               AND expected_cash IS NOT NULL AND counted_cash IS NOT NULL
                               AND difference IS NOT NULL)
    ),
    CONSTRAINT cash_sessions_difference CHECK (difference IS NULL OR difference = counted_cash - expected_cash)
);
-- Un caissier n'a qu'une session ouverte à la fois.
CREATE UNIQUE INDEX cash_sessions_one_open_per_user ON cash_sessions (user_id) WHERE status = 'open';
CREATE INDEX cash_sessions_depot_idx ON cash_sessions (depot_id, opened_at);
CREATE TRIGGER cash_sessions_set_updated_at BEFORE UPDATE ON cash_sessions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE cash_movements (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    session_id      UUID NOT NULL REFERENCES cash_sessions (id) ON DELETE RESTRICT,
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    movement_type   TEXT NOT NULL CHECK (movement_type IN
                        ('opening_float', 'sale', 'refund', 'cash_in', 'cash_out')),
    amount          NUMERIC NOT NULL CHECK (amount <> 0),   -- signé : + entrée, − sortie
    reference_type  TEXT,
    reference_id    TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason          TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT cash_movements_sign CHECK (
        (movement_type IN ('opening_float', 'sale', 'cash_in') AND amount > 0)
        OR (movement_type IN ('refund', 'cash_out') AND amount < 0)
    )
);
CREATE INDEX cash_movements_session_idx ON cash_movements (session_id, id);
CREATE INDEX cash_movements_reference_idx ON cash_movements (reference_type, reference_id);

CREATE FUNCTION cash_movements_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'cash_movements est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER cash_movements_no_update_delete BEFORE UPDATE OR DELETE ON cash_movements
    FOR EACH ROW EXECUTE FUNCTION cash_movements_immutable();
CREATE TRIGGER cash_movements_no_truncate BEFORE TRUNCATE ON cash_movements
    FOR EACH STATEMENT EXECUTE FUNCTION cash_movements_immutable();

-- Rattachement des ventes à la session de caisse du vendeur.
ALTER TABLE sales ADD COLUMN cash_session_id UUID REFERENCES cash_sessions (id) ON DELETE RESTRICT;
CREATE INDEX sales_cash_session_idx ON sales (cash_session_id);
