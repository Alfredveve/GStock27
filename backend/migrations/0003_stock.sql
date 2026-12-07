-- 0003 : stock par dépôt, mouvements (append-only), idempotence des opérations offline.
--
-- Modèle :
--  * stock_items    : une ligne par (dépôt, produit) — verrou de sérialisation (FOR UPDATE),
--                     total consolidé en unité de base, valeur du stock, seuil d'alerte.
--  * stock_balances : stock physique par conditionnement (ex. 10 casiers + 5 bouteilles).
--                     Invariant : stock_items.quantity_base = Σ quantity × units_per_package.
--  * stock_value    : valeur totale exacte (NUMERIC). CUMP = stock_value / quantity_base,
--                     calculé à la lecture : aucune division lors des entrées.

CREATE TABLE stock_items (
    depot_id           UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    product_id         UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    quantity_base      BIGINT NOT NULL DEFAULT 0 CHECK (quantity_base >= 0),
    stock_value        NUMERIC NOT NULL DEFAULT 0 CHECK (stock_value >= 0),
    min_quantity_base  BIGINT CHECK (min_quantity_base IS NULL OR min_quantity_base >= 0),
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (depot_id, product_id),
    -- Plus de stock => plus de valeur (évite une valeur résiduelle orpheline).
    CONSTRAINT stock_items_empty_has_no_value CHECK (quantity_base > 0 OR stock_value = 0)
);
CREATE INDEX stock_items_product_idx ON stock_items (product_id);
CREATE INDEX stock_items_updated_at_idx ON stock_items (updated_at);
CREATE TRIGGER stock_items_set_updated_at BEFORE UPDATE ON stock_items
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE stock_balances (
    depot_id      UUID NOT NULL,
    product_id    UUID NOT NULL,
    packaging_id  UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    quantity      BIGINT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (depot_id, packaging_id),
    FOREIGN KEY (depot_id, product_id) REFERENCES stock_items (depot_id, product_id) ON DELETE RESTRICT
);
CREATE INDEX stock_balances_item_idx ON stock_balances (depot_id, product_id);
CREATE TRIGGER stock_balances_set_updated_at BEFORE UPDATE ON stock_balances
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE stock_movements (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    operation_id    UUID NOT NULL,          -- regroupe les lignes d'une même opération
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    product_id      UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    packaging_id    UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    movement_type   TEXT NOT NULL CHECK (movement_type IN (
                        'adjustment', 'unpack', 'receipt', 'sale', 'sale_return',
                        'purchase_return', 'transfer_in', 'transfer_out', 'inventory')),
    quantity        BIGINT NOT NULL CHECK (quantity <> 0),   -- en conditionnements, signé
    quantity_base   BIGINT NOT NULL CHECK (quantity_base <> 0),
    value_delta     NUMERIC NOT NULL DEFAULT 0,               -- variation exacte de stock_value
    reference_type  TEXT,
    reference_id    TEXT,
    user_id         UUID REFERENCES users (id) ON DELETE RESTRICT,
    reason          TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT stock_movements_same_sign CHECK (sign(quantity) = sign(quantity_base))
);
CREATE INDEX stock_movements_item_idx ON stock_movements (depot_id, product_id, created_at);
CREATE INDEX stock_movements_operation_idx ON stock_movements (operation_id);
CREATE INDEX stock_movements_reference_idx ON stock_movements (reference_type, reference_id);

CREATE FUNCTION stock_movements_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'stock_movements est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER stock_movements_no_update_delete BEFORE UPDATE OR DELETE ON stock_movements
    FOR EACH ROW EXECUTE FUNCTION stock_movements_immutable();
CREATE TRIGGER stock_movements_no_truncate BEFORE TRUNCATE ON stock_movements
    FOR EACH STATEMENT EXECUTE FUNCTION stock_movements_immutable();

-- Idempotence : un client (offline) rejoue une opération avec la même clé => même réponse.
CREATE TABLE idempotency_keys (
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    key         TEXT NOT NULL CHECK (length(key) BETWEEN 8 AND 100),
    scope       TEXT NOT NULL,
    request     JSONB NOT NULL,
    response    JSONB,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, key)
);
CREATE INDEX idempotency_keys_created_at_idx ON idempotency_keys (created_at);
