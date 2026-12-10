use axum::{
    Router,
    http::{HeaderValue, header},
    routing::{get, patch, post, put},
};
use tower_http::{set_header::SetResponseHeaderLayer, trace::TraceLayer};

use crate::{errors::AppError, handlers, state::AppState};

pub fn router(state: AppState) -> Router {
    let v1 = Router::new()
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
            "/password-reset-requests/{id}/dismiss",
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
            "/depots/{id}",
            get(handlers::depots::get).patch(handlers::depots::update),
        )
        .route(
            "/users",
            get(handlers::users::list).post(handlers::users::create),
        )
        .route(
            "/users/{id}",
            get(handlers::users::get)
                .patch(handlers::users::update)
                .delete(handlers::account::reject_registration),
        )
        .route("/users/{id}/password", put(handlers::users::reset_password))
        .route(
            "/users/{id}/commission-rate",
            put(handlers::commissions::set_rate),
        )
        .route(
            "/users/{id}/commission-rates",
            get(handlers::commissions::rates),
        )
        .route("/depots/{id}/commissions", get(handlers::commissions::list))
        .route(
            "/treasury/accounts",
            get(handlers::treasury::list_accounts).post(handlers::treasury::create_bank),
        )
        .route(
            "/treasury/accounts/{id}",
            patch(handlers::treasury::update_account),
        )
        .route(
            "/treasury/accounts/{id}/movements",
            get(handlers::treasury::movements),
        )
        .route(
            "/treasury/accounts/{id}/entries",
            post(handlers::treasury::manual_entry),
        )
        .route("/treasury/transfers", post(handlers::treasury::transfer))
        .route(
            "/expense-categories",
            get(handlers::expenses::categories).post(handlers::expenses::create_category),
        )
        .route(
            "/expense-categories/{id}",
            patch(handlers::expenses::update_category),
        )
        .route(
            "/depots/{id}/expenses",
            get(handlers::expenses::list).post(handlers::expenses::create),
        )
        .route(
            "/depots/{id}/expenses/summary",
            get(handlers::expenses::summary),
        )
        .route("/expenses/{id}", get(handlers::expenses::get))
        .route("/expenses/{id}/cancel", post(handlers::expenses::cancel))
        .route(
            "/depots/{id}/commissions/{seller_id}",
            get(handlers::commissions::statement),
        )
        .route(
            "/depots/{id}/commissions/{seller_id}/payouts",
            post(handlers::commissions::pay),
        )
        .route(
            "/categories",
            get(handlers::catalog::list_categories).post(handlers::catalog::create_category),
        )
        .route(
            "/categories/{id}",
            patch(handlers::catalog::update_category),
        )
        .route(
            "/products",
            get(handlers::catalog::list_products).post(handlers::catalog::create_product),
        )
        .route(
            "/products/{id}",
            get(handlers::catalog::get_product).patch(handlers::catalog::update_product),
        )
        .route(
            "/products/{id}/packagings",
            post(handlers::catalog::add_packaging),
        )
        .route(
            "/products/{id}/packagings/{packaging_id}",
            patch(handlers::catalog::update_packaging),
        )
        .route("/depots/{id}/stock", get(handlers::stock::list))
        .route(
            "/depots/{id}/stock/movements",
            get(handlers::stock::movements),
        )
        .route(
            "/depots/{id}/stock/adjustments",
            post(handlers::stock::adjust),
        )
        .route(
            "/depots/{id}/stock/{product_id}/threshold",
            put(handlers::stock::set_threshold),
        )
        .route(
            "/depots/{id}/sales",
            get(handlers::sales::list).post(handlers::sales::create),
        )
        .route(
            "/depots/{id}/quotes",
            get(handlers::quotes::list).post(handlers::quotes::create),
        )
        .route("/quotes/{id}", get(handlers::quotes::get))
        .route("/quotes/{id}/cancel", post(handlers::quotes::cancel))
        .route("/quotes/{id}/convert", post(handlers::quotes::convert))
        .route("/sales/{id}/invoice", post(handlers::invoices::issue))
        .route("/depots/{id}/invoices", get(handlers::invoices::list))
        .route("/invoices/{id}", get(handlers::invoices::get))
        .route("/invoices/{id}/pdf", get(handlers::invoices::pdf))
        .route(
            "/depots/{id}/credit-notes",
            get(handlers::credit_notes::list),
        )
        .route("/credit-notes/{id}", get(handlers::credit_notes::get))
        .route("/credit-notes/{id}/pdf", get(handlers::credit_notes::pdf))
        .route("/sales/{id}", get(handlers::sales::get))
        .route("/sales/{id}/cancel", post(handlers::sales::cancel))
        .route(
            "/sales/{id}/returns",
            get(handlers::sale_returns::list).post(handlers::sale_returns::create),
        )
        .route(
            "/depots/{id}/cash-sessions",
            get(handlers::cash::list).post(handlers::cash::open),
        )
        .route("/cash-sessions/current", get(handlers::cash::current))
        .route("/cash-sessions/{id}", get(handlers::cash::get))
        .route(
            "/cash-sessions/{id}/movements",
            post(handlers::cash::add_movement),
        )
        .route("/cash-sessions/{id}/close", post(handlers::cash::close))
        .route(
            "/customers",
            get(handlers::customers::list).post(handlers::customers::create),
        )
        .route(
            "/customers/{id}",
            get(handlers::customers::get).patch(handlers::customers::update),
        )
        .route("/customers/{id}/ledger", get(handlers::customers::ledger))
        .route("/customers/{id}/payments", post(handlers::customers::pay))
        .route(
            "/suppliers",
            get(handlers::purchases::list_suppliers).post(handlers::purchases::create_supplier),
        )
        .route(
            "/suppliers/{id}",
            get(handlers::purchases::get_supplier).patch(handlers::purchases::update_supplier),
        )
        .route("/suppliers/{id}/ledger", get(handlers::purchases::ledger))
        .route("/suppliers/{id}/payments", post(handlers::purchases::pay))
        .route(
            "/depots/{id}/purchases",
            get(handlers::purchases::list).post(handlers::purchases::create),
        )
        .route("/purchases/{id}", get(handlers::purchases::get))
        .route(
            "/depots/{id}/purchase-orders",
            get(handlers::purchase_orders::list).post(handlers::purchase_orders::create),
        )
        .route("/purchase-orders/{id}", get(handlers::purchase_orders::get))
        .route(
            "/purchase-orders/{id}/receive",
            post(handlers::purchase_orders::receive),
        )
        .route(
            "/purchase-orders/{id}/close",
            post(handlers::purchase_orders::close),
        )
        .route(
            "/purchase-orders/{id}/cancel",
            post(handlers::purchase_orders::cancel),
        )
        .route(
            "/depots/{id}/transfers",
            get(handlers::transfers::list).post(handlers::transfers::create),
        )
        .route("/transfers/{id}", get(handlers::transfers::get))
        .route(
            "/depots/{id}/inventories",
            get(handlers::inventories::list).post(handlers::inventories::open),
        )
        .route("/inventories/{id}", get(handlers::inventories::get))
        .route(
            "/inventories/{id}/counts",
            put(handlers::inventories::count),
        )
        .route(
            "/inventories/{id}/validate",
            post(handlers::inventories::validate),
        )
        .route(
            "/inventories/{id}/cancel",
            post(handlers::inventories::cancel),
        )
        .route(
            "/containers",
            get(handlers::containers::list).post(handlers::containers::create),
        )
        .route("/containers/{id}", patch(handlers::containers::update))
        .route(
            "/products/{id}/packagings/{packaging_id}/containers",
            get(handlers::containers::get_composition).put(handlers::containers::set_composition),
        )
        .route(
            "/depots/{id}/containers",
            get(handlers::containers::depot_balances),
        )
        .route(
            "/depots/{id}/containers/movements",
            get(handlers::containers::movements).post(handlers::containers::operate),
        )
        .route(
            "/customers/{id}/containers",
            get(handlers::containers::customer_balances),
        )
        .route(
            "/suppliers/{id}/containers",
            get(handlers::containers::supplier_balances),
        )
        .route("/depots/{id}/dashboard", get(handlers::reports::dashboard))
        .route("/depots/{id}/reports/sales", get(handlers::reports::sales))
        .route(
            "/depots/{id}/reports/sales/export",
            get(handlers::reports::export_sales),
        )
        .route(
            "/depots/{id}/reports/stock/export",
            get(handlers::reports::export_stock),
        );

    Router::new()
        .nest("/api/v1", v1)
        .fallback(|| async { AppError::NotFound("route introuvable".into()) })
        // Réponses JSON / pièces jointes : pas d'interprétation du type par le navigateur.
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
