//! Plan de comptes, affectations et rangs (dépôts, comptes bancaires) de la comptabilité.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::dto::accounting::AccountView;

pub async fn list_accounts(conn: &mut PgConnection) -> Result<Vec<AccountView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.number, a.label, a.is_active, \
         (EXISTS (SELECT 1 FROM accounting_mappings m WHERE m.account_number = a.number) \
          OR EXISTS (SELECT 1 FROM journal_lines l WHERE l.account_number = a.number)) AS used \
         FROM accounting_accounts a ORDER BY a.number",
    )
    .fetch_all(conn)
    .await
}

pub async fn get_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<AccountView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.number, a.label, a.is_active, \
         (EXISTS (SELECT 1 FROM accounting_mappings m WHERE m.account_number = a.number) \
          OR EXISTS (SELECT 1 FROM journal_lines l WHERE l.account_number = a.number)) AS used \
         FROM accounting_accounts a WHERE a.number = $1",
    )
    .bind(number)
    .fetch_optional(conn)
    .await
}

/// Verrou exclusif du compte (modification, suppression).
pub async fn lock_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<(String, bool)>, sqlx::Error> {
    sqlx::query_as("SELECT label, is_active FROM accounting_accounts WHERE number = $1 FOR UPDATE")
        .bind(number)
        .fetch_optional(conn)
        .await
}

/// Verrou partagé du compte (affectation : empêche sa désactivation / suppression concurrente).
pub async fn share_lock_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar("SELECT is_active FROM accounting_accounts WHERE number = $1 FOR SHARE")
        .bind(number)
        .fetch_optional(conn)
        .await
}

/// `false` si le numéro existe déjà.
pub async fn insert_account(
    conn: &mut PgConnection,
    number: &str,
    label: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "INSERT INTO accounting_accounts (number, label) VALUES ($1, $2) \
         ON CONFLICT (number) DO NOTHING",
    )
    .bind(number)
    .bind(label)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

pub async fn update_account(
    conn: &mut PgConnection,
    number: &str,
    label: &str,
    is_active: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE accounting_accounts SET label = $2, is_active = $3 WHERE number = $1")
        .bind(number)
        .bind(label)
        .bind(is_active)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn delete_account(conn: &mut PgConnection, number: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM accounting_accounts WHERE number = $1")
        .bind(number)
        .execute(conn)
        .await?;
    Ok(())
}

/// Une affectation explicite vise-t-elle ce compte ?
pub async fn is_mapped(conn: &mut PgConnection, number: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting_mappings WHERE account_number = $1)",
    )
    .bind(number)
    .fetch_one(conn)
    .await
}

/// Le compte figure-t-il dans une écriture figée (copie sans clé étrangère) ?
pub async fn in_journal(conn: &mut PgConnection, number: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM journal_lines WHERE account_number = $1)")
        .bind(number)
        .fetch_one(conn)
        .await
}

/// Affectations explicites : (rôle, clé, numéro de compte).
pub async fn explicit_mappings(
    conn: &mut PgConnection,
) -> Result<Vec<(String, Option<Uuid>, String)>, sqlx::Error> {
    sqlx::query_as("SELECT role, key_id, account_number FROM accounting_mappings")
        .fetch_all(conn)
        .await
}

pub async fn upsert_mapping(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
    number: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO accounting_mappings (role, key_id, account_number) VALUES ($1, $2, $3) \
         ON CONFLICT (role, key_id) DO UPDATE SET account_number = EXCLUDED.account_number",
    )
    .bind(role)
    .bind(key)
    .bind(number)
    .execute(conn)
    .await?;
    Ok(())
}

/// Ancien numéro de l'affectation explicite supprimée, s'il y en avait une.
pub async fn delete_mapping(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "DELETE FROM accounting_mappings WHERE role = $1 AND key_id IS NOT DISTINCT FROM $2 \
         RETURNING account_number",
    )
    .bind(role)
    .bind(key)
    .fetch_optional(conn)
    .await
}

pub async fn mapping_of(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT account_number FROM accounting_mappings \
         WHERE role = $1 AND key_id IS NOT DISTINCT FROM $2",
    )
    .bind(role)
    .bind(key)
    .fetch_optional(conn)
    .await
}

/// Dépôts (tous, actifs ou non) : (id, code, rang par ancienneté).
pub async fn depots_ranked(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code, ROW_NUMBER() OVER (ORDER BY created_at, id) FROM depots \
         ORDER BY created_at, id",
    )
    .fetch_all(conn)
    .await
}

/// Comptes de trésorerie : (id, nature, intitulé de clé, rang). Le rang d'un coffre est celui de
/// son dépôt, celui d'une banque son rang parmi les comptes `bank` (actifs ou non).
pub async fn treasury_ranked(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String, String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "WITH d AS (SELECT id, ROW_NUMBER() OVER (ORDER BY created_at, id) AS rank FROM depots), \
         b AS (SELECT id, ROW_NUMBER() OVER (ORDER BY created_at, id) AS rank \
               FROM treasury_accounts WHERE kind = 'bank') \
         SELECT t.id, t.kind, \
                CASE WHEN t.kind = 'bank' THEN COALESCE(NULLIF(btrim(t.bank_name), ''), t.name) \
                     ELSE t.name END, \
                COALESCE(d.rank, b.rank, 0) \
         FROM treasury_accounts t \
         LEFT JOIN d ON d.id = t.depot_id LEFT JOIN b ON b.id = t.id \
         ORDER BY t.created_at, t.id",
    )
    .fetch_all(conn)
    .await
}

pub async fn expense_categories(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, name FROM expense_categories ORDER BY created_at, id")
        .fetch_all(conn)
        .await
}

pub async fn depot_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM depots WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

pub async fn treasury_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM treasury_accounts WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

pub async fn category_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM expense_categories WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}
