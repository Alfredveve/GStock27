-- 0008 : fournisseurs, achats réceptionnés (entrée de stock au coût réel), dettes fournisseurs.
-- suppliers.balance = Σ supplier_ledger.amount (montant dû AU fournisseur ; négatif = avance).

CREATE TABLE suppliers (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code        TEXT NOT NULL CHECK (btrim(code) <> ''),
    name        TEXT NOT NULL CHECK (btrim(name) <> ''),
    phone       TEXT,
    address     TEXT,
    balance     NUMERIC NOT NULL DEFAULT 0,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX suppliers_code_uniq ON suppliers (lower(code));
CREATE INDEX suppliers_updated_at_idx ON suppliers (updated_at);
CREATE TRIGGER suppliers_set_updated_at BEFORE UPDATE ON suppliers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE supplier_ledger (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    supplier_id     UUID NOT NULL REFERENCES suppliers (id) ON DELETE RESTRICT,
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    entry_type      TEXT NOT NULL CHECK (entry_type IN ('purchase', 'payment')),
    amount          NUMERIC NOT NULL CHECK (amount <> 0),   -- + augmente la dette, − la réduit
    payment_method  TEXT CHECK (payment_method IS NULL OR payment_method IN
                        ('cash', 'mobile_money', 'card', 'bank_transfer')),
    reference_type  TEXT,
    reference_id    TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    note            TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT supplier_ledger_sign CHECK (
        (entry_type = 'purchase' AND amount > 0) OR (entry_type = 'payment' AND amount < 0)
    ),
    CONSTRAINT supplier_ledger_payment_method CHECK ((entry_type = 'payment') = (payment_method IS NOT NULL))
);
CREATE INDEX supplier_ledger_supplier_idx ON supplier_ledger (supplier_id, id);
CREATE INDEX supplier_ledger_reference_idx ON supplier_ledger (reference_type, reference_id);

CREATE FUNCTION supplier_ledger_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'supplier_ledger est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER supplier_ledger_no_update_delete BEFORE UPDATE OR DELETE ON supplier_ledger
    FOR EACH ROW EXECUTE FUNCTION supplier_ledger_immutable();
CREATE TRIGGER supplier_ledger_no_truncate BEFORE TRUNCATE ON supplier_ledger
    FOR EACH STATEMENT EXECUTE FUNCTION supplier_ledger_immutable();

-- Achat réceptionné : numéro {code_dépôt}-A{année}-{seq:06} via document_counters ('purchase').
CREATE TABLE purchases (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id            UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number              TEXT NOT NULL UNIQUE,
    supplier_id         UUID NOT NULL REFERENCES suppliers (id) ON DELETE RESTRICT,
    supplier_reference  TEXT,                       -- n° de facture / BL fournisseur
    status              TEXT NOT NULL DEFAULT 'received' CHECK (status IN ('received')),
    total               NUMERIC NOT NULL CHECK (total >= 0),
    paid_total          NUMERIC NOT NULL DEFAULT 0 CHECK (paid_total >= 0 AND paid_total <= total),
    user_id             UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    stock_operation_id  UUID NOT NULL,
    notes               TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX purchases_depot_created_idx ON purchases (depot_id, created_at);
CREATE INDEX purchases_supplier_idx ON purchases (supplier_id);
CREATE TRIGGER purchases_set_updated_at BEFORE UPDATE ON purchases
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE purchase_lines (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    purchase_id     UUID NOT NULL REFERENCES purchases (id) ON DELETE RESTRICT,
    line_no         INTEGER NOT NULL CHECK (line_no > 0),
    product_id      UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id    UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity        BIGINT NOT NULL CHECK (quantity > 0),
    quantity_base   BIGINT NOT NULL CHECK (quantity_base > 0),
    unit_cost       NUMERIC NOT NULL CHECK (unit_cost >= 0),     -- coût d'un conditionnement
    line_total      NUMERIC NOT NULL,
    CONSTRAINT purchase_lines_total CHECK (line_total = unit_cost * quantity),
    UNIQUE (purchase_id, line_no)
);

-- Caisse : règlements fournisseurs en espèces (sortie).
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_movement_type_check;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_movement_type_check CHECK (movement_type IN
    ('opening_float', 'sale', 'refund', 'cash_in', 'cash_out', 'customer_payment', 'supplier_payment'));
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_sign;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_sign CHECK (
    (movement_type IN ('opening_float', 'sale', 'cash_in', 'customer_payment') AND amount > 0)
    OR (movement_type IN ('refund', 'cash_out', 'supplier_payment') AND amount < 0)
);
