use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

/// Entrée du journal d'audit avec noms joints (opérateur, dépôt).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AuditLogView {
    pub id: i64,
    pub user_id: Option<Uuid>,
    pub user_name: Option<String>,
    pub depot_id: Option<Uuid>,
    pub depot_code: Option<String>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub old_values: Option<Value>,
    pub new_values: Option<Value>,
    pub reason: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
}
