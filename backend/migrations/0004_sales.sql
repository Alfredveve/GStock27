-- 0004 : ventes POS (comptant), lignes, paiements, numérotation des documents.
-- Montants NUMERIC sans précision (pas d'arrondi silencieux), validés côté application.

-- Compteurs de numérotation par dépôt / type de document / période (année).
CREATE TABLE document_counters (
    depot_id    UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    doc_type    TEXT NOT NULL,
    period      INTEGER NOT NULL,
    last_value  BIGINT NOT NULL CHECK (last_value > 0),
    PRIMARY KEY (depot_id, doc_type, period)
);

CREATE TABLE sales (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number          TEXT NOT NULL UNIQUE,
    seller_id       UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    price_type      TEXT NOT NULL CHECK (price_type IN ('retail', 'wholesale')),
    status          TEXT NOT NULL DEFAULT 'completed' CHECK (status IN ('completed', 'cancelled')),
    subtotal        NUMERIC NOT NULL CHECK (subtotal >= 0),
    discount_total  NUMERIC NOT NULL DEFAULT 0 CHECK (discount_total >= 0),
    total           NUMERIC NOT NULL CHECK (total >= 0),
    paid_total      NUMERIC NOT NULL CHECK (paid_total >= 0),
    change_due      NUMERIC NOT NULL DEFAULT 0 CHECK (change_due >= 0),
    -- Coût de revient (CUMP au moment de la vente) : marge = total - cost_total.
    cost_total      NUMERIC NOT NULL DEFAULT 0 CHECK (cost_total >= 0),
    stock_operation_id UUID,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT sales_total_consistent CHECK (total = subtotal - discount_total),
    CONSTRAINT sales_fully_paid CHECK (paid_total = total + change_due)
);
CREATE INDEX sales_depot_created_idx ON sales (depot_id, created_at);
CREATE INDEX sales_seller_idx ON sales (seller_id, created_at);
CREATE INDEX sales_updated_at_idx ON sales (updated_at);
CREATE TRIGGER sales_set_updated_at BEFORE UPDATE ON sales
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE sale_lines (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sale_id        UUID NOT NULL REFERENCES sales (id) ON DELETE RESTRICT,
    line_no        INTEGER NOT NULL CHECK (line_no > 0),
    product_id     UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id   UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity       BIGINT NOT NULL CHECK (quantity > 0),
    quantity_base  BIGINT NOT NULL CHECK (quantity_base > 0),
    unit_price     NUMERIC NOT NULL CHECK (unit_price >= 0),
    discount       NUMERIC NOT NULL DEFAULT 0 CHECK (discount >= 0),
    line_total     NUMERIC NOT NULL CHECK (line_total >= 0),
    cost_amount    NUMERIC NOT NULL DEFAULT 0 CHECK (cost_amount >= 0),
    UNIQUE (sale_id, line_no),
    CONSTRAINT sale_lines_total_consistent CHECK (line_total = unit_price * quantity - discount)
);
CREATE INDEX sale_lines_product_idx ON sale_lines (product_id);

CREATE TABLE sale_payments (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sale_id    UUID NOT NULL REFERENCES sales (id) ON DELETE RESTRICT,
    method     TEXT NOT NULL CHECK (method IN ('cash', 'mobile_money', 'card', 'bank_transfer')),
    amount     NUMERIC NOT NULL CHECK (amount > 0),
    reference  TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sale_payments_sale_idx ON sale_payments (sale_id);
