-- Vente mixte : le type de prix d'une vente, d'un devis ou d'une facture peut valoir `mixed`
-- (détail pour l'unité de base, gros pour les autres conditionnements). Les prix de
-- `packaging_price_history` restent par type réel (`retail` / `wholesale`).

ALTER TABLE sales DROP CONSTRAINT sales_price_type_check;
ALTER TABLE sales ADD CONSTRAINT sales_price_type_check
    CHECK (price_type IN ('retail', 'wholesale', 'mixed'));

ALTER TABLE quotes DROP CONSTRAINT quotes_price_type_check;
ALTER TABLE quotes ADD CONSTRAINT quotes_price_type_check
    CHECK (price_type IN ('retail', 'wholesale', 'mixed'));

ALTER TABLE invoices DROP CONSTRAINT invoices_price_type_check;
ALTER TABLE invoices ADD CONSTRAINT invoices_price_type_check
    CHECK (price_type IN ('retail', 'wholesale', 'mixed'));
