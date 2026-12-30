-- 0027 : seuil de marge minimale. Taux global (ligne unique, Admin) avec surcharge facultative
-- par produit. Exprimé en pourcentage de la marge sur le prix catalogue, 0 à 100, 4 décimales.

CREATE TABLE margin_settings (
    id                 BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),   -- une seule ligne
    min_margin_percent NUMERIC NOT NULL DEFAULT 0
        CHECK (min_margin_percent >= 0 AND min_margin_percent <= 100
               AND min_margin_percent = trunc(min_margin_percent, 4)),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO margin_settings (min_margin_percent) VALUES (0);
CREATE TRIGGER margin_settings_set_updated_at BEFORE UPDATE ON margin_settings
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Surcharge par produit : NULL = seuil global. Ajout de colonne, aucune ligne réécrite.
ALTER TABLE products
    ADD COLUMN margin_threshold NUMERIC
        CHECK (margin_threshold IS NULL
               OR (margin_threshold >= 0 AND margin_threshold <= 100
                   AND margin_threshold = trunc(margin_threshold, 4)));
