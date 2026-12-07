-- 0010 : inventaires physiques par dépôt. Comptage par conditionnement ; le stock théorique est
-- figé à chaque saisie (expected_quantity) et la validation applique l'écart compté − figé au
-- stock courant (mouvements 'inventory'). Conditionnements non comptés : inchangés.
-- Numéro {code_dépôt}-I{année}-{seq:06}.

CREATE TABLE inventories (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id            UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    number              TEXT NOT NULL UNIQUE,
    status              TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'validated', 'cancelled')),
    notes               TEXT,
    opened_by           UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    opened_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    closed_by           UUID REFERENCES users (id) ON DELETE RESTRICT,
    closed_at           TIMESTAMPTZ,
    close_reason        TEXT,
    stock_operation_id  UUID,
    value_delta         NUMERIC,                   -- écart de valeur total (validé)
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT inventories_closed CHECK (
        (status = 'open') = (closed_at IS NULL AND closed_by IS NULL)
    ),
    CONSTRAINT inventories_validated CHECK (
        (status = 'validated') = (stock_operation_id IS NOT NULL AND value_delta IS NOT NULL)
    )
);
-- Un seul inventaire ouvert par dépôt.
CREATE UNIQUE INDEX inventories_one_open_per_depot ON inventories (depot_id) WHERE status = 'open';
CREATE INDEX inventories_depot_created_idx ON inventories (depot_id, created_at);
CREATE TRIGGER inventories_set_updated_at BEFORE UPDATE ON inventories
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE inventory_lines (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    inventory_id        UUID NOT NULL REFERENCES inventories (id) ON DELETE RESTRICT,
    product_id          UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id        UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    expected_quantity   BIGINT NOT NULL CHECK (expected_quantity >= 0),  -- théorique figé à la saisie
    counted_quantity    BIGINT NOT NULL CHECK (counted_quantity >= 0),
    unit_cost           NUMERIC CHECK (unit_cost IS NULL OR unit_cost >= 0), -- valorisation d'un surplus
    value_delta         NUMERIC,                                         -- fixé à la validation
    counted_by          UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (inventory_id, packaging_id)
);
CREATE TRIGGER inventory_lines_set_updated_at BEFORE UPDATE ON inventory_lines
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
