//! Reprise des données : import de fichiers Excel (`.xlsx`) ou CSV, un type par fichier.
//!
//! Le fichier est toujours traité dans une transaction par les services métier : en `check`
//! elle est annulée (simulation exacte), en `apply` elle est validée seulement sans aucune
//! erreur de ligne (tout-ou-rien), idempotente et auditée.

pub mod parties;
pub mod products;
pub mod sheet;
pub mod stock;
pub mod template;

use axum::http::StatusCode;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::import::{
        DataImportView, ImportKind, ImportListParams, ImportMode, ImportParams, ImportReport,
        ImportSummary, RowError,
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        import_repo::{self, NewImport},
    },
    state::AppState,
};
use parties::PartyKind;
use sheet::{Column, FileFormat, Sheet};

/// Taille maximale d'un fichier importé (5 Mio).
pub const MAX_FILE_BYTES: usize = 5 * 1024 * 1024;
const KEY_MIN: usize = 8;
const KEY_MAX: usize = 100;

/// Contexte d'une reprise : `import_id` sert de référence (`reference_type = 'import'`).
pub struct ImportCtx {
    pub import_id: Uuid,
    pub user_id: Uuid,
    pub depot_id: Option<Uuid>,
}

impl ImportCtx {
    pub fn depot(&self) -> AppResult<Uuid> {
        self.depot_id
            .ok_or_else(|| AppError::BadRequest("depot_id requis".into()))
    }
}

pub fn columns(kind: ImportKind) -> &'static [Column] {
    match kind {
        ImportKind::Products => products::COLUMNS,
        ImportKind::Customers => parties::columns(PartyKind::Customer),
        ImportKind::Suppliers => parties::columns(PartyKind::Supplier),
        ImportKind::Stock => stock::COLUMNS,
        ImportKind::Containers => &[],
    }
}

pub fn example(kind: ImportKind) -> &'static [&'static str] {
    match kind {
        ImportKind::Products => products::EXAMPLE,
        ImportKind::Customers => parties::example(PartyKind::Customer),
        ImportKind::Suppliers => parties::example(PartyKind::Supplier),
        ImportKind::Stock => stock::EXAMPLE,
        ImportKind::Containers => &[],
    }
}

async fn process(
    kind: ImportKind,
    conn: &mut PgConnection,
    ctx: &ImportCtx,
    sheet: &Sheet,
) -> AppResult<(Vec<RowError>, ImportSummary)> {
    match kind {
        ImportKind::Products => products::process(conn, ctx, sheet).await,
        ImportKind::Customers => parties::process(conn, ctx, sheet, PartyKind::Customer).await,
        ImportKind::Suppliers => parties::process(conn, ctx, sheet, PartyKind::Supplier).await,
        ImportKind::Stock => stock::process(conn, ctx, sheet).await,
        other => Err(AppError::BadRequest(format!(
            "type d'import non disponible : {}",
            other.as_str()
        ))),
    }
}

fn status(mode: ImportMode, valid: bool) -> StatusCode {
    if mode == ImportMode::Apply && !valid {
        StatusCode::UNPROCESSABLE_ENTITY
    } else {
        StatusCode::OK
    }
}

fn file_hash(body: &[u8]) -> String {
    Sha256::digest(body)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub async fn run(
    state: &AppState,
    auth: &AuthUser,
    kind: ImportKind,
    p: ImportParams,
    content_type: Option<&str>,
    body: &[u8],
) -> AppResult<(StatusCode, ImportReport)> {
    auth.require_role(&[Role::Admin])?;
    let format = content_type
        .and_then(FileFormat::from_content_type)
        .ok_or_else(|| {
            AppError::UnsupportedFormat("formats acceptés : Excel (.xlsx) ou CSV".into())
        })?;
    // Un classeur xlsx est une archive binaire : seul le CSV (texte) refuse l'octet NUL.
    if format == FileFormat::Csv && body.contains(&0) {
        return Err(AppError::BadRequest("caractère NUL interdit".into()));
    }
    let depot_id = if kind.needs_depot() {
        let d = p
            .depot_id
            .ok_or_else(|| AppError::BadRequest("depot_id requis pour ce type".into()))?;
        auth.ensure_depot_access(state, d).await?;
        Some(d)
    } else {
        None
    };
    let key = match p.mode {
        ImportMode::Check => None,
        ImportMode::Apply => {
            let k = p.idempotency_key.as_deref().map(str::trim).unwrap_or("");
            if !(KEY_MIN..=KEY_MAX).contains(&k.chars().count()) {
                return Err(AppError::BadRequest(format!(
                    "idempotency_key : {KEY_MIN} à {KEY_MAX} caractères"
                )));
            }
            Some(k.to_owned())
        }
    };

    let mut report = ImportReport {
        kind,
        mode: p.mode,
        rows: 0,
        valid: false,
        errors: Vec::new(),
        summary: ImportSummary::default(),
        file_hash: file_hash(body),
        import_id: None,
    };
    let sheet = match sheet::read(body, format, columns(kind)) {
        Ok(s) => s,
        Err(errors) => {
            report.errors = errors;
            return Ok((status(p.mode, false), report));
        }
    };
    report.rows = u32::try_from(sheet.rows.len()).unwrap_or(u32::MAX);

    let mut tx = state.db.begin().await?;
    if let Some(key) = &key {
        let request = json!({ "file_hash": report.file_hash, "depot_id": depot_id });
        match idempotency_repo::claim(&mut tx, auth.id(), key, kind.action(), &request).await? {
            Claim::New => {}
            Claim::Replay(Some(stored)) => {
                let replay: ImportReport = serde_json::from_value(stored)
                    .map_err(|e| AppError::Internal(format!("rapport d'import stocké : {e}")))?;
                return Ok((StatusCode::OK, replay));
            }
            Claim::Replay(None) => {
                return Err(AppError::Conflict(
                    "idempotency_key déjà utilisée pour une autre requête".into(),
                ));
            }
        }
    }

    let ctx = ImportCtx {
        import_id: Uuid::new_v4(),
        user_id: auth.id(),
        depot_id,
    };
    let (errors, summary) = process(kind, &mut tx, &ctx, &sheet).await?;
    report.valid = errors.is_empty();
    report.errors = errors;
    report.summary = summary;
    let Some(key) = key.filter(|_| report.valid) else {
        // Contrôle à blanc, ou erreurs : rien n'est enregistré.
        tx.rollback().await?;
        return Ok((status(p.mode, report.valid), report));
    };

    report.import_id = Some(ctx.import_id);
    let summary_json = json!(report.summary);
    import_repo::insert(
        &mut tx,
        NewImport {
            id: ctx.import_id,
            kind: kind.as_str(),
            depot_id,
            user_id: auth.id(),
            file_hash: &report.file_hash,
            row_count: i32::try_from(report.rows).unwrap_or(i32::MAX),
            summary: &summary_json,
        },
    )
    .await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id,
            action: kind.action(),
            entity_type: "data_import",
            entity_id: Some(ctx.import_id.to_string()),
            old_values: None,
            new_values: Some(json!({
                "file_hash": report.file_hash,
                "rows": report.rows,
                "summary": summary_json,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    idempotency_repo::store_response(&mut tx, auth.id(), &key, &json!(report)).await?;
    tx.commit().await?;
    Ok((StatusCode::OK, report))
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    p: ImportListParams,
) -> AppResult<Vec<DataImportView>> {
    auth.require_role(&[Role::Admin])?;
    let mut conn = state.db.acquire().await?;
    Ok(import_repo::list(
        &mut conn,
        p.kind.map(ImportKind::as_str),
        p.limit(),
        p.offset(),
    )
    .await?)
}
