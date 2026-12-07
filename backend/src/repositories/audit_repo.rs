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

pub struct AuditFilter<'a> {
    pub depot_id: Option<uuid::Uuid>,
    pub user_id: Option<uuid::Uuid>,
    /// Motif `LIKE` du préfixe d'action (`sale.%`).
    pub category_like: Option<String>,
    pub action: Option<&'a str>,
    pub entity_type: Option<&'a str>,
    pub entity_id: Option<&'a str>,
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    pub to: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(
    db: &sqlx::PgPool,
    f: AuditFilter<'_>,
) -> Result<Vec<crate::models::audit::AuditLogView>, sqlx::Error> {
    sqlx::query_as::<_, crate::models::audit::AuditLogView>(
        "SELECT a.id, a.user_id, u.full_name AS user_name, a.depot_id, d.code AS depot_code, \
                a.action, a.entity_type, a.entity_id, a.old_values, a.new_values, a.reason, \
                a.ip_address, a.created_at \
         FROM audit_logs a \
         LEFT JOIN users u ON u.id = a.user_id \
         LEFT JOIN depots d ON d.id = a.depot_id \
         WHERE ($1::uuid IS NULL OR a.depot_id = $1) \
           AND ($2::uuid IS NULL OR a.user_id = $2) \
           AND ($3::text IS NULL OR a.action LIKE $3) \
           AND ($4::text IS NULL OR a.action = $4) \
           AND ($5::text IS NULL OR a.entity_type = $5) \
           AND ($6::text IS NULL OR a.entity_id = $6) \
           AND ($7::timestamptz IS NULL OR a.created_at >= $7) \
           AND ($8::timestamptz IS NULL OR a.created_at < $8) \
         ORDER BY a.created_at DESC, a.id DESC LIMIT $9 OFFSET $10",
    )
    .bind(f.depot_id)
    .bind(f.user_id)
    .bind(f.category_like)
    .bind(f.action)
    .bind(f.entity_type)
    .bind(f.entity_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}
