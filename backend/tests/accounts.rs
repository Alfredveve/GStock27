//! Inscription en libre-service, activation, refus et demandes de réinitialisation.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn login(c: &Ctx, username: &str, password: &str) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        "/auth/login",
        "",
        Some(json!({"username": username, "password": password})),
    )
    .await
}

async fn register(c: &Ctx, username: &str) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        "/auth/register",
        "",
        Some(json!({"username": username, "full_name": "Nouvelle Recrue", "password": "motdepasse1"})),
    )
    .await
}

async fn find_user(c: &Ctx, admin: &str, username: &str) -> R<Value> {
    let (s, page) = c.call(Method::GET, "/users", admin, None).await?;
    assert_eq!(s, StatusCode::OK);
    let users = page["items"].as_array().ok_or("items")?;
    Ok(users
        .iter()
        .find(|u| u["username"] == username)
        .ok_or("utilisateur absent")?
        .clone())
}

#[sqlx::test]
async fn registration_pending_then_approved(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, depot) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Un"})),
        )
        .await?;
    let depot = id_of(&depot)?;

    let (s, r) = register(&c, "recrue").await?;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(r["pending_approval"], true);
    assert_eq!(register(&c, "RECRUE").await?.0, StatusCode::CONFLICT);
    let (s, _) = c
        .call(
            Method::POST,
            "/auth/register",
            "",
            Some(json!({"username": "x", "full_name": "X", "password": "motdepasse1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "identifiant trop court");
    let (s, _) = c
        .call(
            Method::POST,
            "/auth/register",
            "",
            Some(json!({"username": "pirate", "full_name": "X", "password": "motdepasse1", "role": "admin"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "le rôle ne se choisit pas");

    // En attente : message explicite avec le bon mot de passe, générique sinon.
    let (s, e) = login(&c, "recrue", "motdepasse1").await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(e["error"]["code"], "ACCOUNT_PENDING");
    let (s, e) = login(&c, "recrue", "mauvais-mdp").await?;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(e["error"]["code"], "INVALID_CREDENTIALS");

    let u = find_user(&c, &admin, "recrue").await?;
    assert_eq!(u["pending_approval"], true);
    assert_eq!(u["is_active"], false);
    assert_eq!(u["role"], "staff");
    let id = id_of(&u)?;

    // Activation : au moins un dépôt pour un non-Admin.
    let (s, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{id}"),
            &admin,
            Some(json!({"is_active": true})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, u) = c
        .call(
            Method::PATCH,
            &format!("/users/{id}"),
            &admin,
            Some(json!({"is_active": true, "depot_ids": [depot]})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(u["pending_approval"], false);
    assert_eq!(u["is_active"], true);

    let (s, me) = login(&c, "recrue", "motdepasse1").await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["user"]["must_change_password"], false);

    // Un compte activé ne se « refuse » plus : il se désactive.
    let (s, _) = c
        .call(Method::DELETE, &format!("/users/{id}"), &admin, None)
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let actions = c.audit_actions().await?;
    assert_eq!(actions[1..], ["user.register", "user.approve"]);
    Ok(())
}

#[sqlx::test]
async fn registration_rejected_deletes_account(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    register(&c, "intrus").await?;
    let id = id_of(&find_user(&c, &admin, "intrus").await?)?;

    let (s, _) = c
        .call(Method::DELETE, &format!("/users/{id}"), &staff, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = c
        .call(Method::DELETE, &format!("/users/{id}"), &admin, None)
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = c
        .call(Method::GET, &format!("/users/{id}"), &admin, None)
        .await?;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // L'identifiant redevient disponible.
    assert_eq!(register(&c, "intrus").await?.0, StatusCode::CREATED);
    assert_eq!(
        c.audit_actions().await?,
        ["user.register", "user.reject", "user.register"]
    );
    Ok(())
}

#[sqlx::test]
async fn password_reset_request_flow(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (vendeur_id, _) = c.user("vendeur", Role::Staff).await?;
    let ask = |username: &'static str| {
        c.call(
            Method::POST,
            "/auth/password-reset-requests",
            "",
            Some(json!({"username": username, "message": "oublié depuis les congés"})),
        )
    };

    // Même réponse, compte connu ou non ; un doublon ne crée pas de seconde demande.
    assert_eq!(ask("vendeur").await?.0, StatusCode::ACCEPTED);
    assert_eq!(ask("vendeur").await?.0, StatusCode::ACCEPTED);
    assert_eq!(ask("inconnu").await?.0, StatusCode::ACCEPTED);

    let (s, _) = c
        .call(
            Method::GET,
            "/password-reset-requests",
            &c.jwt.issue(vendeur_id)?,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, list) = c
        .call(Method::GET, "/password-reset-requests", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK);
    let list = list.as_array().ok_or("liste")?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["username"], "vendeur");
    assert_eq!(list[0]["message"], "oublié depuis les congés");

    // Réinitialisation par l'Admin : mot de passe temporaire, demande résolue.
    let (s, _) = c
        .call(
            Method::PUT,
            &format!("/users/{vendeur_id}/password"),
            &admin,
            Some(json!({"new_password": "temporaire1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, list) = c
        .call(Method::GET, "/password-reset-requests", &admin, None)
        .await?;
    assert_eq!(list.as_array().map(Vec::len), Some(0));

    let (s, r) = login(&c, "vendeur", "temporaire1").await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(r["user"]["must_change_password"], true);
    let token = r["access_token"].as_str().ok_or("jeton")?.to_string();

    // Seuls /auth/me et /auth/password sont permis avec un mot de passe temporaire.
    let (s, e) = c.call(Method::GET, "/depots", &token, None).await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(e["error"]["code"], "PASSWORD_CHANGE_REQUIRED");
    assert_eq!(
        c.call(Method::GET, "/auth/me", &token, None).await?.0,
        StatusCode::OK
    );
    let (s, _) = c
        .call(
            Method::POST,
            "/auth/password",
            &token,
            Some(json!({"current_password": "temporaire1", "new_password": "temporaire1"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "le nouveau doit différer");
    let (s, _) = c
        .call(
            Method::POST,
            "/auth/password",
            &token,
            Some(json!({"current_password": "temporaire1", "new_password": "personnel99"})),
        )
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, me) = c.call(Method::GET, "/auth/me", &token, None).await?;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["must_change_password"], false);
    assert_eq!(
        c.call(Method::GET, "/depots", &token, None).await?.0,
        StatusCode::OK
    );

    assert_eq!(
        c.audit_actions().await?,
        [
            "user.password_reset_request",
            "user.password_reset",
            "user.password_change"
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn password_reset_request_dismissed(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    c.user("vendeur", Role::Staff).await?;
    c.call(
        Method::POST,
        "/auth/password-reset-requests",
        "",
        Some(json!({"username": "VENDEUR"})),
    )
    .await?;
    let (_, list) = c
        .call(Method::GET, "/password-reset-requests", &admin, None)
        .await?;
    let id: Uuid = list[0]["id"].as_str().ok_or("id")?.parse()?;
    assert!(list[0]["message"].is_null());

    let uri = format!("/password-reset-requests/{id}/dismiss");
    assert_eq!(
        c.call(Method::POST, &uri, &admin, None).await?.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        c.call(Method::POST, &uri, &admin, None).await?.0,
        StatusCode::NOT_FOUND,
        "déjà traitée"
    );
    // Le mot de passe n'a pas changé ; une nouvelle demande peut être ouverte.
    assert_eq!(login(&c, "vendeur", "motdepasse1").await?.0, StatusCode::OK);
    c.call(
        Method::POST,
        "/auth/password-reset-requests",
        "",
        Some(json!({"username": "vendeur"})),
    )
    .await?;
    let (_, list) = c
        .call(Method::GET, "/password-reset-requests", &admin, None)
        .await?;
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    Ok(())
}
