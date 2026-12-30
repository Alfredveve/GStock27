//! Reprise des données : emballages (vides au dépôt, détenus par les clients, dus aux
//! fournisseurs), mouvements `opening`.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const CSV: &str = "text/csv";

struct Fx {
    admin: String,
    depot: Uuid,
    customer: Uuid,
    supplier: Uuid,
    crate_id: Uuid,
    bottle_id: Uuid,
}

async fn setup(c: &Ctx) -> R<Fx> {
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let mut ids = Vec::new();
    for (uri, body) in [
        ("/depots", json!({"code": "D1", "name": "Central"})),
        (
            "/customers",
            json!({"phone": "0600000000", "code": "C001", "name": "Maquis"}),
        ),
        ("/suppliers", json!({"code": "F001", "name": "Brasserie"})),
        (
            "/containers",
            json!({"code": "CAS", "name": "Casier 24", "deposit_price": "1500"}),
        ),
        (
            "/containers",
            json!({"code": "BTL", "name": "Bouteille 65 cl", "deposit_price": "100"}),
        ),
    ] {
        let (st, v) = c.call(Method::POST, uri, &admin, Some(body)).await?;
        assert_eq!(st, StatusCode::CREATED, "{uri}: {v}");
        ids.push(id_of(&v)?);
    }
    Ok(Fx {
        admin,
        depot: ids[0],
        customer: ids[1],
        supplier: ids[2],
        crate_id: ids[3],
        bottle_id: ids[4],
    })
}

fn file(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("Détenteur;Code du tiers;Emballage;Quantité\n");
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.into_bytes()
}

async fn apply(c: &Ctx, f: &Fx, key: &str, body: Vec<u8>) -> R<(StatusCode, Value)> {
    c.upload(
        &format!(
            "/imports/containers?mode=apply&depot_id={}&idempotency_key={key}",
            f.depot
        ),
        &f.admin,
        CSV,
        body,
    )
    .await
}

async fn qty(c: &Ctx, sql: &'static str, a: Uuid, b: Uuid) -> R<i64> {
    Ok(sqlx::query_scalar(sql)
        .bind(a)
        .bind(b)
        .fetch_optional(&c.db)
        .await?
        .unwrap_or(0))
}

#[sqlx::test]
async fn opening_containers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let body = file(&[
        "dépôt;;CAS;50",
        "client;c001;Casier 24;12",
        "fournisseur;F001;btl;30",
    ]);
    let (st, v) = apply(&c, &f, "import-ct1", body).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["summary"]["container_quantity"], 92);
    assert_eq!(
        qty(
            &c,
            "SELECT quantity FROM container_stock WHERE depot_id = $1 AND container_id = $2",
            f.depot,
            f.crate_id
        )
        .await?,
        50
    );
    assert_eq!(
        qty(
            &c,
            "SELECT quantity FROM customer_containers WHERE customer_id = $1 AND container_id = $2",
            f.customer,
            f.crate_id
        )
        .await?,
        12
    );
    assert_eq!(
        qty(
            &c,
            "SELECT quantity FROM supplier_containers WHERE supplier_id = $1 AND container_id = $2",
            f.supplier,
            f.bottle_id
        )
        .await?,
        30
    );
    let (st, m) = c
        .call(
            Method::GET,
            &format!("/depots/{}/containers/movements", f.depot),
            &f.admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{m}");
    let items = m["items"]
        .as_array()
        .or(m.as_array())
        .cloned()
        .unwrap_or_default();
    assert_eq!(items.len(), 3, "{m}");
    assert!(items.iter().all(|i| i["movement_type"] == "opening"));
    assert!(
        c.audit_actions()
            .await?
            .contains(&"import.containers".to_string())
    );
    Ok(())
}

#[sqlx::test]
async fn apply_twice_rejected(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let (st, _) = apply(&c, &f, "import-ct1", file(&["client;C001;CAS;12"])).await?;
    assert_eq!(st, StatusCode::OK);
    let (st, v) = apply(
        &c,
        &f,
        "import-ct2",
        file(&["depot;;CAS;5", "client;C001;CAS;12"]),
    )
    .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["errors"].as_array().map(Vec::len), Some(1), "{v}");
    assert_eq!(v["errors"][0]["code"], "OPENING_ALREADY_SET");
    assert_eq!(v["errors"][0]["line"], 3);
    Ok(())
}

#[sqlx::test]
async fn unknown_party_and_container(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let (st, v) = apply(
        &c,
        &f,
        "import-ct1",
        file(&[
            "client;C999;CAS;1",
            "fournisseur;F001;XXX;1",
            "client;;CAS;1",
            "voisin;C001;CAS;1",
            "depot;;CAS;1",
            "dépôt;;cas;2",
        ]),
    )
    .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let codes: Vec<(u64, &str)> = v["errors"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| {
                    (
                        e["line"].as_u64().unwrap_or(0),
                        e["code"].as_str().unwrap_or(""),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        codes,
        vec![
            (2, "UNKNOWN_PARTY"),
            (3, "UNKNOWN_CONTAINER"),
            (4, "REQUIRED"),
            (5, "INVALID_VALUE"),
            (7, "DUPLICATE_LINE"),
        ]
    );
    Ok(())
}
