-- 0002 : catalogue — catégories, produits/services, conditionnements avec prix.
-- Unité de base = conditionnement `is_base` (facteur 1). Le stock sera consolidé dans cette unité.
-- Prix en NUMERIC sans précision fixe : NUMERIC(p,s) arrondirait silencieusement à l'insertion ;
-- l'échelle maximale (4 décimales) est validée côté application et rejetée si dépassée.

CREATE TABLE categories (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL CHECK (btrim(name) <> ''),
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX categories_name_uniq ON categories (lower(name));
CREATE INDEX categories_updated_at_idx ON categories (updated_at);
CREATE TRIGGER categories_set_updated_at BEFORE UPDATE ON categories
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE products (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku           TEXT NOT NULL CHECK (btrim(sku) <> ''),
    name          TEXT NOT NULL CHECK (btrim(name) <> ''),
    category_id   UUID REFERENCES categories (id) ON DELETE RESTRICT,
    kind          TEXT NOT NULL DEFAULT 'product' CHECK (kind IN ('product', 'service')),
    is_alcoholic  BOOLEAN NOT NULL DEFAULT FALSE,
    -- Les services ne sont pas stockés.
    track_stock   BOOLEAN NOT NULL DEFAULT TRUE,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT products_service_no_stock CHECK (kind = 'product' OR NOT track_stock)
);
CREATE UNIQUE INDEX products_sku_uniq ON products (lower(sku));
CREATE INDEX products_category_idx ON products (category_id);
CREATE INDEX products_name_idx ON products (lower(name) text_pattern_ops);
CREATE INDEX products_updated_at_idx ON products (updated_at);
CREATE TRIGGER products_set_updated_at BEFORE UPDATE ON products
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Conditionnements : bouteille (base, 1), pack (6), carton (12), casier (24)...
CREATE TABLE product_packagings (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id         UUID NOT NULL REFERENCES products (id) ON DELETE RESTRICT,
    name               TEXT NOT NULL CHECK (btrim(name) <> ''),
    -- Nombre d'unités de base contenues (1 pour l'unité de base).
    units_per_package  INTEGER NOT NULL CHECK (units_per_package > 0),
    is_base            BOOLEAN NOT NULL DEFAULT FALSE,
    barcode            TEXT CHECK (barcode IS NULL OR btrim(barcode) <> ''),
    price_retail       NUMERIC CHECK (price_retail IS NULL OR price_retail >= 0),
    price_wholesale    NUMERIC CHECK (price_wholesale IS NULL OR price_wholesale >= 0),
    is_sellable        BOOLEAN NOT NULL DEFAULT TRUE,
    is_purchasable     BOOLEAN NOT NULL DEFAULT TRUE,
    is_active          BOOLEAN NOT NULL DEFAULT TRUE,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT packagings_base_is_unit CHECK (is_base = (units_per_package = 1)),
    CONSTRAINT packagings_base_active CHECK (NOT is_base OR is_active)
);
-- Exactement une unité de base par produit (le « au moins une » est garanti par le service).
CREATE UNIQUE INDEX packagings_one_base_per_product ON product_packagings (product_id) WHERE is_base;
CREATE UNIQUE INDEX packagings_name_uniq ON product_packagings (product_id, lower(name));
CREATE UNIQUE INDEX packagings_barcode_uniq ON product_packagings (barcode) WHERE barcode IS NOT NULL;
CREATE INDEX packagings_updated_at_idx ON product_packagings (updated_at);
CREATE TRIGGER packagings_set_updated_at BEFORE UPDATE ON product_packagings
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
