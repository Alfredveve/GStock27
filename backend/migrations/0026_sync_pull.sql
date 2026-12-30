-- 0026 : synchronisation différentielle (GET /sync/pull).
-- NE JAMAIS modifier une migration déjà appliquée (checksum sqlx) : créer une nouvelle migration.

-- updated_at = instant réel de l'écriture. now() vaut le début de la transaction : un commit
-- tardif porterait une date antérieure au curseur déjà remis aux clients (ligne perdue).
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN
    NEW.updated_at := clock_timestamp();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Lecture du pull : stocks filtrés par dépôt puis par date de modification (keyset).
CREATE INDEX stock_items_depot_updated_idx ON stock_items (depot_id, updated_at);
CREATE INDEX stock_balances_depot_updated_idx ON stock_balances (depot_id, updated_at);
