//! Spécification OpenAPI générée depuis le code (`utoipa`), versionnée dans `openapi.json`
//! (régénérer : `cargo run --bin openapi > openapi.json`). Utilisée par le scan DAST HawkScan.
//! Chemins annotés relatifs à `/api/v1` (préfixe ajouté par [`document`]) ; corps et paramètres
//! documentés, réponses par code uniquement.

use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::handlers;

pub const API_PREFIX: &str = "/api/v1";

#[derive(OpenApi)]
#[openapi(
    info(title = "GStock27 API", description = "Gestion commerciale — dépôts de boissons"),
    modifiers(&BearerAuth),
    security(("bearer" = [])),
    paths(
        handlers::health::health,
        handlers::auth::login,
        handlers::auth::me,
        handlers::auth::change_password,
        handlers::account::register,
        handlers::account::request_password_reset,
        handlers::account::list_reset_requests,
        handlers::account::dismiss_reset_request,
        handlers::account::reject_registration,
        handlers::users::list,
        handlers::users::get,
        handlers::users::create,
        handlers::users::update,
        handlers::users::reset_password,
        handlers::depots::list,
        handlers::depots::get,
        handlers::depots::create,
        handlers::depots::update,
        handlers::audit::list,
        handlers::commissions::set_rate,
        handlers::commissions::rates,
        handlers::commissions::list,
        handlers::commissions::statement,
        handlers::commissions::pay,
        handlers::accounting::list_accounts,
        handlers::accounting::create_account,
        handlers::accounting::update_account,
        handlers::accounting::delete_account,
        handlers::accounting::list_mappings,
        handlers::accounting::set_mapping,
        handlers::accounting::journal,
        handlers::accounting::periods,
        handlers::accounting::close_period,
        handlers::accounting::ledger,
        handlers::accounting::balance,
        handlers::accounting::checks,
        handlers::accounting::export_journal,
        handlers::accounting::export_ledger,
        handlers::accounting::export_balance,
        handlers::settings::currency,
        handlers::settings::set_currency,
        handlers::settings::margin,
        handlers::settings::set_margin,
        handlers::treasury::list_accounts,
        handlers::treasury::create_bank,
        handlers::treasury::update_account,
        handlers::treasury::movements,
        handlers::treasury::manual_entry,
        handlers::treasury::transfer,
        handlers::expenses::categories,
        handlers::expenses::create_category,
        handlers::expenses::update_category,
        handlers::expenses::create,
        handlers::expenses::list,
        handlers::expenses::summary,
        handlers::expenses::get,
        handlers::expenses::cancel,
        handlers::catalog::list_categories,
        handlers::catalog::create_category,
        handlers::catalog::update_category,
        handlers::catalog::delete_category,
        handlers::catalog::list_products,
        handlers::catalog::get_product,
        handlers::catalog::create_product,
        handlers::catalog::update_product,
        handlers::catalog::add_packaging,
        handlers::catalog::update_packaging,
        handlers::stock::list,
        handlers::stock::movements,
        handlers::stock::activity,
        handlers::stock::replenishment,
        handlers::notifications::list,
        handlers::receivables::get_payment_term,
        handlers::receivables::put_payment_term,
        handlers::receivables::overdue,
        handlers::notifications::read,
        handlers::notifications::read_all,
        handlers::stock::totals,
        handlers::stock::depot_totals,
        handlers::stock::adjust,
        handlers::stock::set_threshold,
        handlers::cash::open,
        handlers::cash::list,
        handlers::cash::current,
        handlers::cash::get,
        handlers::cash::movements,
        handlers::cash::add_movement,
        handlers::cash::close,
        handlers::customers::list,
        handlers::customers::create,
        handlers::customers::get,
        handlers::customers::update,
        handlers::customers::ledger,
        handlers::customers::pay,
        handlers::sales::create,
        handlers::sales::list,
        handlers::sales::cancel,
        handlers::sales::get,
        handlers::sync::push,
        handlers::sync::snapshot,
        handlers::sync::pull,
        handlers::sale_returns::create,
        handlers::sale_returns::list,
        handlers::quotes::create,
        handlers::quotes::list,
        handlers::quotes::get,
        handlers::quotes::cancel,
        handlers::quotes::convert,
        handlers::invoices::issue,
        handlers::invoices::list,
        handlers::invoices::get,
        handlers::invoices::pdf,
        handlers::credit_notes::list,
        handlers::credit_notes::get,
        handlers::credit_notes::pdf,
        handlers::purchases::list_suppliers,
        handlers::purchases::create_supplier,
        handlers::purchases::get_supplier,
        handlers::purchases::update_supplier,
        handlers::purchases::ledger,
        handlers::purchases::pay,
        handlers::purchases::list,
        handlers::purchases::create,
        handlers::purchases::get,
        handlers::purchase_orders::list,
        handlers::purchase_orders::create,
        handlers::purchase_orders::get,
        handlers::purchase_orders::receive,
        handlers::purchase_orders::close,
        handlers::purchase_orders::cancel,
        handlers::transfers::list,
        handlers::transfers::create,
        handlers::transfers::get,
        handlers::inventories::list,
        handlers::inventories::open,
        handlers::inventories::get,
        handlers::inventories::count,
        handlers::inventories::validate,
        handlers::inventories::cancel,
        handlers::containers::list,
        handlers::containers::create,
        handlers::containers::update,
        handlers::containers::get_composition,
        handlers::containers::set_composition,
        handlers::containers::depot_balances,
        handlers::containers::movements,
        handlers::containers::operate,
        handlers::containers::customer_balances,
        handlers::containers::supplier_balances,
        handlers::reports::dashboard,
        handlers::reports::sales,
        handlers::reports::export_sales,
        handlers::reports::export_stock,
        handlers::imports::run,
        handlers::imports::list,
        handlers::imports::template,
    ),
    // Énumérations utilisées seulement en paramètres de requête (`IntoParams`) : utoipa ne les
    // collecte pas, la `$ref` resterait sans définition (`tests/openapi.rs` le vérifie).
    components(schemas(
        crate::dto::expense::ExpenseStatus,
        crate::dto::purchase_order::OrderStatusParam,
        crate::dto::quote::QuoteStatusParam,
        crate::dto::sale::SaleStatusParam,
        crate::dto::report::SalesGroupBy,
        crate::dto::report::ExportFormatParam,
        crate::dto::accounting::JournalExportFormat,
        crate::dto::transfer::TransferDirection,
        crate::dto::import::ImportKind,
        crate::dto::import::ImportMode,
        crate::dto::import::TemplateFormat,
    ))
)]
struct ApiDoc;

/// Jeton JWT (`POST /auth/login`) en `Authorization: Bearer`.
struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

/// Document complet, chemins préfixés par [`API_PREFIX`].
pub fn document() -> utoipa::openapi::OpenApi {
    let mut doc = ApiDoc::openapi();
    let paths = std::mem::take(&mut doc.paths.paths);
    doc.paths.paths = paths
        .into_iter()
        .map(|(path, item)| (format!("{API_PREFIX}{path}"), item))
        .collect();
    doc
}
