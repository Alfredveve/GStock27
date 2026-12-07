//! Tests sur base réelle : `#[sqlx::test]` crée une base jetable par test (DATABASE_URL depuis .env)
//! et applique `migrations/`.
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use gstock27_backend::{
    models::user::Role,
    repositories::user_repo,
    routes,
    services::{jwt::JwtKeys, password},
    state::AppState,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Ctx {
    app: Router,
    jwt: Arc<JwtKeys>,
    db: PgPool,
}

impl Ctx {
    fn new(db: PgPool) -> R<Self> {
        let jwt = Arc::new(JwtKeys::new("0123456789abcdef0123456789abcdef", 5)?);
        let app = routes::router(AppState {
            db: db.clone(),
            jwt: jwt.clone(),
        });
        Ok(Self { app, jwt, db })
    }

    /// Crée un utilisateur en base et renvoie (id, jeton).
    async fn user(&self, username: &str, role: Role) -> R<(Uuid, String)> {
        let hash = password::hash("motdepasse1".into()).await?;
        let mut conn = self.db.acquire().await?;
        let id = user_repo::insert(&mut conn, username, username, &hash, role).await?;
        Ok((id, self.jwt.issue(id)?))
    }

    async fn call(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> R<(StatusCode, Value)> {
        let mut req = Request::builder()
            .method(method)
            .uri(format!("/api/v1{uri}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        let body = match body {
            Some(b) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(serde_json::to_vec(&b)?)
            }
            None => Body::empty(),
        };
        let res = self.app.clone().oneshot(req.body(body)?).await?;
        let status = res.status();
        let bytes = res.into_body().collect().await?.to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)?
        };
        Ok((status, json))
    }

    async fn audit_actions(&self) -> R<Vec<String>> {
        Ok(
            sqlx::query_scalar("SELECT action FROM audit_logs ORDER BY id")
                .fetch_all(&self.db)
                .await?,
        )
    }
}

fn id_of(v: &Value) -> R<Uuid> {
    Ok(v["id"].as_str().ok_or("id manquant")?.parse()?)
}

#[sqlx::test]
async fn depot_crud_as_admin(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;

    let (s, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": " D01 ", "name": "Central", "kind": "magasin"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(d["code"], "D01");
    assert_eq!(d["kind"], "magasin");
    let id = id_of(&d)?;

    let (s, e) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "d01", "name": "Doublon"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CONFLICT, "{e}");

    let (s, d) = c
        .call(
            Method::PATCH,
            &format!("/depots/{id}"),
            &admin,
            Some(json!({"name": "Central 2", "phone": "0102"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["name"], "Central 2");
    assert_eq!(d["phone"], "0102");

    let (s, d) = c
        .call(
            Method::PATCH,
            &format!("/depots/{id}"),
            &admin,
            Some(json!({"phone": "", "is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["phone"], Value::Null);
    assert_eq!(d["is_active"], false);

    let (s, p) = c
        .call(Method::GET, "/depots?limit=10", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(p["items"].as_array().map(Vec::len), Some(1));

    let (s, _) = c
        .call(
            Method::GET,
            &format!("/depots/{}", Uuid::new_v4()),
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::NOT_FOUND);

    assert_eq!(
        c.audit_actions().await?,
        ["depot.create", "depot.update", "depot.deactivate"]
    );
    Ok(())
}

#[sqlx::test]
async fn depot_validation_errors(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    for body in [
        json!({"code": "  ", "name": "X"}),
        json!({"code": "X", "name": "X", "kind": "entrepot"}),
        json!({"code": "X", "name": "X", "inconnu": 1}),
    ] {
        let (s, _) = c
            .call(Method::POST, "/depots", &admin, Some(body.clone()))
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{body}");
    }
    Ok(())
}

#[sqlx::test]
async fn staff_is_scoped_to_its_depots(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d1) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Un"})),
        )
        .await?;
    let (_, d2) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D2", "name": "Deux"})),
        )
        .await?;
    let (d1, d2) = (id_of(&d1)?, id_of(&d2)?);

    let (s, u) = c
        .call(
            Method::POST,
            "/users",
            &admin,
            Some(
                json!({"username": "vendeur1", "full_name": "Vendeur", "password": "motdepasse1",
                        "role": "staff", "depot_ids": [d1]}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{u}");
    let staff = c.jwt.issue(id_of(&u)?)?;

    let (_, p) = c.call(Method::GET, "/depots", &staff, None).await?;
    let ids: Vec<&str> = p["items"]
        .as_array()
        .ok_or("items")?
        .iter()
        .filter_map(|d| d["id"].as_str())
        .collect();
    assert_eq!(ids, [d1.to_string()]);

    let (s, _) = c
        .call(Method::GET, &format!("/depots/{d1}"), &staff, None)
        .await?;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = c
        .call(Method::GET, &format!("/depots/{d2}"), &staff, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // Écritures et gestion des utilisateurs : Admin uniquement.
    let (s, _) = c
        .call(
            Method::POST,
            "/depots",
            &staff,
            Some(json!({"code": "D3", "name": "X"})),
        )
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = c.call(Method::GET, "/users", &staff, None).await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test]
async fn user_crud_and_login(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;

    let (s, u) = c
        .call(
            Method::POST,
            "/users",
            &admin,
            Some(json!({"username": "caissier", "full_name": "Caissier", "password": "motdepasse1", "role": "staff"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED);
    assert!(
        u.get("password_hash").is_none(),
        "le hash ne doit jamais sortir"
    );
    let id = id_of(&u)?;

    let (s, _) = c
        .call(Method::POST, "/users", &admin,
              Some(json!({"username": "CAISSIER", "full_name": "X", "password": "motdepasse1", "role": "staff"})))
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, _) = c
        .call(Method::POST, "/users", &admin,
              Some(json!({"username": "a b", "full_name": "X", "password": "motdepasse1", "role": "staff"})))
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, _) = c
        .call(Method::POST, "/users", &admin,
              Some(json!({"username": "court", "full_name": "X", "password": "court", "role": "staff"})))
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, u) = c
        .call(
            Method::PATCH,
            &format!("/users/{id}"),
            &admin,
            Some(json!({"role": "superuser"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(u["role"], "superuser");

    let (s, _) = c
        .call(
            Method::PUT,
            &format!("/users/{id}/password"),
            &admin,
            Some(json!({"new_password": "nouveaumdp1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);

    let (s, _) = c
        .call(
            Method::POST,
            "/auth/login",
            "",
            Some(json!({"username": "caissier", "password": "nouveaumdp1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);

    // Désactivation : le jeton existant devient immédiatement inutilisable.
    let token = c.jwt.issue(id)?;
    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{id}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = c.call(Method::GET, "/auth/me", &token, None).await?;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    assert_eq!(
        c.audit_actions().await?,
        [
            "user.create",
            "user.role_change",
            "user.password_reset",
            "user.deactivate"
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn admin_lockout_guards(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;

    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{admin_id}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "auto-désactivation interdite");

    // Avec deux Admins, l'un peut rétrograder l'autre. Le garde « dernier Admin actif »
    // (verrou consultatif) couvre les rétrogradations croisées concurrentes, non reproductibles ici.
    let (other_id, other) = c.user("admin2", Role::Admin).await?;
    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{admin_id}"),
            &other,
            Some(json!({"role": "staff"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "deux Admins : rétrogradation possible");

    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{other_id}"),
            &other,
            Some(json!({"role": "staff"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "auto-rétrogradation interdite");
    Ok(())
}

#[sqlx::test]
async fn change_own_password(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, token) = c.user("vendeur", Role::Staff).await?;

    let (s, _) = c
        .call(
            Method::POST,
            "/auth/password",
            &token,
            Some(json!({"current_password": "faux-mdp", "new_password": "nouveaumdp1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, _) = c
        .call(
            Method::POST,
            "/auth/password",
            &token,
            Some(json!({"current_password": "motdepasse1", "new_password": "nouveaumdp1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);

    let (s, _) = c
        .call(
            Method::POST,
            "/auth/login",
            "",
            Some(json!({"username": "vendeur", "password": "nouveaumdp1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(c.audit_actions().await?, ["user.password_change"]);
    Ok(())
}
