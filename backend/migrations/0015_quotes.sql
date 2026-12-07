-- Devis : prix et remises figés à l'émission (garantis jusqu'à `valid_until` inclus), sans
-- effet sur le stock ni la caisse. Transformé une seule fois en vente (`sale_id`).
CREATE TABLE quotes (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id       UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number         TEXT NOT NULL UNIQUE,
    user_id        UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    customer_id    UUID REFERENCES customers (id) ON DELETE RESTRICT,
    price_type     TEXT NOT NULL CHECK (price_type IN ('retail', 'wholesale')),
    status         TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'converted', 'cancelled')),
    valid_until    DATE NOT NULL,
    subtotal       NUMERIC NOT NULL CHECK (subtotal >= 0),
    discount_total NUMERIC NOT NULL DEFAULT 0 CHECK (discount_total >= 0),
    total          NUMERIC NOT NULL CHECK (total >= 0),
    notes          TEXT,
    sale_id        UUID UNIQUE REFERENCES sales (id) ON DELETE RESTRICT,
    closed_by      UUID REFERENCES users (id) ON DELETE RESTRICT,
    closed_at      TIMESTAMPTZ,
    cancel_reason  TEXT,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT quotes_total_consistent CHECK (total = subtotal - discount_total),
    CONSTRAINT quotes_converted_has_sale CHECK ((status = 'converted') = (sale_id IS NOT NULL)),
    CONSTRAINT quotes_cancel_reason CHECK (
        status <> 'cancelled' OR length(btrim(coalesce(cancel_reason, ''))) > 0)
);
CREATE INDEX quotes_depot_created_idx ON quotes (depot_id, created_at);
CREATE INDEX quotes_customer_idx ON quotes (customer_id);
CREATE INDEX quotes_updated_at_idx ON quotes (updated_at);
CREATE TRIGGER quotes_set_updated_at BEFORE UPDATE ON quotes
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE quote_lines (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    quote_id     UUID NOT NULL REFERENCES quotes (id) ON DELETE RESTRICT,
    line_no      INTEGER NOT NULL CHECK (line_no > 0),
    product_id   UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity     BIGINT NOT NULL CHECK (quantity > 0),
    unit_price   NUMERIC NOT NULL CHECK (unit_price >= 0),
    discount     NUMERIC NOT NULL DEFAULT 0 CHECK (discount >= 0),
    line_total   NUMERIC NOT NULL CHECK (line_total >= 0),
    UNIQUE (quote_id, line_no),
    CONSTRAINT quote_lines_total_consistent CHECK (line_total = unit_price * quantity - discount)
);
