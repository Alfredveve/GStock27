-- 0001 : dépôts/magasins, utilisateurs (RBAC + accès par dépôt), journal d'audit.
-- NE JAMAIS modifier une migration déjà appliquée (checksum sqlx) : créer une nouvelle migration.

-- Mise à jour automatique de updated_at (synchronisation offline Web/Mobile/Desktop).
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- ---------------------------------------------------------------------------
-- Dépôts / magasins (points de vente)
-- ---------------------------------------------------------------------------
CREATE TABLE depots (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code        TEXT NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL DEFAULT 'depot' CHECK (kind IN ('depot', 'magasin')),
    address     TEXT,
    phone       TEXT,
    is_active   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT depots_code_not_blank CHECK (btrim(code) <> ''),
    CONSTRAINT depots_name_not_blank CHECK (btrim(name) <> '')
);
CREATE UNIQUE INDEX depots_code_uniq ON depots (lower(code));
CREATE INDEX depots_updated_at_idx ON depots (updated_at);
CREATE TRIGGER depots_set_updated_at BEFORE UPDATE ON depots
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- Utilisateurs
-- Admin : accès à tous les dépôts ; Superuser/Staff : dépôts listés dans user_depots.
-- ---------------------------------------------------------------------------
CREATE TABLE users (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username       TEXT NOT NULL,
    full_name      TEXT NOT NULL,
    password_hash  TEXT NOT NULL,
    role           TEXT NOT NULL CHECK (role IN ('admin', 'superuser', 'staff')),
    is_active      BOOLEAN NOT NULL DEFAULT TRUE,
    last_login_at  TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT users_username_not_blank CHECK (btrim(username) <> '')
);
CREATE UNIQUE INDEX users_username_uniq ON users (lower(username));
CREATE INDEX users_updated_at_idx ON users (updated_at);
CREATE TRIGGER users_set_updated_at BEFORE UPDATE ON users
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE user_depots (
    user_id     UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    depot_id    UUID NOT NULL REFERENCES depots (id) ON DELETE RESTRICT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, depot_id)
);
CREATE INDEX user_depots_depot_idx ON user_depots (depot_id);

-- ---------------------------------------------------------------------------
-- Journal d'audit (append-only) : annulations, retours, ajustements stock/caisse...
-- ---------------------------------------------------------------------------
CREATE TABLE audit_logs (
    id           BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id      UUID REFERENCES users (id) ON DELETE RESTRICT,
    depot_id     UUID REFERENCES depots (id) ON DELETE RESTRICT,
    action       TEXT NOT NULL,          -- ex. 'sale.cancel', 'stock.adjust', 'cash.adjust'
    entity_type  TEXT NOT NULL,          -- ex. 'sale', 'stock_item', 'cash_session'
    entity_id    TEXT,
    old_values   JSONB,
    new_values   JSONB,
    reason       TEXT,
    ip_address   TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_entity_idx ON audit_logs (entity_type, entity_id);
CREATE INDEX audit_logs_user_idx ON audit_logs (user_id, created_at);
CREATE INDEX audit_logs_depot_idx ON audit_logs (depot_id, created_at);

CREATE OR REPLACE FUNCTION audit_logs_immutable() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs est en ajout seul (% interdit)', TG_OP;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER audit_logs_no_update_delete BEFORE UPDATE OR DELETE ON audit_logs
    FOR EACH ROW EXECUTE FUNCTION audit_logs_immutable();
CREATE TRIGGER audit_logs_no_truncate BEFORE TRUNCATE ON audit_logs
    FOR EACH STATEMENT EXECUTE FUNCTION audit_logs_immutable();
