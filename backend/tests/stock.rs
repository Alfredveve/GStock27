//! Stock : entrées/sorties, déconditionnement automatique, CUMP, idempotence, concurrence.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + bière (bouteille 1, pack 6, casier 24). Renvoie (depot, product, [bouteille, pack, casier]).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, Uuid, [String; 3])> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let (s, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille"},
                "packagings": [
                    {"name": "pack", "units_per_package": 6},
                    {"name": "casier", "units_per_package": 24}
                ]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let pk = |i: usize| {
        p["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    Ok((id_of(&d)?, id_of(&p)?, [pk(0), pk(1), pk(2)]))
}

fn adj(key: &str, lines: Value) -> Value {
    json!({"idempotency_key": key, "reason": "test", "lines": lines})
}

/// Quantités physiques par nom de conditionnement + total + valeur + CUMP.
fn summary(stock: &Value) -> (Vec<(String, i64)>, i64, String, Value) {
    let balances = stock["balances"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|b| {
                    (
                        b["name"].as_str().unwrap_or_default().to_string(),
                        b["quantity"].as_i64().unwrap_or(-1),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    (
        balances,
        stock["quantity_base"].as_i64().unwrap_or(-1),
        stock["stock_value"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        stock["avg_cost"].clone(),
    )
}

fn b(name: &str, q: i64) -> (String, i64) {
    (name.to_string(), q)
}

/// Invariant : quantity_base = Σ quantity × facteur, pour tout (dépôt, produit).
async fn assert_invariant(c: &Ctx) -> R {
    let broken: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM stock_items si WHERE si.quantity_base <> COALESCE(( \
            SELECT sum(sb.quantity * pk.units_per_package) FROM stock_balances sb \
            JOIN product_packagings pk ON pk.id = sb.packaging_id \
            WHERE sb.depot_id = si.depot_id AND sb.product_id = si.product_id), 0)",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(broken, 0, "invariant quantity_base rompu");
    Ok(())
}

#[sqlx::test]
async fn entry_unpack_and_cump(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, _, [bt, _pack, casier]) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");

    // Entrée : 10 casiers à 14 400 → 240 bouteilles, valeur 144 000, CUMP 600.
    let (s, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "entree-0001",
                json!([{"packaging_id": casier, "quantity": 10, "unit_cost": "14400"}]),
            )),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        summary(&r["stock"][0]),
        (vec![b("casier", 10)], 240, "144000".into(), json!("600"))
    );

    // Sortie de 7 bouteilles sans bouteille libre → ouverture d'1 casier dans la même transaction.
    let (s, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "sortie-0001",
                json!([{"packaging_id": bt, "quantity": -7}]),
            )),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        summary(&r["stock"][0]),
        (
            vec![b("casier", 9), b("bouteille", 17)],
            233,
            "139800".into(),
            json!("600")
        )
    );
    let kinds: Vec<(&str, i64)> = r["movements"]
        .as_array()
        .ok_or("movements")?
        .iter()
        .map(|m| {
            (
                m["movement_type"].as_str().unwrap_or_default(),
                m["quantity_base"].as_i64().unwrap_or(0),
            )
        })
        .collect();
    assert_eq!(kinds, [("unpack", -24), ("unpack", 24), ("adjustment", -7)]);

    // Seconde entrée à un autre coût : CUMP pondéré exact.
    let (_, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "entree-0002",
                json!([{"packaging_id": casier, "quantity": 1, "unit_cost": "12000"}]),
            )),
        )
        .await?;
    // (139 800 + 12 000) / (233 + 24) = 151 800 / 257
    assert_eq!(summary(&r["stock"][0]).2, "151800");

    // Tout sortir : la valeur retombe exactement à 0 (pas de résidu d'arrondi).
    let (s, r) = c
        .call(Method::POST, &url, &admin, Some(adj("sortie-0002", json!([{"packaging_id": casier, "quantity": -10}, {"packaging_id": bt, "quantity": -17}]))))
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        summary(&r["stock"][0]),
        (vec![], 0, "0".into(), Value::Null)
    );
    assert_invariant(&c).await
}

#[sqlx::test]
async fn insufficient_stock_rolls_back(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, _, [bt, pack, casier]) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");
    c.call(
        Method::POST,
        &url,
        &admin,
        Some(adj(
            "entree-0001",
            json!([{"packaging_id": casier, "quantity": 1}, {"packaging_id": bt, "quantity": 5}]),
        )),
    )
    .await?;

    // Vendre 1 pack : ouvre le casier → 4 packs, reste 3.
    let (s, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "pack-00001",
                json!([{"packaging_id": pack, "quantity": -1}]),
            )),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(
        summary(&r["stock"][0]).0,
        vec![b("pack", 3), b("bouteille", 5)]
    );

    // Aucun casier fermé : les petites unités ne sont jamais reconditionnées.
    let (s, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "casier-001",
                json!([{"packaging_id": casier, "quantity": -1}]),
            )),
        )
        .await?;
    assert_eq!(
        (s, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("INSUFFICIENT_STOCK"))
    );

    // Opération multi-lignes dont la 2e échoue : rien n'est appliqué (même la 1re).
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM stock_movements")
        .fetch_one(&c.db)
        .await?;
    let (s, _) = c
        .call(Method::POST, &url, &admin, Some(adj("multi-0001", json!([{"packaging_id": bt, "quantity": -2}, {"packaging_id": bt, "quantity": -100}]))))
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM stock_movements")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(before, after);
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{d}/stock"), &admin, None)
        .await?;
    assert_eq!(l["items"][0]["quantity_base"], 23);
    assert_invariant(&c).await
}

#[sqlx::test]
async fn idempotent_replay(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, _, [bt, ..]) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");
    let body = adj(
        "offline-key-42",
        json!([{"packaging_id": bt, "quantity": 12, "unit_cost": "500"}]),
    );

    let (s1, r1) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    let (s2, r2) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!((s1, s2), (StatusCode::OK, StatusCode::OK));
    assert_eq!(r1, r2, "le rejeu renvoie la réponse d'origine");
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{d}/stock"), &admin, None)
        .await?;
    assert_eq!(
        l["items"][0]["quantity_base"], 12,
        "pas de double application"
    );

    let other = adj(
        "offline-key-42",
        json!([{"packaging_id": bt, "quantity": 99}]),
    );
    let (s, _) = c.call(Method::POST, &url, &admin, Some(other)).await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let audits: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE action = 'stock.adjust'")
            .fetch_one(&c.db)
            .await?;
    assert_eq!(audits, 1);
    Ok(())
}

#[sqlx::test]
async fn concurrent_removals_never_oversell(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, _, [bt, ..]) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");
    c.call(
        Method::POST,
        &url,
        &admin,
        Some(adj(
            "entree-0001",
            json!([{"packaging_id": bt, "quantity": 10}]),
        )),
    )
    .await?;

    // Deux POS retirent 6 bouteilles en même temps sur un stock de 10.
    let (a, b2) = tokio::join!(
        c.call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "pos-a-0001",
                json!([{"packaging_id": bt, "quantity": -6}])
            ))
        ),
        c.call(
            Method::POST,
            &url,
            &admin,
            Some(adj(
                "pos-b-0001",
                json!([{"packaging_id": bt, "quantity": -6}])
            ))
        ),
    );
    let mut statuses = [a?.0, b2?.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::BAD_REQUEST]);
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{d}/stock"), &admin, None)
        .await?;
    assert_eq!(l["items"][0]["quantity_base"], 4);
    assert_invariant(&c).await
}

#[sqlx::test]
async fn thresholds_permissions_and_validation(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, p, [bt, ..]) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");
    c.call(
        Method::POST,
        &url,
        &admin,
        Some(adj(
            "entree-0001",
            json!([{"packaging_id": bt, "quantity": 10}]),
        )),
    )
    .await?;

    let (s, v) = c
        .call(
            Method::PUT,
            &format!("/depots/{d}/stock/{p}/threshold"),
            &admin,
            Some(json!({"min_quantity_base": 12})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["is_low"], true);
    let (_, l) = c
        .call(
            Method::GET,
            &format!("/depots/{d}/stock?low_only=true"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(1));

    // Validation des lignes.
    for (label, lines) in [
        (
            "quantité nulle",
            json!([{"packaging_id": bt, "quantity": 0}]),
        ),
        (
            "coût sur une sortie",
            json!([{"packaging_id": bt, "quantity": -1, "unit_cost": "5"}]),
        ),
        (
            "coût en nombre JSON",
            json!([{"packaging_id": bt, "quantity": 1, "unit_cost": 5.5}]),
        ),
        (
            "conditionnement inconnu",
            json!([{"packaging_id": Uuid::new_v4(), "quantity": 1}]),
        ),
        ("aucune ligne", json!([])),
    ] {
        let (s, e) = c
            .call(
                Method::POST,
                &url,
                &admin,
                Some(adj(&format!("bad-{label}"), lines)),
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{label}: {e}");
    }
    let (s, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(adj("court", json!([{"packaging_id": bt, "quantity": 1}]))),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "clé trop courte");

    // Staff sans accès au dépôt : 403 en lecture ; avec accès : lecture oui, ajustement non.
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    let (s, _) = c
        .call(Method::GET, &format!("/depots/{d}/stock"), &staff, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [d]})),
    )
    .await?;
    let (s, mv) = c
        .call(
            Method::GET,
            &format!("/depots/{d}/stock/movements"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    // Noms joints pour l'affichage.
    let first = &mv["items"][0];
    assert!(first["product_name"].is_string() && first["packaging_name"].is_string());
    assert_eq!(first["user_name"], "admin");
    // Recherche nom/SKU (contient, casse ignorée ; jokers échappés).
    let count = |v: &Value| v["items"].as_array().map(Vec::len);
    let (_, found) = c
        .call(
            Method::GET,
            &format!(
                "/depots/{d}/stock?search={}",
                first["product_name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .replace(' ', "%20")
            ),
            &staff,
            None,
        )
        .await?;
    assert_eq!(count(&found), Some(1));
    let (_, none) = c
        .call(
            Method::GET,
            &format!("/depots/{d}/stock?search=%25%25"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(count(&none), Some(0));
    let (s, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(adj(
                "staff-0001",
                json!([{"packaging_id": bt, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Mouvements append-only.
    let r = sqlx::query("UPDATE stock_movements SET quantity = 1")
        .execute(&c.db)
        .await;
    assert!(r.is_err());
    Ok(())
}

/// Activité multi-dépôts : Admin voit tous les dépôts actifs, Staff seulement les siens.
#[sqlx::test]
async fn activity_across_depots(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d1, _, pk) = setup(&c, &admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D2", "name": "Annexe"})),
        )
        .await?;
    let d2 = id_of(&d)?;
    for (depot, key) in [(d1, "activity-1"), (d2, "activity-2")] {
        let (st, r) = c
            .call(
                Method::POST,
                &format!("/depots/{depot}/stock/adjustments"),
                &admin,
                Some(adj(
                    key,
                    json!([{"packaging_id": pk[0], "quantity": 3, "unit_cost": "100"}]),
                )),
            )
            .await?;
        assert_eq!(st, StatusCode::OK, "{r}");
    }

    let (st, all) = c.call(Method::GET, "/stock/activity", &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{all}");
    let codes: Vec<&str> = all["items"]
        .as_array()
        .map(|a| a.iter().filter_map(|m| m["depot_code"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(codes, ["D2", "D1"], "plus récent d'abord : {all}");
    assert_eq!(all["items"][0]["depot_name"], "Annexe");
    assert_eq!(all["items"][0]["movement_type"], "adjustment");
    assert_eq!(all["items"][0]["product_name"], "Bière");

    let (seller, staff) = c.user("vendeur", Role::Staff).await?;
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{seller}"),
            &admin,
            Some(json!({"depot_ids": [d1]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, own) = c.call(Method::GET, "/stock/activity", &staff, None).await?;
    assert_eq!(st, StatusCode::OK, "{own}");
    let codes: Vec<&str> = own["items"]
        .as_array()
        .map(|a| a.iter().filter_map(|m| m["depot_code"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(codes, ["D1"], "dépôt non autorisé masqué : {own}");

    let (st, lim) = c
        .call(Method::GET, "/stock/activity?limit=1", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(lim["items"].as_array().map(Vec::len), Some(1));
    let (st, _) = c
        .call(Method::GET, "/stock/activity?depot_id=x", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "paramètre inconnu refusé");
    let (st, _) = c.call(Method::GET, "/stock/activity", "", None).await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    Ok(())
}
