use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};

use crate::{
    dto::accounting::{
        AccountView, BalanceExportParams, BalanceParams, BalanceView, ChecksParams, ChecksView,
        CreateAccount, JournalExportParams, JournalParams, JournalView, LedgerExportParams,
        LedgerParams, LedgerView, MappingView, PeriodView, SetMapping, UpdateAccount,
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    handlers::reports::attachment,
    middleware::auth::AuthUser,
    services::{
        accounting_chart as svc, accounting_close_service, accounting_export_service,
        accounting_service,
    },
    state::AppState,
};

/// GET /api/v1/accounting/accounts — Admin : plan de comptes.
#[utoipa::path(
    get, path = "/accounting/accounts", tag = "accounting",
    responses((status = 200, description = "Plan de comptes", body = Vec<AccountView>), (status = 403, description = "Admin uniquement"))
)]
pub async fn list_accounts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<AccountView>>> {
    svc::list_accounts(&state, &auth).await.map(Json)
}

/// POST /api/v1/accounting/accounts — Admin, audité.
#[utoipa::path(
    post, path = "/accounting/accounts", tag = "accounting", request_body = CreateAccount,
    responses(
        (status = 201, description = "Compte créé", body = AccountView),
        (status = 400, description = "Numéro ou libellé invalide"),
        (status = 403, description = "Admin uniquement"),
        (status = 409, description = "Numéro déjà existant")
    )
)]
pub async fn create_account(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateAccount>,
) -> AppResult<(StatusCode, Json<AccountView>)> {
    let v = svc::create_account(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(v)))
}

/// PATCH /api/v1/accounting/accounts/{account_number} — Admin, audité.
#[utoipa::path(
    patch, path = "/accounting/accounts/{account_number}", tag = "accounting",
    params(("account_number" = String, Path)), request_body = UpdateAccount,
    responses(
        (status = 200, description = "Compte modifié", body = AccountView),
        (status = 400, description = "Libellé invalide"),
        (status = 404, description = "Introuvable"),
        (status = 409, description = "Compte affecté : désactivation refusée")
    )
)]
pub async fn update_account(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(account_number): Path<String>,
    AppJson(req): AppJson<UpdateAccount>,
) -> AppResult<Json<AccountView>> {
    svc::update_account(&state, &auth, &account_number, req)
        .await
        .map(Json)
}

/// DELETE /api/v1/accounting/accounts/{account_number} — Admin, si jamais utilisé.
#[utoipa::path(
    delete, path = "/accounting/accounts/{account_number}", tag = "accounting",
    params(("account_number" = String, Path)),
    responses(
        (status = 204, description = "Compte supprimé"),
        (status = 404, description = "Introuvable"),
        (status = 409, description = "Compte utilisé")
    )
)]
pub async fn delete_account(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(account_number): Path<String>,
) -> AppResult<StatusCode> {
    svc::delete_account(&state, &auth, &account_number).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/accounting/mappings — Admin : affectations effectives (défauts inclus).
#[utoipa::path(
    get, path = "/accounting/mappings", tag = "accounting",
    responses((status = 200, description = "Affectations", body = Vec<MappingView>), (status = 403, description = "Admin uniquement"))
)]
pub async fn list_mappings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<MappingView>>> {
    svc::list_mappings(&state, &auth).await.map(Json)
}

/// PUT /api/v1/accounting/mappings — Admin, audité ; `account_number` absent = défaut.
#[utoipa::path(
    put, path = "/accounting/mappings", tag = "accounting", request_body = SetMapping,
    responses(
        (status = 200, description = "Affectation effective", body = MappingView),
        (status = 400, description = "Rôle, clé ou compte invalide"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn set_mapping(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<SetMapping>,
) -> AppResult<Json<MappingView>> {
    svc::set_mapping(&state, &auth, req).await.map(Json)
}

/// GET /api/v1/accounting/journal — Admin : écritures du mois (brouillard provisoire).
#[utoipa::path(
    get, path = "/accounting/journal", tag = "accounting", params(JournalParams),
    responses(
        (status = 200, description = "Journal du mois", body = JournalView),
        (status = 400, description = "Période invalide ou future"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn journal(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<JournalParams>,
) -> AppResult<Json<JournalView>> {
    accounting_service::journal(&state, &auth, params)
        .await
        .map(Json)
}

/// GET /api/v1/accounting/periods — Admin : mois de la première opération au mois courant.
#[utoipa::path(
    get, path = "/accounting/periods", tag = "accounting",
    responses(
        (status = 200, description = "Périodes, de la plus récente à la plus ancienne", body = Vec<PeriodView>),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn periods(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<PeriodView>>> {
    accounting_close_service::periods(&state, &auth)
        .await
        .map(Json)
}

/// POST /api/v1/accounting/periods/{period}/close — Admin, auditée : fige et numérote le mois.
#[utoipa::path(
    post, path = "/accounting/periods/{period}/close", tag = "accounting",
    params(("period" = String, Path, description = "AAAA-MM", example = "2026-11")),
    responses(
        (status = 201, description = "Mois clos", body = PeriodView),
        (status = 400, description = "Format invalide, mois courant ou futur"),
        (status = 403, description = "Admin uniquement"),
        (status = 409, description = "Déjà clos, mois précédent ouvert ou écriture déséquilibrée")
    )
)]
pub async fn close_period(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(period): Path<String>,
) -> AppResult<(StatusCode, Json<PeriodView>)> {
    let v = accounting_close_service::close(&state, &auth, &period).await?;
    Ok((StatusCode::CREATED, Json(v)))
}

/// GET /api/v1/accounting/ledger — Admin : grand livre d'un compte (et d'un auxiliaire).
#[utoipa::path(
    get, path = "/accounting/ledger", tag = "accounting", params(LedgerParams),
    responses(
        (status = 200, description = "Grand livre", body = LedgerView),
        (status = 400, description = "Compte manquant, période invalide ou future, plage inversée"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn ledger(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<LedgerParams>,
) -> AppResult<Json<LedgerView>> {
    accounting_close_service::ledger(&state, &auth, params)
        .await
        .map(Json)
}

/// GET /api/v1/accounting/balance — Admin : balance générale (ou auxiliaire).
#[utoipa::path(
    get, path = "/accounting/balance", tag = "accounting", params(BalanceParams),
    responses(
        (status = 200, description = "Balance", body = BalanceView),
        (status = 400, description = "Période invalide ou future, plage inversée"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn balance(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<BalanceParams>,
) -> AppResult<Json<BalanceView>> {
    accounting_close_service::balance(&state, &auth, params)
        .await
        .map(Json)
}

/// GET /api/v1/accounting/checks — Admin : points à vérifier avant clôture.
#[utoipa::path(
    get, path = "/accounting/checks", tag = "accounting", params(ChecksParams),
    responses(
        (status = 200, description = "Points à vérifier", body = ChecksView),
        (status = 400, description = "Période invalide ou future"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn checks(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<ChecksParams>,
) -> AppResult<Json<ChecksView>> {
    accounting_close_service::checks(&state, &auth, params)
        .await
        .map(Json)
}

/// GET /api/v1/accounting/journal/export — Admin : journal du mois en CSV ou Excel.
#[utoipa::path(
    get, path = "/accounting/journal/export", tag = "accounting", params(JournalExportParams),
    responses(
        (status = 200, description = "Pièce jointe CSV (UTF-8 avec BOM, `;`) ou XLSX"),
        (status = 400, description = "Format ou période invalide"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn export_journal(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<JournalExportParams>,
) -> AppResult<impl IntoResponse> {
    accounting_export_service::journal(&state, &auth, params)
        .await
        .map(attachment)
}

/// GET /api/v1/accounting/ledger/export — Admin : grand livre en Excel ou PDF.
#[utoipa::path(
    get, path = "/accounting/ledger/export", tag = "accounting", params(LedgerExportParams),
    responses(
        (status = 200, description = "Pièce jointe XLSX ou PDF"),
        (status = 400, description = "Format, compte ou période invalide"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn export_ledger(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<LedgerExportParams>,
) -> AppResult<impl IntoResponse> {
    accounting_export_service::ledger(&state, &auth, params)
        .await
        .map(attachment)
}

/// GET /api/v1/accounting/balance/export — Admin : balance en Excel ou PDF.
#[utoipa::path(
    get, path = "/accounting/balance/export", tag = "accounting", params(BalanceExportParams),
    responses(
        (status = 200, description = "Pièce jointe XLSX ou PDF"),
        (status = 400, description = "Format ou période invalide"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn export_balance(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(params): AppQuery<BalanceExportParams>,
) -> AppResult<impl IntoResponse> {
    accounting_export_service::balance(&state, &auth, params)
        .await
        .map(attachment)
}
