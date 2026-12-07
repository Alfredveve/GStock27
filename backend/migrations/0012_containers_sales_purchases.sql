-- 0012 : consignes branchées sur ventes et achats.
-- Vente client identifié : emballages portés à son solde (customer_out), vides rendus en échange
-- (customer_return). Vente anonyme : vides rendus en échange (exchange, sans tiers) et consigne
-- facturée pour le reste (sales.deposit_total, hors total/marge). Annulation : sale_cancel.
-- Achat : supplier_in (+ supplier_return pour les vides repris à la livraison).

ALTER TABLE sales ADD COLUMN deposit_total NUMERIC NOT NULL DEFAULT 0 CHECK (deposit_total >= 0);
ALTER TABLE sales DROP CONSTRAINT sales_fully_paid;
ALTER TABLE sales ADD CONSTRAINT sales_fully_paid CHECK (paid_total = total + deposit_total + change_due);

CREATE TABLE sale_containers (
    sale_id             UUID NOT NULL REFERENCES sales (id) ON DELETE RESTRICT,
    container_id        UUID NOT NULL REFERENCES containers (id) ON DELETE RESTRICT,
    quantity_out        BIGINT NOT NULL CHECK (quantity_out >= 0),       -- partis avec la marchandise
    quantity_returned   BIGINT NOT NULL CHECK (quantity_returned >= 0),  -- vides rendus en échange
    deposit_quantity    BIGINT NOT NULL CHECK (deposit_quantity >= 0),   -- facturés en consigne
    deposit_price       NUMERIC NOT NULL CHECK (deposit_price >= 0),
    deposit_amount      NUMERIC NOT NULL,
    PRIMARY KEY (sale_id, container_id),
    CONSTRAINT sale_containers_amount CHECK (deposit_amount = deposit_price * deposit_quantity),
    CONSTRAINT sale_containers_nonzero CHECK (quantity_out > 0 OR quantity_returned > 0)
);

ALTER TABLE container_movements DROP CONSTRAINT container_movements_movement_type_check;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_movement_type_check CHECK (movement_type IN
    ('customer_out', 'customer_return', 'supplier_in', 'supplier_return', 'adjustment',
     'exchange', 'sale_cancel'));
ALTER TABLE container_movements DROP CONSTRAINT container_movements_party;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_party CHECK (
    (movement_type IN ('customer_out', 'customer_return') AND customer_id IS NOT NULL AND supplier_id IS NULL)
    OR (movement_type IN ('supplier_in', 'supplier_return') AND supplier_id IS NOT NULL AND customer_id IS NULL)
    OR (movement_type IN ('adjustment', 'exchange') AND customer_id IS NULL AND supplier_id IS NULL AND party_delta = 0)
    OR (movement_type = 'sale_cancel' AND supplier_id IS NULL AND (customer_id IS NOT NULL OR party_delta = 0))
);
CREATE INDEX container_movements_reference_idx ON container_movements (reference_type, reference_id);
