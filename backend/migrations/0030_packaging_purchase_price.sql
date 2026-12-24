-- 0030 : prix d'achat de référence par conditionnement.
-- Convention de 0028 : sur l'unité de base, `purchase_price` = coût d'achat d'une unité ;
-- sur un conditionnement gros (carton, casier, pack), = coût d'achat d'un colis.
-- NULL = non saisi (aucun prix n'est inventé). Les coûts réels restent ceux des achats
-- (`purchase_lines.unit_cost`) et le CUMP ; ce champ ne sert qu'aux valeurs par défaut.
-- Ajout de colonne nullable : les données existantes sont conservées telles quelles.

ALTER TABLE product_packagings
    ADD COLUMN purchase_price NUMERIC CHECK (purchase_price IS NULL OR purchase_price >= 0);
