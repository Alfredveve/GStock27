-- Remboursement de consigne à un client anonyme : vides rapportés sans vente
-- (vides du dépôt +, aucun tiers) et sortie d'espèces = quantité × prix de consigne.
ALTER TABLE container_movements DROP CONSTRAINT container_movements_movement_type_check;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_movement_type_check CHECK (movement_type IN
    ('customer_out', 'customer_return', 'supplier_in', 'supplier_return', 'adjustment',
     'exchange', 'sale_cancel', 'deposit_refund'));
ALTER TABLE container_movements DROP CONSTRAINT container_movements_party;
ALTER TABLE container_movements ADD CONSTRAINT container_movements_party CHECK (
    (movement_type IN ('customer_out', 'customer_return') AND customer_id IS NOT NULL AND supplier_id IS NULL)
    OR (movement_type IN ('supplier_in', 'supplier_return') AND supplier_id IS NOT NULL AND customer_id IS NULL)
    OR (movement_type IN ('adjustment', 'exchange') AND customer_id IS NULL AND supplier_id IS NULL AND party_delta = 0)
    OR (movement_type = 'deposit_refund' AND customer_id IS NULL AND supplier_id IS NULL
        AND party_delta = 0 AND empty_delta > 0)
    OR (movement_type = 'sale_cancel' AND supplier_id IS NULL AND (customer_id IS NOT NULL OR party_delta = 0))
);

ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_movement_type_check;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_movement_type_check CHECK (movement_type IN
    ('opening_float', 'sale', 'refund', 'cash_in', 'cash_out', 'customer_payment', 'supplier_payment',
     'deposit_refund'));
ALTER TABLE cash_movements DROP CONSTRAINT cash_movements_sign;
ALTER TABLE cash_movements ADD CONSTRAINT cash_movements_sign CHECK (
    (movement_type IN ('opening_float', 'sale', 'cash_in', 'customer_payment') AND amount > 0)
    OR (movement_type IN ('refund', 'cash_out', 'supplier_payment', 'deposit_refund') AND amount < 0)
);
