-- 0028 : règle de prix par conditionnement.
-- Prix Détail = unité de base uniquement ; prix Gros = conditionnements non-unité (carton, casier, pack).
-- Option de reprise : les prix qui violent la règle sont mis à NULL (à ressaisir), puis contrainte.

UPDATE product_packagings
   SET price_wholesale = NULL
 WHERE is_base AND price_wholesale IS NOT NULL;

UPDATE product_packagings
   SET price_retail = NULL
 WHERE NOT is_base AND price_retail IS NOT NULL;

ALTER TABLE product_packagings
    ADD CONSTRAINT packagings_price_by_unit CHECK (
        (is_base AND price_wholesale IS NULL)
        OR (NOT is_base AND price_retail IS NULL)
    );
