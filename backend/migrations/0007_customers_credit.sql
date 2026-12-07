-- 0007 : clients, vente à crédit, grand livre client (créances), règlements.
-- balance = Σ customer_ledger.amount (montant dû par le client ; négatif = avoir).

CREATE TABLE customers (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code          TEXT NOT NULL CHECK (btrim(code) <> ''),
    name          TEXT NOT NULL CHECK (btrim(name) <> ''),
    phone         TEXT,
    address       TEXT,
    -- 0 = pas de crédit autorisé.
    credit_limit  NUMERIC NOT NULL DEFAULT 0 CHECK (credit_limit >= 0),
    balance       NUMERIC NOT NULL DEFAULT 0,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX customers_code_uniq ON customers (lower(code));
CREATE INDEX customers_name_idx ON customers (lower(name) text_pattern_ops);
CREATE INDEX customers_phone_idx ON customers (phone);
CREATE INDEX customers_updated_at_idx ON customers (updated_at);
CREATE TRIGGER customers_set_updated_at BEFORE UPDATE ON customers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE customer_ledger (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    customer_id     UUID NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    entry_type      TEXT NOT NULL CHECK (entry_type IN ('sale_credit', 'payment', 'sale_cancel')),
    amount          NUMERIC NOT NULL CHECK (amount <> 0),   -- + augmente la dette, − la réduit
    payment_method  TEXT CHECK (payment_method IS NULL OR payment_method IN
                        ('cash', 'mobile_money', 'card', 'bank_transfer')),
    reference_type  TEXT,
    reference_id    TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    note            TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT customer_ledger_sign CHECK (
        (entry_type = 'sale_credit' AND amount > 0)
        OR (entry_type IN ('payment', 'sale_cancel') AND amount < 0)
    ),
    CONSTRAINT customer_ledger_payment_method CHECK ((entry_type = 'payment') = (payment_method IS NOT NULL))
);
CREATE INDEX customer_ledger_customer_idx ON customer_ledger (customer_id, id);
CREATE INDEX customer_ledger_reference_idx ON customer_ledger (reference_type, reference_id);

CREATE FUNCTION customer_ledger_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'customer_ledger est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER customer_ledger_no_update_delete BEFORE UPDATE OR DELETE ON customer_ledger
    FOR EACH ROW EXECUTE FUNCTION customer_ledger_immutable();
CREATE TRIGGER customer_ledger_no_truncate BEFORE TRUNCATE ON customer_ledger
    FOR EACH STATEMENT EXECUTE FUNCTION customer_ledger_immutable();

-- Ventes : client facultatif ; nouveau mode de paiement « credit ».
ALTER TABLE sales ADD COLUMN customer_id UUID REFERENCES customers (id) ON DELETE RESTRICT;
CREATE INDEX sales_customer_idx ON sales (customer_id);
ALTER TABLE sale_payments DROP CONSTRAINT sale_payments_method_check;
ALTER TABLE sale_payments ADD CONSTRAINT sale_payments_method_check
    CHECK (method IN ('cash', 'mobile_money', 'card', 'bank_transfer', 'credit'));

-- Caisse : encaissement des règlements clients en espèces.
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_movement_type_check;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_movement_type_check CHECK (movement_type IN
    ('opening_float', 'sale', 'refund', 'cash_in', 'cash_out', 'customer_payment'));
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_sign;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_sign CHECK (
    (movement_type IN ('opening_float', 'sale', 'cash_in', 'customer_payment') AND amount > 0)
    OR (movement_type IN ('refund', 'cash_out') AND amount < 0)
);
