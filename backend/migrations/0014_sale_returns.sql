-- Retours partiels de vente : lignes retournées (remise en stock facultative), remboursement
-- espèces / avoir client / hors caisse. La somme des retours d'une ligne ne dépasse jamais la ligne.
CREATE TABLE sale_returns (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sale_id            UUID NOT NULL REFERENCES sales (id) ON DELETE RESTRICT,
    depot_id           UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number             TEXT NOT NULL UNIQUE,
    user_id            UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason             TEXT NOT NULL CHECK (length(btrim(reason)) > 0),
    refund_method      TEXT NOT NULL CHECK (refund_method IN ('cash', 'credit', 'other')),
    refund_total       NUMERIC NOT NULL CHECK (refund_total >= 0),
    cost_total         NUMERIC NOT NULL CHECK (cost_total >= 0),
    stock_operation_id UUID NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sale_returns_sale_idx ON sale_returns (sale_id);
CREATE INDEX sale_returns_depot_created_idx ON sale_returns (depot_id, created_at);
CREATE TRIGGER sale_returns_set_updated_at BEFORE UPDATE ON sale_returns
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE sale_return_lines (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    return_id     UUID NOT NULL REFERENCES sale_returns (id) ON DELETE RESTRICT,
    sale_line_id  UUID NOT NULL REFERENCES sale_lines (id) ON DELETE RESTRICT,
    line_no       INTEGER NOT NULL CHECK (line_no > 0),
    product_id    UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id  UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity      BIGINT NOT NULL CHECK (quantity > 0),
    quantity_base BIGINT NOT NULL CHECK (quantity_base > 0),
    restocked     BOOLEAN NOT NULL,
    refund_amount NUMERIC NOT NULL CHECK (refund_amount >= 0),
    cost_amount   NUMERIC NOT NULL CHECK (cost_amount >= 0),
    UNIQUE (return_id, line_no),
    UNIQUE (return_id, sale_line_id)
);
CREATE INDEX sale_return_lines_sale_line_idx ON sale_return_lines (sale_line_id);

ALTER TABLE sale_lines ADD COLUMN returned_quantity BIGINT NOT NULL DEFAULT 0;
ALTER TABLE sale_lines ADD CONSTRAINT sale_lines_returned_range
    CHECK (returned_quantity >= 0 AND returned_quantity <= quantity);

-- Avoir client sur retour (montant négatif : réduit la dette ou crée un avoir).
ALTER TABLE customer_ledger DROP CONSTRAINT customer_ledger_entry_type_check;
ALTER TABLE customer_ledger ADD CONSTRAINT customer_ledger_entry_type_check
    CHECK (entry_type IN ('sale_credit', 'payment', 'sale_cancel', 'sale_return'));
ALTER TABLE customer_ledger DROP CONSTRAINT customer_ledger_sign;
ALTER TABLE customer_ledger ADD CONSTRAINT customer_ledger_sign CHECK (
    (entry_type = 'sale_credit' AND amount > 0)
    OR (entry_type IN ('payment', 'sale_cancel', 'sale_return') AND amount < 0)
);
