-- Notifications persistantes par utilisateur (alertes de stock faible, puis échéances).
-- Destinataires : utilisateurs actifs ayant accès au dépôt (Admin = tous les dépôts).
CREATE TABLE notifications (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipient_id  UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    depot_id      UUID NOT NULL REFERENCES depots (id),
    kind          TEXT NOT NULL CHECK (kind IN ('low_stock')),
    title         TEXT NOT NULL,
    message       TEXT NOT NULL,
    link          TEXT,
    read_at       TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT notifications_title_not_blank CHECK (btrim(title) <> '')
);
CREATE INDEX notifications_recipient_idx ON notifications (recipient_id, created_at DESC, id DESC);
