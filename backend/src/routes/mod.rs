use std::path::Path;

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request},
    http::{HeaderValue, header},
    middleware::{self, Next},
    response::Response,
    routing::{get, patch, post, put},
};
use tower_http::{
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::{errors::AppError, handlers, state::AppState};

/// API seule (développement, tests) : toute route inconnue répond 404 JSON.
pub fn router(state: AppState) -> Router {
    finish(
        Router::new()
            .nest("/api", api())
            .fallback(|| async { AppError::NotFound("route introuvable".into()) }),
        state,
    )
}

/// API + interface web compilée (`frontend/dist`) servies par le même binaire (production) :
/// fichiers statiques, puis `index.html` pour les routes de l'application (React Router).
/// Sous `/api`, une route inconnue reste un 404 JSON (jamais la page HTML).
pub fn router_with_static(state: AppState, static_dir: &Path) -> Router {
    let index = static_dir.join("index.html");
    let spa = ServeDir::new(static_dir).fallback(ServeFile::new(index));
    finish(
        Router::new()
            .nest("/api", api())
            .fallback_service(spa)
            .layer(middleware::from_fn(static_headers)),
        state,
    )
}

fn finish(app: Router<AppState>, state: AppState) -> Router {
    app
        // Réponses JSON / pièces jointes : pas d'interprétation du type par le navigateur.
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// En-têtes des pages servies : fichiers `assets/` (nom haché par Vite) en cache permanent,
/// le reste (`index.html`) toujours revalidé pour qu'une mise à jour soit vue aussitôt ;
/// politique de sécurité du contenu (ressources du même site uniquement, pas d'iframe tierce).
async fn static_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_owned();
    let mut res = next.run(req).await;
    if path.starts_with("/api/") {
        return res;
    }
    let headers = res.headers_mut();
    let cache = if path.starts_with("/assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(concat!(
            "default-src 'self'; img-src 'self' data: blob:; ",
            "style-src 'self'; font-src 'self' data:; connect-src 'self'; ",
            "object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'",
        )),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    res
}

/// `/api/v1/...` ; toute autre route sous `/api` répond 404 JSON (aussi en mode statique).
fn api() -> Router<AppState> {
    Router::new()
        .nest("/v1", api_v1())
        .fallback(|| async { AppError::NotFound("route introuvable".into()) })
}

fn api_v1() -> Router<AppState> {
    Router::new()
        .route("/health", get(handlers::health::health))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/register", post(handlers::account::register))
        .route(
            "/auth/password-reset-requests",
            post(handlers::account::request_password_reset),
        )
        .route(
            "/password-reset-requests",
            get(handlers::account::list_reset_requests),
        )
        .route(
            "/password-reset-requests/{reset_request_id}/dismiss",
            post(handlers::account::dismiss_reset_request),
        )
        .route("/audit-logs", get(handlers::audit::list))
        .route("/auth/me", get(handlers::auth::me))
        .route("/auth/password", post(handlers::auth::change_password))
        .route(
            "/depots",
            get(handlers::depots::list).post(handlers::depots::create),
        )
        .route(
            "/depots/{depot_id}",
            get(handlers::depots::get).patch(handlers::depots::update),
        )
        .route(
            "/users",
            get(handlers::users::list).post(handlers::users::create),
        )
        .route(
            "/users/{user_id}",
            get(handlers::users::get)
                .patch(handlers::users::update)
                .delete(handlers::account::reject_registration),
        )
        .route(
            "/users/{user_id}/password",
            put(handlers::users::reset_password),
        )
        .route(
            "/users/{user_id}/commission-rate",
            put(handlers::commissions::set_rate),
        )
        .route(
            "/users/{user_id}/commission-rates",
            get(handlers::commissions::rates),
        )
        .route(
            "/accounting/accounts",
            get(handlers::accounting::list_accounts).post(handlers::accounting::create_account),
        )
        .route(
            "/accounting/accounts/{account_number}",
            patch(handlers::accounting::update_account)
                .delete(handlers::accounting::delete_account),
        )
        .route(
            "/accounting/mappings",
            get(handlers::accounting::list_mappings).put(handlers::accounting::set_mapping),
        )
        .route("/accounting/journal", get(handlers::accounting::journal))
        .route("/accounting/periods", get(handlers::accounting::periods))
        .route("/accounting/ledger", get(handlers::accounting::ledger))
        .route("/accounting/balance", get(handlers::accounting::balance))
        .route("/accounting/checks", get(handlers::accounting::checks))
        .route(
            "/accounting/journal/export",
            get(handlers::accounting::export_journal),
        )
        .route(
            "/accounting/ledger/export",
            get(handlers::accounting::export_ledger),
        )
        .route(
            "/accounting/balance/export",
            get(handlers::accounting::export_balance),
        )
        .route(
            "/accounting/periods/{period}/close",
            post(handlers::accounting::close_period),
        )
        .route(
            "/settings/currency",
            get(handlers::settings::currency).put(handlers::settings::set_currency),
        )
        .route(
            "/settings/margin",
            get(handlers::settings::margin).put(handlers::settings::set_margin),
        )
        .route(
            "/depots/{depot_id}/commissions",
            get(handlers::commissions::list),
        )
        .route(
            "/treasury/accounts",
            get(handlers::treasury::list_accounts).post(handlers::treasury::create_bank),
        )
        .route(
            "/treasury/accounts/{account_id}",
            patch(handlers::treasury::update_account),
        )
        .route(
            "/treasury/accounts/{account_id}/movements",
            get(handlers::treasury::movements),
        )
        .route(
            "/treasury/accounts/{account_id}/entries",
            post(handlers::treasury::manual_entry),
        )
        .route("/treasury/transfers", post(handlers::treasury::transfer))
        .route(
            "/expense-categories",
            get(handlers::expenses::categories).post(handlers::expenses::create_category),
        )
        .route(
            "/expense-categories/{expense_category_id}",
            patch(handlers::expenses::update_category),
        )
        .route(
            "/depots/{depot_id}/expenses",
            get(handlers::expenses::list).post(handlers::expenses::create),
        )
        .route(
            "/depots/{depot_id}/expenses/summary",
            get(handlers::expenses::summary),
        )
        .route("/expenses/{expense_id}", get(handlers::expenses::get))
        .route(
            "/expenses/{expense_id}/cancel",
            post(handlers::expenses::cancel),
        )
        .route(
            "/depots/{depot_id}/commissions/{seller_id}",
            get(handlers::commissions::statement),
        )
        .route(
            "/depots/{depot_id}/commissions/{seller_id}/payouts",
            post(handlers::commissions::pay),
        )
        .route(
            "/categories",
            get(handlers::catalog::list_categories).post(handlers::catalog::create_category),
        )
        .route(
            "/categories/{category_id}",
            patch(handlers::catalog::update_category).delete(handlers::catalog::delete_category),
        )
        .route(
            "/products",
            get(handlers::catalog::list_products).post(handlers::catalog::create_product),
        )
        .route(
            "/products/{product_id}",
            get(handlers::catalog::get_product).patch(handlers::catalog::update_product),
        )
        .route(
            "/products/{product_id}/packagings",
            post(handlers::catalog::add_packaging),
        )
        .route(
            "/products/{product_id}/packagings/{packaging_id}",
            patch(handlers::catalog::update_packaging),
        )
        .route("/depots/{depot_id}/stock", get(handlers::stock::list))
        .route(
            "/depots/{depot_id}/stock/movements",
            get(handlers::stock::movements),
        )
        .route(
            "/depots/{depot_id}/stock/replenishment",
            get(handlers::stock::replenishment),
        )
        .route("/receivables/overdue", get(handlers::receivables::overdue))
        .route(
            "/customers/{customer_id}/payment-term",
            get(handlers::receivables::get_payment_term)
                .put(handlers::receivables::put_payment_term),
        )
        .route("/notifications", get(handlers::notifications::list))
        .route(
            "/notifications/read-all",
            post(handlers::notifications::read_all),
        )
        .route(
            "/notifications/{notification_id}/read",
            post(handlers::notifications::read),
        )
        .route("/stock/activity", get(handlers::stock::activity))
        .route("/stock/totals", get(handlers::stock::totals))
        .route("/stock/depots", get(handlers::stock::depot_totals))
        .route(
            "/depots/{depot_id}/stock/adjustments",
            post(handlers::stock::adjust),
        )
        .route(
            "/depots/{depot_id}/stock/{product_id}/threshold",
            put(handlers::stock::set_threshold),
        )
        .route(
            "/depots/{depot_id}/sales",
            get(handlers::sales::list).post(handlers::sales::create),
        )
        .route("/depots/{depot_id}/sync/push", post(handlers::sync::push))
        .route(
            "/depots/{depot_id}/sync/snapshot",
            get(handlers::sync::snapshot),
        )
        .route("/depots/{depot_id}/sync/pull", get(handlers::sync::pull))
        .route(
            "/depots/{depot_id}/quotes",
            get(handlers::quotes::list).post(handlers::quotes::create),
        )
        .route("/quotes/{quote_id}", get(handlers::quotes::get))
        .route("/quotes/{quote_id}/cancel", post(handlers::quotes::cancel))
        .route(
            "/quotes/{quote_id}/convert",
            post(handlers::quotes::convert),
        )
        .route("/sales/{sale_id}/invoice", post(handlers::invoices::issue))
        .route("/depots/{depot_id}/invoices", get(handlers::invoices::list))
        .route("/invoices/{invoice_id}", get(handlers::invoices::get))
        .route("/invoices/{invoice_id}/pdf", get(handlers::invoices::pdf))
        .route(
            "/depots/{depot_id}/credit-notes",
            get(handlers::credit_notes::list),
        )
        .route(
            "/credit-notes/{credit_note_id}",
            get(handlers::credit_notes::get),
        )
        .route(
            "/credit-notes/{credit_note_id}/pdf",
            get(handlers::credit_notes::pdf),
        )
        .route("/sales/{sale_id}", get(handlers::sales::get))
        .route("/sales/{sale_id}/cancel", post(handlers::sales::cancel))
        .route(
            "/sales/{sale_id}/returns",
            get(handlers::sale_returns::list).post(handlers::sale_returns::create),
        )
        .route(
            "/depots/{depot_id}/cash-sessions",
            get(handlers::cash::list).post(handlers::cash::open),
        )
        .route("/cash-sessions/current", get(handlers::cash::current))
        .route("/cash-sessions/{cash_session_id}", get(handlers::cash::get))
        .route(
            "/cash-sessions/{cash_session_id}/movements",
            get(handlers::cash::movements).post(handlers::cash::add_movement),
        )
        .route(
            "/cash-sessions/{cash_session_id}/close",
            post(handlers::cash::close),
        )
        .route(
            "/customers",
            get(handlers::customers::list).post(handlers::customers::create),
        )
        .route(
            "/customers/{customer_id}",
            get(handlers::customers::get).patch(handlers::customers::update),
        )
        .route(
            "/customers/{customer_id}/ledger",
            get(handlers::customers::ledger),
        )
        .route(
            "/customers/{customer_id}/payments",
            post(handlers::customers::pay),
        )
        .route(
            "/suppliers",
            get(handlers::purchases::list_suppliers).post(handlers::purchases::create_supplier),
        )
        .route(
            "/suppliers/{supplier_id}",
            get(handlers::purchases::get_supplier).patch(handlers::purchases::update_supplier),
        )
        .route(
            "/suppliers/{supplier_id}/ledger",
            get(handlers::purchases::ledger),
        )
        .route(
            "/suppliers/{supplier_id}/payments",
            post(handlers::purchases::pay),
        )
        .route(
            "/depots/{depot_id}/purchases",
            get(handlers::purchases::list).post(handlers::purchases::create),
        )
        .route("/purchases/{purchase_id}", get(handlers::purchases::get))
        .route(
            "/depots/{depot_id}/purchase-orders",
            get(handlers::purchase_orders::list).post(handlers::purchase_orders::create),
        )
        .route(
            "/purchase-orders/{purchase_order_id}",
            get(handlers::purchase_orders::get),
        )
        .route(
            "/purchase-orders/{purchase_order_id}/receive",
            post(handlers::purchase_orders::receive),
        )
        .route(
            "/purchase-orders/{purchase_order_id}/close",
            post(handlers::purchase_orders::close),
        )
        .route(
            "/purchase-orders/{purchase_order_id}/cancel",
            post(handlers::purchase_orders::cancel),
        )
        .route(
            "/depots/{depot_id}/transfers",
            get(handlers::transfers::list).post(handlers::transfers::create),
        )
        .route("/transfers/{transfer_id}", get(handlers::transfers::get))
        .route(
            "/depots/{depot_id}/inventories",
            get(handlers::inventories::list).post(handlers::inventories::open),
        )
        .route(
            "/inventories/{inventory_id}",
            get(handlers::inventories::get),
        )
        .route(
            "/inventories/{inventory_id}/counts",
            put(handlers::inventories::count),
        )
        .route(
            "/inventories/{inventory_id}/validate",
            post(handlers::inventories::validate),
        )
        .route(
            "/inventories/{inventory_id}/cancel",
            post(handlers::inventories::cancel),
        )
        .route(
            "/containers",
            get(handlers::containers::list).post(handlers::containers::create),
        )
        .route(
            "/containers/{container_id}",
            patch(handlers::containers::update),
        )
        .route(
            "/products/{product_id}/packagings/{packaging_id}/containers",
            get(handlers::containers::get_composition).put(handlers::containers::set_composition),
        )
        .route(
            "/depots/{depot_id}/containers",
            get(handlers::containers::depot_balances),
        )
        .route(
            "/depots/{depot_id}/containers/movements",
            get(handlers::containers::movements).post(handlers::containers::operate),
        )
        .route(
            "/customers/{customer_id}/containers",
            get(handlers::containers::customer_balances),
        )
        .route(
            "/suppliers/{supplier_id}/containers",
            get(handlers::containers::supplier_balances),
        )
        .route(
            "/depots/{depot_id}/dashboard",
            get(handlers::reports::dashboard),
        )
        .route(
            "/depots/{depot_id}/reports/sales",
            get(handlers::reports::sales),
        )
        .route(
            "/depots/{depot_id}/reports/sales/export",
            get(handlers::reports::export_sales),
        )
        .route(
            "/depots/{depot_id}/reports/stock/export",
            get(handlers::reports::export_stock),
        )
        .route("/imports", get(handlers::imports::list))
        .route(
            "/imports/{kind}",
            post(handlers::imports::run).layer(DefaultBodyLimit::max(
                crate::services::import::MAX_FILE_BYTES,
            )),
        )
        .route(
            "/imports/templates/{kind}",
            get(handlers::imports::template),
        )
}
