//! Lecture du journal d'audit : droits (Admin / Superuser par dépôt / Staff), filtres, noms joints.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn actions(v: &Value) -> Vec<String> {
    v["items"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x["action"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

#[sqlx::test]
async fn audit_log_rights_and_filters(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (sup_id, sup) = c.user("chef", Role::Superuser).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let mut depots = Vec::new();
    for code in ["D1", "D2"] {
        let (st, d) = c
            .call(
                Method::POST,
                "/depots",
                &admin,
                Some(json!({"code": code, "name": code})),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{d}");
        depots.push(id_of(&d)?);
    }
    let (d1, d2) = (depots[0], depots[1]);
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{sup_id}"),
            &admin,
            Some(json!({"depot_ids": [d1]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    // Admin : tout, plus récent d'abord, noms joints.
    let (st, all) = c.call(Method::GET, "/audit-logs", &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{all}");
    let acts = actions(&all);
    assert_eq!(
        acts.first().map(String::as_str),
        Some("user.update"),
        "{acts:?}"
    );
    assert!(acts.iter().filter(|a| *a == "depot.create").count() == 2);
    let dc = all["items"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["action"] == "depot.create"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(dc["user_name"], "admin");
    assert!(dc["depot_code"].is_string(), "{dc}");

    // Filtres : catégorie (préfixe) et dépôt.
    let (_, cat) = c
        .call(Method::GET, "/audit-logs?category=depot", &admin, None)
        .await?;
    assert!(actions(&cat).iter().all(|a| a.starts_with("depot.")));
    let (_, one) = c
        .call(
            Method::GET,
            &format!("/audit-logs?depot_id={d1}"),
            &admin,
            None,
        )
        .await?;
    assert!(
        one["items"]
            .as_array()
            .is_some_and(|a| !a.is_empty() && a.iter().all(|x| x["depot_id"] == d1.to_string()))
    );

    // Superuser : dépôt obligatoire et autorisé ; jamais les entrées globales.
    let (st, _) = c.call(Method::GET, "/audit-logs", &sup, None).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/audit-logs?depot_id={d2}"),
            &sup,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, mine) = c
        .call(
            Method::GET,
            &format!("/audit-logs?depot_id={d1}"),
            &sup,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(!actions(&mine).iter().any(|a| a.starts_with("user.")));

    // Staff refusé ; paramètres invalides rejetés.
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/audit-logs?depot_id={d1}"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    for q in [
        "category=sale.cancel",
        "action=x%27--",
        "from=2026-02-01T00:00:00Z&to=2026-01-01T00:00:00Z",
        "inconnu=1",
    ] {
        let (st, _) = c
            .call(Method::GET, &format!("/audit-logs?{q}"), &admin, None)
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{q}");
    }
    Ok(())
}
