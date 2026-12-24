//! Catalogue : catégories, produits, conditionnements, prix (base réelle via `#[sqlx::test]`).
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn biere() -> Value {
    json!({
        "sku": "BRA-65",
        "name": "Bière Brasserie 65cl",
        "is_alcoholic": true,
        "base_unit": {"name": "bouteille", "barcode": "6001", "price_retail": "650"},
        "packagings": [
            {"name": "casier", "units_per_package": 24, "barcode": "6024", "price_wholesale": "14000"},
            {"name": "pack", "units_per_package": 6, "price_wholesale": "3800"}
        ]
    })
}

#[sqlx::test]
async fn delete_category_only_when_unused(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, sup) = c.user("chef_cat", Role::Superuser).await?;
    let (_, vide) = c
        .call(
            Method::POST,
            "/categories",
            &sup,
            Some(json!({"name": "Vides"})),
        )
        .await?;
    let (_, used) = c
        .call(
            Method::POST,
            "/categories",
            &sup,
            Some(json!({"name": "Utilisée"})),
        )
        .await?;
    let mut body = biere();
    body["category_id"] = used["id"].clone();
    let (s, p) = c.call(Method::POST, "/products", &sup, Some(body)).await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");

    let used_uri = format!("/categories/{}", id_of(&used)?);
    let (s, _) = c.call(Method::DELETE, &used_uri, &sup, None).await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let vide_uri = format!("/categories/{}", id_of(&vide)?);
    let (s, _) = c.call(Method::DELETE, &vide_uri, &sup, None).await?;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = c.call(Method::DELETE, &vide_uri, &sup, None).await?;
    assert_eq!(s, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test]
async fn create_product_with_packagings(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;

    let (s, cat) = c
        .call(
            Method::POST,
            "/categories",
            &sup,
            Some(json!({"name": "Bières"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED);
    let mut body = biere();
    body["category_id"] = cat["id"].clone();

    let (s, p) = c.call(Method::POST, "/products", &sup, Some(body)).await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    assert_eq!(p["kind"], "product");
    assert_eq!(p["track_stock"], true);
    assert_eq!(p["category_id"], cat["id"]);

    // Triés par facteur : bouteille (1, base), pack (6), casier (24). Prix en chaînes exactes.
    let pk = p["packagings"].as_array().ok_or("packagings")?;
    let summary: Vec<(String, i64, bool)> = pk
        .iter()
        .map(|x| {
            (
                x["name"].as_str().unwrap_or_default().to_string(),
                x["units_per_package"].as_i64().unwrap_or_default(),
                x["is_base"].as_bool().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("bouteille".into(), 1, true),
            ("pack".into(), 6, false),
            ("casier".into(), 24, false)
        ]
    );
    // Règle de prix : détail sur l'unité, gros sur carton/casier/pack.
    assert_eq!(pk[0]["price_retail"], "650");
    assert_eq!(pk[0]["price_wholesale"], Value::Null);
    assert_eq!(pk[1]["price_wholesale"], "3800");
    assert_eq!(pk[1]["price_retail"], Value::Null);
    assert_eq!(pk[2]["price_wholesale"], "14000");
    assert_eq!(pk[2]["price_retail"], Value::Null);

    // Recherche : nom partiel, SKU, code-barres exact d'un conditionnement.
    for q in ["brasserie", "bra-6", "6024"] {
        let (s, l) = c
            .call(Method::GET, &format!("/products?search={q}"), &sup, None)
            .await?;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(l["items"].as_array().map(Vec::len), Some(1), "search={q}");
    }
    let (_, l) = c
        .call(Method::GET, "/products?search=%25", &sup, None)
        .await?;
    assert_eq!(
        l["items"].as_array().map(Vec::len),
        Some(0),
        "'%' doit être échappé"
    );

    assert_eq!(
        c.audit_actions().await?,
        ["category.create", "product.create"]
    );
    Ok(())
}

#[sqlx::test]
async fn price_validation_is_strict(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;

    let cases = [
        (
            "prix en nombre JSON (flottant)",
            json!({"name": "b", "price_retail": 650.5}),
        ),
        (
            "plus de 4 décimales",
            json!({"name": "b", "price_retail": "1.12345"}),
        ),
        ("prix négatif", json!({"name": "b", "price_retail": "-1"})),
        (
            "montant illisible",
            json!({"name": "b", "price_retail": "abc"}),
        ),
    ];
    for (label, base) in cases {
        let (s, e) = c
            .call(
                Method::POST,
                "/products",
                &admin,
                Some(json!({"sku": "X", "name": "X", "base_unit": base})),
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{label}: {e}");
    }

    // Zéros non significatifs acceptés et normalisés.
    let (s, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({"sku": "X", "name": "X", "base_unit": {"name": "b", "price_retail": "1.50000"}})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    assert_eq!(p["packagings"][0]["price_retail"], "1.5");
    Ok(())
}

#[sqlx::test]
async fn packaging_rules(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let pid = id_of(&p)?;
    let base_id = p["packagings"][0]["id"].as_str().ok_or("base")?.to_string();
    let casier_id = p["packagings"][2]["id"]
        .as_str()
        .ok_or("casier")?
        .to_string();

    // Facteur 1 réservé à l'unité de base ; nom et code-barres uniques.
    for body in [
        json!({"name": "unite", "units_per_package": 1}),
        json!({"name": "Casier", "units_per_package": 12}),
        json!({"name": "carton", "units_per_package": 12, "barcode": "6001"}),
    ] {
        let (s, _) = c
            .call(
                Method::POST,
                &format!("/products/{pid}/packagings"),
                &admin,
                Some(body.clone()),
            )
            .await?;
        assert!(
            s == StatusCode::BAD_REQUEST || s == StatusCode::CONFLICT,
            "{body} → {s}"
        );
    }
    // Un produit a au plus un conditionnement gros actif : le casier est déjà actif, le carton est refusé.
    let (s, cart) = c
        .call(
            Method::POST,
            &format!("/products/{pid}/packagings"),
            &admin,
            Some(json!({"name": "carton", "units_per_package": 12, "price_wholesale": "7500"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{cart}");

    // Changement de prix (audité comme tel), effacement d'un prix avec null.
    let (s, k) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{casier_id}"),
            &admin,
            Some(json!({"price_wholesale": "14500.25", "price_retail": null})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{k}");
    assert_eq!(k["price_wholesale"], "14500.25");

    // Facteur immuable ; unité de base non désactivable.
    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{casier_id}"),
            &admin,
            Some(json!({"units_per_package": 12})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{base_id}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    assert_eq!(
        c.audit_actions().await?,
        ["product.create", "packaging.price_change"]
    );
    Ok(())
}

#[sqlx::test]
async fn price_by_unit_rule(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;

    // Création : prix gros interdit sur l'unité, prix détail interdit sur un carton.
    let (s, e) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({"sku": "R1", "name": "R1", "base_unit": {"name": "b", "price_wholesale": "5"}})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{e}");
    let (s, e) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "R2", "name": "R2", "base_unit": {"name": "b", "price_retail": "5"},
                "packagings": [{"name": "carton", "units_per_package": 12, "price_retail": "60"}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{e}");

    // Modification : même règle sur PATCH.
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let pid = id_of(&p)?;
    let base_id = p["packagings"][0]["id"].as_str().ok_or("base")?.to_string();
    let casier_id = p["packagings"][2]["id"]
        .as_str()
        .ok_or("casier")?
        .to_string();
    let (s, e) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{base_id}"),
            &admin,
            Some(json!({"price_wholesale": "600"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{e}");
    let (s, e) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{casier_id}"),
            &admin,
            Some(json!({"price_retail": "100"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{e}");
    Ok(())
}

#[sqlx::test]
async fn services_and_permissions(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;

    let (s, p) = c
        .call(Method::POST, "/products", &admin,
              Some(json!({"sku": "LIV", "name": "Livraison", "kind": "service", "base_unit": {"name": "prestation", "price_retail": "1000"}})))
        .await?;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(p["track_stock"], false);
    let pid = id_of(&p)?;

    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}"),
            &admin,
            Some(json!({"track_stock": true})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "un service n'est pas stockable");

    // Staff : lecture du catalogue oui, écriture non.
    let (s, _) = c
        .call(Method::GET, &format!("/products/{pid}"), &staff, None)
        .await?;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = c
        .call(Method::POST, "/products", &staff, Some(biere()))
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = c
        .call(
            Method::POST,
            "/categories",
            &staff,
            Some(json!({"name": "X"})),
        )
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Synchro : modifier un conditionnement avance updated_at du produit.
    let before = p["updated_at"].as_str().ok_or("updated_at")?.to_string();
    let pk = p["packagings"][0]["id"].as_str().ok_or("pk")?.to_string();
    c.call(
        Method::PATCH,
        &format!("/products/{pid}/packagings/{pk}"),
        &admin,
        Some(json!({"price_retail": "1200"})),
    )
    .await?;
    let (_, l) = c
        .call(
            Method::GET,
            &format!("/products?updated_since={}", before.replace('+', "%2B")),
            &staff,
            None,
        )
        .await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(1));
    Ok(())
}
