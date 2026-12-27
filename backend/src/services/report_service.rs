//! Tableau de bord et rapports : lectures agrégées, Admin/Superuser, accès au dépôt contrôlé.
//! Montants exacts (aucune division ni arrondi : taux et moyennes calculés à l'affichage).
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashSet};
use tokio::sync::OnceCell;
use uuid::Uuid;

use crate::{
    dto::report::{
        ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesGroupBy, SalesReport,
        SalesReportParams, SalesReportRow, SalesReportTotals, SalesSummary, StockSummary,
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        report::{CountAmount, MethodTotal, ReturnTotals, SalesTotals},
        sale::PaymentMethod,
        user::Role,
    },
    repositories::report_repo as repo,
    state::AppState,
};

const VIEWERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_DAYS: i64 = 366;
const TOP_PRODUCTS: i64 = 5;

fn overflow() -> AppError {
    AppError::BadRequest("montant hors limites".into())
}

fn count_value(c: CountAmount) -> CountValue {
    CountValue {
        count: c.count,
        value: c.amount,
    }
}

/// Fuseaux de `pg_timezone_names`, chargés une fois par processus : la vue relit les
/// fichiers tz du serveur à chaque requête (~0,7 à 1,9 s), et la liste ne change pas
/// sans mise à jour de PostgreSQL. Un échec de chargement n'est pas mis en cache.
static TIMEZONES: OnceCell<HashSet<String>> = OnceCell::const_new();

async fn timezones(state: &AppState) -> AppResult<&'static HashSet<String>> {
    Ok(TIMEZONES
        .get_or_try_init(|| async {
            repo::timezone_names(&state.db)
                .await
                .map(|names| names.into_iter().collect())
        })
        .await?)
}

/// Préchargement au démarrage (facultatif) : la première requête de rapport n'attend pas.
pub async fn warm_timezones(state: &AppState) -> AppResult<()> {
    timezones(state).await.map(|_| ())
}

/// Fuseau connu de PostgreSQL (configuration au démarrage).
pub async fn is_known_timezone(db: &sqlx::PgPool, tz: &str) -> AppResult<bool> {
    Ok(repo::timezone_names(db).await?.iter().any(|n| n == tz))
}

async fn timezone(state: &AppState, tz: Option<&str>) -> AppResult<String> {
    let tz = tz.map(str::trim).filter(|t| !t.is_empty()).unwrap_or("UTC");
    if tz.len() > 64 || !timezones(state).await?.contains(tz) {
        return Err(AppError::BadRequest(format!(
            "fuseau horaire inconnu : {tz}"
        )));
    }
    Ok(tz.to_string())
}

/// Contrôle de période : from < to, au plus `MAX_DAYS` jours.
pub fn check_period(from: DateTime<Utc>, to: DateTime<Utc>) -> AppResult<()> {
    if from >= to {
        return Err(AppError::BadRequest(
            "période invalide : from doit précéder to".into(),
        ));
    }
    if to - from > Duration::days(MAX_DAYS) {
        return Err(AppError::BadRequest(format!(
            "période limitée à {MAX_DAYS} jours"
        )));
    }
    Ok(())
}

/// Résumé des ventes ; espèces nettes de la monnaie rendue ; CA, coût et marge nets des retours
/// de la période (coût net des seuls articles remis en stock).
pub fn sales_summary(
    t: SalesTotals,
    methods: Vec<MethodTotal>,
    r: ReturnTotals,
    refunds: Vec<MethodTotal>,
) -> AppResult<SalesSummary> {
    let mut payments: BTreeMap<String, Decimal> =
        methods.into_iter().map(|m| (m.method, m.amount)).collect();
    if let Some(cash) = payments.get_mut(PaymentMethod::Cash.as_str()) {
        *cash = cash.checked_sub(t.change_total).ok_or_else(overflow)?;
    }
    let revenue = t.revenue.checked_sub(r.refund_total).ok_or_else(overflow)?;
    let cost = t.cost.checked_sub(r.restocked_cost).ok_or_else(overflow)?;
    Ok(SalesSummary {
        sales_count: t.sales_count,
        cancelled_count: t.cancelled_count,
        gross_revenue: t.revenue,
        margin: revenue.checked_sub(cost).ok_or_else(overflow)?,
        revenue,
        cost,
        returns_count: r.returns_count,
        returns_total: r.refund_total,
        refunds: refunds.into_iter().map(|m| (m.method, m.amount)).collect(),
        discount_total: t.discount_total,
        deposit_total: t.deposit_total,
        payments,
    })
}

pub async fn dashboard(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: PeriodParams,
) -> AppResult<Dashboard> {
    auth.require_role(VIEWERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let tz = timezone(state, p.tz.as_deref()).await?;
    let from = match p.from {
        Some(f) => f,
        None => repo::day_start(&state.db, &tz).await?,
    };
    let to = p.to.unwrap_or(from + Duration::days(1));
    check_period(from, to)?;

    let db = &state.db;
    let totals = repo::sales_totals(db, depot_id, from, to).await?;
    let methods = repo::payments_by_method(db, depot_id, from, to).await?;
    let returns = repo::returns_totals(db, depot_id, from, to).await?;
    let refunds = repo::refunds_by_method(db, depot_id, from, to).await?;
    let stock = repo::stock_totals(db, depot_id).await?;
    let todo = repo::todo_counts(db, depot_id, &tz, auth.role == Role::Admin).await?;
    Ok(Dashboard {
        sales: sales_summary(totals, methods, returns, refunds)?,
        purchases: count_value(repo::purchases_totals(db, depot_id, from, to).await?),
        stock: StockSummary {
            stock_value: stock.stock_value,
            products_in_stock: stock.products_in_stock,
            low_stock_count: stock.low_stock_count,
            to_regularize: stock.to_regularize,
        },
        open_cash: count_value(repo::open_cash(db, depot_id).await?),
        receivables: count_value(repo::receivables(db).await?),
        payables: count_value(repo::payables(db).await?),
        containers: ContainersSummary {
            empties: count_value(repo::empties_value(db, depot_id).await?),
            held_by_customers: count_value(repo::customer_containers_value(db).await?),
        },
        top_products: repo::top_products(db, depot_id, from, to, TOP_PRODUCTS).await?,
        todo,
        period: Period { from, to, tz },
    })
}

pub async fn sales_report(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SalesReportParams,
) -> AppResult<SalesReport> {
    auth.require_role(VIEWERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let tz = timezone(state, p.tz.as_deref()).await?;
    let to = p.to.unwrap_or_else(Utc::now);
    let from = p.from.unwrap_or(to - Duration::days(30));
    check_period(from, to)?;

    let db = &state.db;
    let raw = match p.group_by {
        SalesGroupBy::Day => repo::sales_by_day(db, depot_id, from, to, &tz).await?,
        SalesGroupBy::Product => repo::sales_by_product(db, depot_id, from, to).await?,
        SalesGroupBy::Seller => repo::sales_by_seller(db, depot_id, from, to).await?,
    };
    let (mut revenue, mut cost, mut returns) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    let mut rows = Vec::with_capacity(raw.len());
    for r in raw {
        revenue = revenue.checked_add(r.revenue).ok_or_else(overflow)?;
        cost = cost.checked_add(r.cost).ok_or_else(overflow)?;
        returns = returns.checked_add(r.returns).ok_or_else(overflow)?;
        rows.push(SalesReportRow {
            margin: r.revenue.checked_sub(r.cost).ok_or_else(overflow)?,
            key: r.key,
            label: r.label,
            sales_count: r.sales_count,
            quantity_base: r.quantity_base,
            revenue: r.revenue,
            cost: r.cost,
            returns: r.returns,
        });
    }
    Ok(SalesReport {
        period: Period { from, to, tz },
        rows,
        totals: SalesReportTotals {
            margin: revenue.checked_sub(cost).ok_or_else(overflow)?,
            revenue,
            cost,
            returns,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(change: i64) -> SalesTotals {
        SalesTotals {
            sales_count: 2,
            cancelled_count: 1,
            revenue: Decimal::from(1000),
            cost: Decimal::from(600),
            discount_total: Decimal::ZERO,
            deposit_total: Decimal::ZERO,
            change_total: Decimal::from(change),
        }
    }

    #[test]
    fn cash_is_net_of_change_and_margin_exact() -> AppResult<()> {
        let none = ReturnTotals {
            returns_count: 0,
            refund_total: Decimal::ZERO,
            restocked_cost: Decimal::ZERO,
        };
        let s = sales_summary(
            totals(50),
            vec![
                MethodTotal {
                    method: "cash".into(),
                    amount: Decimal::from(800),
                },
                MethodTotal {
                    method: "card".into(),
                    amount: Decimal::from(250),
                },
            ],
            none,
            vec![],
        )?;
        assert_eq!(s.payments.get("cash"), Some(&Decimal::from(750)));
        assert_eq!(s.payments.get("card"), Some(&Decimal::from(250)));
        assert_eq!(s.margin, Decimal::from(400));
        Ok(())
    }

    #[test]
    fn returns_reduce_revenue_and_only_restocked_cost() -> AppResult<()> {
        // Ventes 1000 / coût 600 ; retours remboursés 300, dont 150 de coût remis en stock
        // (un article défectueux non remis reste une perte).
        let r = ReturnTotals {
            returns_count: 2,
            refund_total: Decimal::from(300),
            restocked_cost: Decimal::from(150),
        };
        let refunds = vec![MethodTotal {
            method: "cash".into(),
            amount: Decimal::from(300),
        }];
        let s = sales_summary(totals(0), vec![], r, refunds)?;
        assert_eq!(
            (s.gross_revenue, s.revenue),
            (Decimal::from(1000), Decimal::from(700))
        );
        assert_eq!((s.cost, s.margin), (Decimal::from(450), Decimal::from(250)));
        assert_eq!(s.refunds.get("cash"), Some(&Decimal::from(300)));
        Ok(())
    }

    #[test]
    fn period_bounds() {
        let now = Utc::now();
        assert!(check_period(now, now).is_err());
        assert!(check_period(now, now - Duration::days(1)).is_err());
        assert!(check_period(now - Duration::days(367), now).is_err());
        assert!(check_period(now - Duration::days(30), now).is_ok());
    }
}
