-- Échéances clients : délai de paiement par client (NULL/absent = pas de suivi d'échéance).
-- Les dettes sont imputées en FIFO sur customer_ledger (voir receivable_service).
CREATE TABLE customer_payment_terms (
    customer_id  UUID PRIMARY KEY REFERENCES customers (id) ON DELETE RESTRICT,
    days         INTEGER NOT NULL CHECK (days BETWEEN 0 AND 3650),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Relances : notifications globales (sans dépôt) pour les Admin et Superuser.
ALTER TABLE notifications ALTER COLUMN depot_id DROP NOT NULL;
ALTER TABLE notifications DROP CONSTRAINT notifications_kind_check;
ALTER TABLE notifications ADD CONSTRAINT notifications_kind_check
    CHECK (kind IN ('low_stock', 'overdue_receivable'));
