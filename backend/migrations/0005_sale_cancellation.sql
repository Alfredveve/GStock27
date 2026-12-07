-- 0005 : annulation de vente (retour en stock au coût d'origine, auditée).

ALTER TABLE sales
    ADD COLUMN cancelled_at   TIMESTAMPTZ,
    ADD COLUMN cancelled_by   UUID REFERENCES users (id) ON DELETE RESTRICT,
    ADD COLUMN cancel_reason  TEXT,
    ADD CONSTRAINT sales_cancel_consistent CHECK (
        (status = 'cancelled') = (cancelled_at IS NOT NULL AND cancelled_by IS NOT NULL
                                  AND cancel_reason IS NOT NULL AND btrim(cancel_reason) <> '')
    );

-- Nouveau type de mouvement : retour en stock suite à annulation.
ALTER TABLE stock_movements DROP CONSTRAINT stock_movements_movement_type_check;
ALTER TABLE stock_movements ADD CONSTRAINT stock_movements_movement_type_check CHECK (movement_type IN (
    'adjustment', 'unpack', 'receipt', 'sale', 'sale_cancel', 'sale_return',
    'purchase_return', 'transfer_in', 'transfer_out', 'inventory'));
