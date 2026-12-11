-- 0022 : ventes hors ligne — stock négatif (vente sans stock à régulariser),
-- dernier CUMP connu, traçabilité des ventes hors ligne, historique des prix de vente.

-- Stock : un produit peut passer sous zéro (seules les ventes synchronisées hors ligne le font).
ALTER TABLE stock_items DROP CONSTRAINT stock_items_quantity_base_check;
ALTER TABLE stock_items DROP CONSTRAINT stock_items_stock_value_check;
ALTER TABLE stock_items DROP CONSTRAINT stock_items_empty_has_no_value;
ALTER TABLE stock_items ADD CONSTRAINT stock_items_value_sign CHECK (
    quantity_base > 0
    OR (quantity_base = 0 AND stock_value = 0)
    OR (quantity_base < 0 AND stock_value <= 0)
);
-- Dernier CUMP connu (par unité de base), tenu à jour tant que la quantité est positive :
-- valorise la partie vendue sans stock.
ALTER TABLE stock_items
    ADD COLUMN last_avg_cost NUMERIC NOT NULL DEFAULT 0 CHECK (last_avg_cost >= 0);
UPDATE stock_items SET last_avg_cost = stock_value / quantity_base WHERE quantity_base > 0;

ALTER TABLE stock_balances DROP CONSTRAINT stock_balances_quantity_check;

-- Inventaire : la quantité figée peut être négative (comptage d'un produit à régulariser).
ALTER TABLE inventory_lines DROP CONSTRAINT inventory_lines_expected_quantity_check;

-- Ventes hors ligne.
ALTER TABLE sales
    ADD COLUMN is_offline BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN offline_ref TEXT CHECK (offline_ref IS NULL OR offline_ref ~ '^[A-Za-z0-9-]{1,40}$'),
    ADD COLUMN client_created_at TIMESTAMPTZ;
CREATE UNIQUE INDEX sales_offline_ref_uniq ON sales (depot_id, offline_ref) WHERE offline_ref IS NOT NULL;

ALTER TABLE sale_lines
    ADD COLUMN shortage_base BIGINT NOT NULL DEFAULT 0 CHECK (shortage_base >= 0),
    ADD COLUMN price_mismatch BOOLEAN NOT NULL DEFAULT false;

-- Historique des prix de vente (vérification des prix envoyés hors ligne).
CREATE TABLE packaging_price_history (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    packaging_id  UUID NOT NULL REFERENCES product_packagings (id) ON DELETE RESTRICT,
    price_type    TEXT NOT NULL CHECK (price_type IN ('retail', 'wholesale')),
    price         NUMERIC NOT NULL CHECK (price >= 0),
    valid_from    TIMESTAMPTZ NOT NULL DEFAULT now(),
    valid_to      TIMESTAMPTZ,
    CHECK (valid_to IS NULL OR valid_to >= valid_from)
);
CREATE INDEX packaging_price_history_lookup_idx
    ON packaging_price_history (packaging_id, price_type, valid_to);
CREATE UNIQUE INDEX packaging_price_history_one_open
    ON packaging_price_history (packaging_id, price_type) WHERE valid_to IS NULL;

CREATE FUNCTION packaging_price_history_track() RETURNS trigger AS $$
BEGIN
    IF TG_OP = 'INSERT' OR NEW.price_retail IS DISTINCT FROM OLD.price_retail THEN
        IF TG_OP = 'UPDATE' THEN
            UPDATE packaging_price_history SET valid_to = now()
             WHERE packaging_id = NEW.id AND price_type = 'retail' AND valid_to IS NULL;
        END IF;
        IF NEW.price_retail IS NOT NULL THEN
            INSERT INTO packaging_price_history (packaging_id, price_type, price, valid_from)
            VALUES (NEW.id, 'retail', NEW.price_retail, now());
        END IF;
    END IF;
    IF TG_OP = 'INSERT' OR NEW.price_wholesale IS DISTINCT FROM OLD.price_wholesale THEN
        IF TG_OP = 'UPDATE' THEN
            UPDATE packaging_price_history SET valid_to = now()
             WHERE packaging_id = NEW.id AND price_type = 'wholesale' AND valid_to IS NULL;
        END IF;
        IF NEW.price_wholesale IS NOT NULL THEN
            INSERT INTO packaging_price_history (packaging_id, price_type, price, valid_from)
            VALUES (NEW.id, 'wholesale', NEW.price_wholesale, now());
        END IF;
    END IF;
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER packaging_price_history_insert AFTER INSERT ON product_packagings
    FOR EACH ROW EXECUTE FUNCTION packaging_price_history_track();
CREATE TRIGGER packaging_price_history_update AFTER UPDATE OF price_retail, price_wholesale
    ON product_packagings
    FOR EACH ROW EXECUTE FUNCTION packaging_price_history_track();

-- Amorçage : une ligne ouverte par prix existant.
INSERT INTO packaging_price_history (packaging_id, price_type, price, valid_from)
SELECT id, 'retail', price_retail, now() FROM product_packagings WHERE price_retail IS NOT NULL;
INSERT INTO packaging_price_history (packaging_id, price_type, price, valid_from)
SELECT id, 'wholesale', price_wholesale, now() FROM product_packagings WHERE price_wholesale IS NOT NULL;
