use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Entrée du journal d'audit (append-only). À écrire dans la même transaction que l'action auditée.
pub struct AuditEntry<'a> {
    pub user_id: Option<Uuid>,
    pub depot_id: Option<Uuid>,
    pub action: &'a str,
    pub entity_type: &'a str,
    pub entity_id: Option<String>,
    pub old_values: Option<Value>,
    pub new_values: Option<Value>,
    pub reason: Option<&'a str>,
    pub ip_address: Option<String>,
}

pub async fn insert(conn: &mut PgConnection, e: AuditEntry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO audit_logs \
         (user_id, depot_id, action, entity_type, entity_id, old_values, new_values, reason, ip_address) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(e.user_id)
    .bind(e.depot_id)
    .bind(e.action)
    .bind(e.entity_type)
    .bind(e.entity_id)
    .bind(e.old_values)
    .bind(e.new_values)
    .bind(e.reason)
    .bind(e.ip_address)
    .execute(conn)
    .await
    .map(|_| ())
}
