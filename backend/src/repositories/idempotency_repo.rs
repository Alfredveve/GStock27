use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

pub enum Claim {
    /// Clé nouvelle, réservée dans la transaction courante : exécuter l'opération.
    New,
    /// Clé déjà utilisée : réponse enregistrée (None si la requête diffère).
    Replay(Option<Value>),
}

/// Réserve la clé dans la transaction. Un doublon concurrent attend le commit du premier
/// (index unique), puis obtient sa réponse.
pub async fn claim(
    conn: &mut PgConnection,
    user_id: Uuid,
    key: &str,
    scope: &str,
    request: &Value,
) -> Result<Claim, sqlx::Error> {
    let inserted = sqlx::query(
        "INSERT INTO idempotency_keys (user_id, key, scope, request) VALUES ($1, $2, $3, $4) \
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(key)
    .bind(scope)
    .bind(request)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if inserted == 1 {
        return Ok(Claim::New);
    }
    let stored: Option<Value> = sqlx::query_scalar(
        "SELECT response FROM idempotency_keys \
         WHERE user_id = $1 AND key = $2 AND scope = $3 AND request = $4",
    )
    .bind(user_id)
    .bind(key)
    .bind(scope)
    .bind(request)
    .fetch_optional(conn)
    .await?
    .flatten();
    Ok(Claim::Replay(stored))
}

pub async fn store_response(
    conn: &mut PgConnection,
    user_id: Uuid,
    key: &str,
    response: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE idempotency_keys SET response = $3 WHERE user_id = $1 AND key = $2")
        .bind(user_id)
        .bind(key)
        .bind(response)
        .execute(conn)
        .await
        .map(|_| ())
}
