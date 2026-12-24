//! Migration 0030 sur des données existantes : on retire la colonne, on insère un produit au
//! format d'avant 0030, puis on rejoue le fichier de migration. Les lignes existantes doivent
//! garder leurs valeurs et `purchase_price` doit valoir NULL (non saisi).

use sqlx::PgPool;

const MIGRATION_0030: &str = include_str!("../migrations/0030_packaging_purchase_price.sql");

#[sqlx::test]
async fn migration_0030_keeps_existing_packagings(db: PgPool) -> sqlx::Result<()> {
    // Revenir à l'état d'avant 0030 (la base de test a déjà toutes les migrations).
    sqlx::raw_sql("ALTER TABLE product_packagings DROP COLUMN purchase_price")
        .execute(&db)
        .await?;

    let product_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO products (sku, name) VALUES ('TEST-SKU-1', 'Produit de test') RETURNING id",
    )
    .fetch_one(&db)
    .await?;
    sqlx::query(
        "INSERT INTO product_packagings
             (product_id, name, units_per_package, is_base, price_retail, price_wholesale)
         VALUES ($1, 'Unité', 1, TRUE, 650, NULL), ($1, 'Casier', 24, FALSE, NULL, 15000)",
    )
    .bind(product_id)
    .execute(&db)
    .await?;

    sqlx::raw_sql(MIGRATION_0030).execute(&db).await?;

    // (nom, unités, prix détail, prix gros, prix d'achat)
    type Row = (String, i32, Option<String>, Option<String>, Option<String>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT name, units_per_package, price_retail::text, price_wholesale::text,
                purchase_price::text
           FROM product_packagings WHERE product_id = $1 ORDER BY units_per_package",
    )
    .bind(product_id)
    .fetch_all(&db)
    .await?;

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "Unité");
    assert_eq!(rows[0].2.as_deref(), Some("650"));
    assert_eq!(
        rows[0].4, None,
        "prix d'achat non saisi, pas de valeur inventée"
    );
    assert_eq!(rows[1].0, "Casier");
    assert_eq!(rows[1].1, 24);
    assert_eq!(rows[1].3.as_deref(), Some("15000"));
    assert_eq!(rows[1].4, None);
    Ok(())
}
