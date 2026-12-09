-- 0021 : trésorerie = comptes (coffre par dépôt, comptes bancaires) et registre en ajout seul.
-- Solde = Σ mouvements, stocké dans treasury_accounts.balance (≥ 0) et modifié uniquement sous
-- verrou par treasury_service::post. Caisse ↔ coffre : fond à l'ouverture, compté à la clôture,
-- apports/retraits. Dépenses catégorisées payées depuis un compte.

CREATE TABLE treasury_accounts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind            TEXT NOT NULL CHECK (kind IN ('safe', 'bank')),
    depot_id        UUID UNIQUE REFERENCES depots (id) ON DELETE RESTRICT,
    name            TEXT NOT NULL,
    bank_name       TEXT,
    account_number  TEXT,
    balance         NUMERIC NOT NULL DEFAULT 0 CHECK (balance >= 0),
    is_active       BOOLEAN NOT NULL DEFAULT true,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT treasury_accounts_safe_depot CHECK ((kind = 'safe') = (depot_id IS NOT NULL))
);
CREATE TRIGGER treasury_accounts_set_updated_at BEFORE UPDATE ON treasury_accounts
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

INSERT INTO treasury_accounts (kind, depot_id, name)
SELECT 'safe', id, 'Coffre ' || code FROM depots;

CREATE TABLE treasury_movements (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account_id      UUID NOT NULL REFERENCES treasury_accounts (id) ON DELETE RESTRICT,
    movement_type   TEXT NOT NULL CHECK (movement_type IN
                        ('session_open', 'session_close', 'cash_in', 'cash_out', 'transfer_out',
                         'transfer_in', 'expense', 'expense_reversal', 'bank_in', 'bank_out',
                         'adjustment')),
    amount          NUMERIC NOT NULL CHECK (amount <> 0),   -- signé : + entrée, − sortie
    balance_after   NUMERIC NOT NULL CHECK (balance_after >= 0),
    reference_type  TEXT,
    reference_id    TEXT,
    transfer_id     UUID,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason          TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT treasury_movements_sign CHECK (
        (movement_type IN ('session_close', 'cash_out', 'transfer_in', 'expense_reversal', 'bank_in')
            AND amount > 0)
        OR (movement_type IN ('session_open', 'cash_in', 'transfer_out', 'expense', 'bank_out')
            AND amount < 0)
        OR movement_type = 'adjustment'
    )
);
CREATE INDEX treasury_movements_account_idx ON treasury_movements (account_id, id);
CREATE INDEX treasury_movements_reference_idx ON treasury_movements (reference_type, reference_id);
CREATE INDEX treasury_movements_transfer_idx ON treasury_movements (transfer_id)
    WHERE transfer_id IS NOT NULL;

CREATE FUNCTION treasury_movements_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'treasury_movements est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER treasury_movements_no_update_delete BEFORE UPDATE OR DELETE ON treasury_movements
    FOR EACH ROW EXECUTE FUNCTION treasury_movements_immutable();
CREATE TRIGGER treasury_movements_no_truncate BEFORE TRUNCATE ON treasury_movements
    FOR EACH STATEMENT EXECUTE FUNCTION treasury_movements_immutable();

-- ------------------------------------ Dépenses ------------------------------------

CREATE TABLE expense_categories (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL UNIQUE,
    is_active   BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TRIGGER expense_categories_set_updated_at BEFORE UPDATE ON expense_categories
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
INSERT INTO expense_categories (name) VALUES
    ('Loyer'), ('Salaires'), ('Carburant'), ('Électricité / eau'), ('Transport'),
    ('Entretien'), ('Fournitures'), ('Taxes'), ('Divers');

-- Numéro {code_dépôt}-DE{année}-{seq:06} via document_counters ('expense').
CREATE TABLE expenses (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    number          TEXT NOT NULL UNIQUE,
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    account_id      UUID NOT NULL REFERENCES treasury_accounts (id) ON DELETE RESTRICT,
    category_id     UUID NOT NULL REFERENCES expense_categories (id) ON DELETE RESTRICT,
    amount          NUMERIC NOT NULL CHECK (amount > 0),
    payee           TEXT NOT NULL,
    reason          TEXT NOT NULL,
    receipt_ref     TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    status          TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'cancelled')),
    cancelled_at    TIMESTAMPTZ,
    cancelled_by    UUID REFERENCES users (id) ON DELETE RESTRICT,
    cancel_reason   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT expenses_cancel_consistent CHECK (
        (status = 'cancelled') = (cancelled_at IS NOT NULL AND cancelled_by IS NOT NULL
                                  AND cancel_reason IS NOT NULL)
    )
);
CREATE INDEX expenses_depot_idx ON expenses (depot_id, created_at);
CREATE TRIGGER expenses_set_updated_at BEFORE UPDATE ON expenses
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
