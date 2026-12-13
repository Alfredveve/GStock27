use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};

use crate::{
    dto::import::{
        DataImportView, ImportKind, ImportListParams, ImportParams, ImportReport, TemplateParams,
    },
    errors::{AppError, AppResult},
    extract::AppQuery,
    handlers::reports::attachment,
    middleware::auth::AuthUser,
    services::import::{self as svc, template},
    state::AppState,
};

fn kind_of(s: &str) -> AppResult<ImportKind> {
    ImportKind::parse(s).ok_or_else(|| AppError::NotFound("type d'import inconnu".into()))
}

/// POST /api/v1/imports/{kind}?mode=check|apply&depot_id&idempotency_key — Admin.
/// Corps = fichier brut (`text/csv` ou xlsx), 5 Mio au plus. 422 = rapport avec erreurs (apply).
#[utoipa::path(
    post, path = "/imports/{kind}", tag = "imports",
    params(("kind" = ImportKind, Path), ImportParams),
    request_body(content = String, content_type = "text/csv",
        description = "Fichier CSV (UTF-8, `;` ou `,`) ou Excel (.xlsx, Content-Type xlsx)"),
    responses(
        (status = 200, description = "Rapport de contrôle ou d'application", body = ImportReport),
        (status = 422, description = "Erreurs de lignes : rien n'est enregistré", body = ImportReport),
        (status = 413, description = "Fichier trop volumineux"),
        (status = 415, description = "Format refusé")
    )
)]
pub async fn run(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(kind): Path<String>,
    AppQuery(p): AppQuery<ImportParams>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<(StatusCode, Json<ImportReport>)> {
    let kind = kind_of(&kind)?;
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok());
    let (status, report) = svc::run(&state, &auth, kind, p, ct, &body).await?;
    Ok((status, Json(report)))
}

/// GET /api/v1/imports?kind&limit&offset — Admin : historique des reprises.
#[utoipa::path(
    get, path = "/imports", tag = "imports", params(ImportListParams),
    responses((status = 200, description = "Reprises enregistrées", body = [DataImportView]))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<ImportListParams>,
) -> AppResult<Json<Vec<DataImportView>>> {
    svc::list(&state, &auth, p).await.map(Json)
}

/// GET /api/v1/imports/templates/{kind}?format=xlsx|csv — Admin : modèle à remplir.
#[utoipa::path(
    get, path = "/imports/templates/{kind}", tag = "imports",
    params(("kind" = ImportKind, Path), TemplateParams),
    responses((status = 200, description = "Modèle XLSX ou CSV"))
)]
pub async fn template(
    auth: AuthUser,
    Path(kind): Path<String>,
    AppQuery(p): AppQuery<TemplateParams>,
) -> AppResult<impl IntoResponse> {
    let kind = kind_of(&kind)?;
    template::template(&auth, kind, p.format).map(attachment)
}
