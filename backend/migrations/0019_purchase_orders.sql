-- 0019 : commandes fournisseurs. Aucun effet stock / caisse / dette : seules les réceptions en ont,
-- via un achat normal lié (purchases.purchase_order_id) qui incrémente received_quantity dans la
-- même transaction. Numéro {code_dépôt}-BC{année}-{seq:06} via document_counters ('purchase_order').

CREATE TABLE purchase_orders (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number          TEXT NOT NULL UNIQUE,
    supplier_id     UUID NOT NULL REFERENCES suppliers (id) ON DELETE RESTRICT,
    status          TEXT NOT NULL DEFAULT 'open' CHECK (status IN
                        ('open', 'partially_received', 'received', 'closed', 'cancelled')),
    expected_date   DATE,
    total           NUMERIC NOT NULL CHECK (total >= 0),     -- estimatif (coûts prévus)
    notes           TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    closed_by       UUID REFERENCES users (id) ON DELETE RESTRICT,
    closed_at       TIMESTAMPTZ,
    close_reason    TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT purchase_orders_close_reason CHECK (
        status NOT IN ('closed', 'cancelled')
        OR (length(btrim(coalesce(close_reason, ''))) > 0 AND closed_by IS NOT NULL))
);
CREATE INDEX purchase_orders_depot_created_idx ON purchase_orders (depot_id, created_at);
CREATE INDEX purchase_orders_supplier_idx ON purchase_orders (supplier_id);
CREATE INDEX purchase_orders_updated_at_idx ON purchase_orders (updated_at);
CREATE TRIGGER purchase_orders_set_updated_at BEFORE UPDATE ON purchase_orders
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE purchase_order_lines (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    purchase_order_id   UUID NOT NULL REFERENCES purchase_orders (id) ON DELETE RESTRICT,
    line_no             INTEGER NOT NULL CHECK (line_no > 0),
    product_id          UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id        UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity            BIGINT NOT NULL CHECK (quantity > 0),
    received_quantity   BIGINT NOT NULL DEFAULT 0,
    unit_cost           NUMERIC NOT NULL CHECK (unit_cost >= 0),   -- coût prévu d'un conditionnement
    line_total          NUMERIC NOT NULL,
    CONSTRAINT purchase_order_lines_received CHECK (received_quantity BETWEEN 0 AND quantity),
    CONSTRAINT purchase_order_lines_total CHECK (line_total = unit_cost * quantity),
    UNIQUE (purchase_order_id, line_no),
    UNIQUE (purchase_order_id, packaging_id)
);

ALTER TABLE purchases ADD COLUMN purchase_order_id UUID REFERENCES purchase_orders (id) ON DELETE RESTRICT;
CREATE INDEX purchases_purchase_order_idx ON purchases (purchase_order_id) WHERE purchase_order_id IS NOT NULL;
ALTER TABLE purchase_lines ADD COLUMN purchase_order_line_id UUID
    REFERENCES purchase_order_lines (id) ON DELETE RESTRICT;
