-- Inscription en libre-service (compte en attente d'activation par un Admin)
-- et demandes de réinitialisation de mot de passe traitées par un Admin.

ALTER TABLE users
    ADD COLUMN pending_approval     BOOLEAN NOT NULL DEFAULT FALSE,
    -- Mot de passe temporaire (réinitialisé par un Admin) : à changer à la connexion.
    ADD COLUMN must_change_password BOOLEAN NOT NULL DEFAULT FALSE,
    -- Un compte en attente n'est jamais actif.
    ADD CONSTRAINT users_pending_inactive CHECK (NOT (pending_approval AND is_active));

CREATE INDEX users_pending_idx ON users (created_at) WHERE pending_approval;

CREATE TABLE password_reset_requests (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    message      TEXT,
    status       TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'resolved', 'dismissed')),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    resolved_at  TIMESTAMPTZ,
    resolved_by  UUID REFERENCES users (id) ON DELETE RESTRICT,
    CONSTRAINT password_reset_requests_resolution CHECK ((status = 'open') = (resolved_at IS NULL)),
    CONSTRAINT password_reset_requests_message_len CHECK (message IS NULL OR char_length(message) <= 500)
);
-- Une seule demande ouverte par utilisateur (les doublons sont ignorés).
CREATE UNIQUE INDEX password_reset_requests_open_uniq
    ON password_reset_requests (user_id) WHERE status = 'open';
CREATE INDEX password_reset_requests_created_idx ON password_reset_requests (created_at);
