use rust_decimal::Decimal;
use sqlx::PgConnection;

use crate::dto::settings::Currency;

async fn fetch(conn: &mut PgConnection, sql: &'static str) -> Result<Currency, sqlx::Error> {
    let (code, label, decimals, denominations): (String, String, i16, Vec<Decimal>) =
        sqlx::query_as(sql).fetch_one(conn).await?;
    Ok(Currency {
        code,
        label,
        decimals,
        denominations: denominations.into_iter().map(|d| d.normalize()).collect(),
    })
}

/// Devise courante (ligne unique de `currency_settings`).
pub async fn currency(conn: &mut PgConnection) -> Result<Currency, sqlx::Error> {
    fetch(
        conn,
        "SELECT code, label, decimals, denominations FROM currency_settings WHERE id",
    )
    .await
}

/// Devise courante verrouillée (modification).
pub async fn lock_currency(conn: &mut PgConnection) -> Result<Currency, sqlx::Error> {
    fetch(
        conn,
        "SELECT code, label, decimals, denominations FROM currency_settings WHERE id FOR UPDATE",
    )
    .await
}

pub async fn set_currency(conn: &mut PgConnection, c: &Currency) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE currency_settings SET code = $1, label = $2, decimals = $3, denominations = $4 \
         WHERE id",
    )
    .bind(&c.code)
    .bind(&c.label)
    .bind(c.decimals)
    .bind(&c.denominations)
    .execute(conn)
    .await?;
    Ok(())
}

/// Seuil de marge minimale global (ligne unique de `margin_settings`).
pub async fn margin(conn: &mut PgConnection) -> Result<Decimal, sqlx::Error> {
    let (v,): (Decimal,) =
        sqlx::query_as("SELECT min_margin_percent FROM margin_settings WHERE id")
            .fetch_one(conn)
            .await?;
    Ok(v)
}

/// Seuil de marge verrouillé (modification).
pub async fn lock_margin(conn: &mut PgConnection) -> Result<Decimal, sqlx::Error> {
    let (v,): (Decimal,) =
        sqlx::query_as("SELECT min_margin_percent FROM margin_settings WHERE id FOR UPDATE")
            .fetch_one(conn)
            .await?;
    Ok(v)
}

pub async fn set_margin(conn: &mut PgConnection, percent: Decimal) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE margin_settings SET min_margin_percent = $1 WHERE id")
        .bind(percent)
        .execute(conn)
        .await?;
    Ok(())
}
