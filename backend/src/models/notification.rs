use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

/// Notification destinée à un utilisateur (lecture : sa propre liste uniquement).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct NotificationRow {
    pub id: Uuid,
    pub depot_id: Option<Uuid>,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub link: Option<String>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
