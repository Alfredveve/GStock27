-- 0011 : consignes / emballages (casiers, bouteilles consignées…).
-- Composition : chaque conditionnement déclare les emballages consignés qu'il contient
-- (casier de bière 24 → 1 casier + 24 bouteilles ; bouteille → 1 bouteille ; carton/pack perdu → rien).
-- Suivi en quantités : vides présents au dépôt, emballages détenus par les clients,
-- emballages dus aux fournisseurs. Journal append-only container_movements.

CREATE TABLE containers (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code            TEXT NOT NULL CHECK (btrim(code) <> ''),
    name            TEXT NOT NULL CHECK (btrim(name) <> ''),
    deposit_price   NUMERIC NOT NULL DEFAULT 0 CHECK (deposit_price >= 0),  -- valeur de consigne unitaire
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX containers_code_uniq ON containers (lower(code));
CREATE TRIGGER containers_set_updated_at BEFORE UPDATE ON containers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE packaging_containers (
    packaging_id    UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    container_id    UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    quantity        INTEGER NOT NULL CHECK (quantity > 0),
    PRIMARY KEY (packaging_id, container_id)
);
CREATE INDEX packaging_containers_container_idx ON packaging_containers (container_id);

-- Vides présents au dépôt.
CREATE TABLE container_stock (
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    container_id    UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    quantity        BIGINT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (depot_id, container_id)
);
CREATE TRIGGER container_stock_set_updated_at BEFORE UPDATE ON container_stock
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Emballages détenus par un client (à rendre).
CREATE TABLE customer_containers (
    customer_id     UUID NOT NULL REFERENCES customers (id) ON DELETE RESTRICT,
    container_id    UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    quantity        BIGINT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (customer_id, container_id)
);
CREATE TRIGGER customer_containers_set_updated_at BEFORE UPDATE ON customer_containers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Emballages dus à un fournisseur (à lui rendre).
CREATE TABLE supplier_containers (
    supplier_id     UUID NOT NULL REFERENCES suppliers (id) ON DELETE RESTRICT,
    container_id    UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    quantity        BIGINT NOT NULL DEFAULT 0 CHECK (quantity >= 0),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (supplier_id, container_id)
);
CREATE TRIGGER supplier_containers_set_updated_at BEFORE UPDATE ON supplier_containers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Journal : empty_delta = variation des vides du dépôt ; party_delta = variation du solde du tiers.
--   customer_out    : 0 / +n client      (emballages partis pleins chez le client)
--   customer_return : +n / −n client     (vides rendus par le client)
--   supplier_in     : 0 / +n fournisseur (emballages reçus pleins du fournisseur)
--   supplier_return : −n / −n fournisseur(vides rendus au fournisseur)
--   adjustment      : ±n / 0             (casse, stock initial, correction)
CREATE TABLE container_movements (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    operation_id    UUID NOT NULL,
    depot_id        UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    container_id    UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    movement_type   TEXT NOT NULL CHECK (movement_type IN
                        ('customer_out', 'customer_return', 'supplier_in', 'supplier_return', 'adjustment')),
    empty_delta     BIGINT NOT NULL,
    party_delta     BIGINT NOT NULL,
    customer_id     UUID REFERENCES customers (id) ON DELETE RESTRICT,
    supplier_id     UUID REFERENCES suppliers (id) ON DELETE RESTRICT,
    reference_type  TEXT,
    reference_id    TEXT,
    user_id         UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason          TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT container_movements_nonzero CHECK (empty_delta <> 0 OR party_delta <> 0),
    CONSTRAINT container_movements_party CHECK (
        (movement_type IN ('customer_out', 'customer_return') AND customer_id IS NOT NULL AND supplier_id IS NULL)
        OR (movement_type IN ('supplier_in', 'supplier_return') AND supplier_id IS NOT NULL AND customer_id IS NULL)
        OR (movement_type = 'adjustment' AND customer_id IS NULL AND supplier_id IS NULL AND party_delta = 0)
    )
);
CREATE INDEX container_movements_depot_idx ON container_movements (depot_id, id);
CREATE INDEX container_movements_customer_idx ON container_movements (customer_id, id) WHERE customer_id IS NOT NULL;
CREATE INDEX container_movements_supplier_idx ON container_movements (supplier_id, id) WHERE supplier_id IS NOT NULL;

CREATE FUNCTION container_movements_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'container_movements est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;
CREATE TRIGGER container_movements_no_update_delete BEFORE UPDATE OR DELETE ON container_movements
    FOR EACH ROW EXECUTE FUNCTION container_movements_immutable();
CREATE TRIGGER container_movements_no_truncate BEFORE TRUNCATE ON container_movements
    FOR EACH STATEMENT EXECUTE FUNCTION container_movements_immutable();
