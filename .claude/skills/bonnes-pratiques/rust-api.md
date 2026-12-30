# API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)

## Couches (sens unique)

`routes/` → `handlers/` → `services/` → `repositories/` → `models/` + `dto/`

| Couche | Fait | Ne fait jamais |
|---|---|---|
| `routes/mod.rs` | associe chemin et handler | logique ; `.route(` ailleurs |
| `handlers/` | extrait (`State`, `AuthUser`, `Path`, `AppJson`, `AppQuery`), appelle **un** service, choisit le code HTTP | SQL, règle métier, contrôle de rôle |
| `services/` | droits, validation, transaction, ordre des verrous, idempotence, audit | construire une réponse HTTP |
| `repositories/` | une requête SQL par fonction, prend `&mut PgConnection` | ouvrir une transaction, décider |
| `dto/` | formes d'entrée (`Deserialize`, `ToSchema`, `IntoParams`) | logique |
| `models/` | lignes lues (`FromRow`, `Serialize`) | logique |

## Handler

```rust
/// POST /api/v1/depots/{depot_id}/expenses — idempotente.
#[utoipa::path(
    post, path = "/depots/{depot_id}/expenses", tag = "expenses",
    params(("depot_id" = Uuid, Path)), request_body = CreateExpense,
    responses((status = 201, description = "Dépense enregistrée"),
              (status = 200, description = "Rejeu idempotent"),
              (status = 400, description = "Solde insuffisant ou saisie invalide"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateExpense>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (new, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok((if new { StatusCode::CREATED } else { StatusCode::OK }, Json(body)))
}
```

- Chemin relatif à `/api/v1`, paramètre de chemin nommé par ressource (`{depot_id}`, jamais `{id}`), même nom dans la route et `params(..)`.
- Route publique : `security(())`. Ajouter le handler dans `paths(...)` de `src/openapi.rs`.
- Paramètres de requête : struct `IntoParams` + `#[into_params(parameter_in = Query)]`.

## Service d'écriture : ordre fixe

Recopier `expense_service::create` :

1. **Droits** : `auth.require_role(MANAGERS)?` puis `auth.ensure_depot_access(state, depot_id).await?`. Le rôle est relu en base à chaque requête (le JWT ne porte que `sub`).
2. **Validation hors transaction** : `money::validate("amount", v)?` (≥ 0, 4 décimales max), `required_text(champ, &v, max)?`, `optional_text(..)`, clé d'idempotence 8–100 caractères. Erreur → `AppError::BadRequest("message en français")`.
3. **Transaction** : `let mut tx = state.db.begin().await?;`
4. **Lectures de contrôle** dans la transaction (`repo::find(&mut tx, id).await?.ok_or_else(..)?`).
5. **Idempotence** : `idempotency_repo::claim(&mut tx, auth.id(), key, "expense.create", &request)` → `New` continue, `Replay(Some(r))` renvoie `r` (200), `Replay(None)` → `Conflict`.
6. **Écritures métier** via les services dédiés, jamais en SQL direct sur ces tables : stock `stock_service::add_stock`/`remove_stock`, caisse `cash_service::*`, trésorerie `treasury_service::post`, tiers `customer_repo::post_entry`/`purchase_repo::post_entry`, emballages `container_service::apply_deltas`. Respecter l'ordre des verrous de `CLAUDE.md` (stock → tiers → emballages → caisse → trésorerie ; produits triés ; dépôts par id croissant).
7. **Numéro de document** : `sale_repo::next_number(&mut tx, depot_id, "expense", année)` puis `format!("{code}-DE{année}-{seq:06}")`.
8. **Audit** dans la même transaction : `audit_repo::insert(&mut tx, AuditEntry { action: "expense.create", .. })`.
9. `idempotency_repo::store_response(..)` puis `tx.commit().await?`.

## Repository

```rust
pub async fn category(conn: &mut PgConnection, id: Uuid) -> Result<Option<ExpenseCategory>, sqlx::Error> {
    sqlx::query_as::<_, ExpenseCategory>(
        "SELECT id, name, is_active, created_at, updated_at FROM expense_categories WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}
```

- SQL en littéral `&'static str`, toujours `.bind()` : jamais `format!` (injection, et refusé par sqlx 0.9).
- Verrou de ligne : `SELECT … FOR UPDATE` dans le repository, appelé depuis le service sous transaction.
- Liste : `limit`/`offset` + `Page<T>` (`dto::common::Page`), filtres facultatifs par `($2::uuid IS NULL OR col = $2)`.
- Noms joints (`user_name`, `product_name`…) directement dans la requête de lecture : le client n'a pas à refaire des appels.

## Montants et nombres

- `Decimal` partout, colonnes `NUMERIC` sans précision, aucun `f64`, aucun arrondi intermédiaire.
- En JSON, montants = **chaînes** : `#[serde(deserialize_with = "money::opt")]` / `money::patch` (PATCH : absent / `null` / valeur).
- Division seulement côté affichage ; le serveur renvoie les sommes.

Exports (Excel/PDF) : `Cell::Money(Decimal)` jusqu'au rendu ; `Table.currency = Some(libellé)` ajoute « (libellé) » à l'en-tête de chaque colonne contenant un `Cell::Money` (`export_service::column_header`) ; vérifier dans un test PDF (`common::pdf_text`) que l'en-tête est complet (pas de « ... ») et élargir la colonne sinon.

Lecture sur plusieurs dépôts : jamais de liste de dépôts fournie par le client ; filtrer en SQL sur les droits (`$2 OR depot_id IN (SELECT depot_id FROM user_depots WHERE user_id = $1)` avec `$2 = role == Admin`), dépôts inactifs exclus, limite bornée (`clamp`).

## Erreurs

- Code métier : `AppResult<T>` et `?`. Zéro `.unwrap()` / `.expect()` hors tests.
- Variante d'`AppError` dédiée quand le client doit réagir à un cas précis (`CashSessionRequired`, `SafeInsufficient`, `CreditLimitExceeded`…) : réponse `{ "error": { "code", "message" } }`.
- 400 saisie invalide · 403 droit · 404 absent ou hors dépôt · 409 conflit d'état (déjà annulé, clé réutilisée, période close).

## Migrations

- `backend/migrations/NNNN_description.sql`, numéro suivant ; ne jamais modifier une migration appliquée (checksum).
- Contraintes en base en plus du code : `CHECK (amount > 0)`, index unique partiel (un seul ouvert), triggers d'immuabilité pour les tables append-only.
- Fins de ligne LF.

## Tests d'intégration

```rust
#[sqlx::test]
async fn expenses_flow(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c.call(Method::POST, "/depots", &admin, Some(json!({"code": "D1", "name": "Central"}))).await?;
    let depot = id_of(&d)?;
    c.fund_safe(depot, "50000").await?;
    // … appel, puis assert_eq!(status, StatusCode::CREATED, "{body}");
}
```

- Un fichier `tests/<module>.rs` par module, base jetable par test.
- Couvrir : refus de rôle (Staff → 403), saisie invalide (400), rejeu idempotent (200, même corps), conflit (409), effet sur les soldes.
- Message d'assertion = le corps (`"{body}"`) pour diagnostiquer sans relancer.

## Ownership (propriété)

Chaque valeur a un seul propriétaire ; elle est libérée quand il sort de portée. Choisir qui possède quoi :

| Valeur | Possédée par | Pourquoi |
|---|---|---|
| corps de requête (`CreateExpense`) | le service (`req: CreateExpense`, par valeur) | le handler n'en a plus besoin ; le service peut déplacer ses champs sans copier |
| état partagé (`AppState`) | axum, cloné par requête | `#[derive(Clone)]` bon marché : `PgPool` et `Arc<JwtKeys>`, `Arc<str>` = compteurs de références, pas de copie des données |
| texte validé (`payee`, `reason`) | variable locale `String` du service | produit une fois par `required_text`, ensuite seulement prêté |
| transaction (`tx`) | le service qui l'a ouverte | elle seule décide `commit` ; abandonnée (sortie par `?`) = annulation automatique |

- Déplacer plutôt que cloner : `.clone()` seulement si deux propriétaires sont réellement nécessaires (ex. valeur gardée pour l'audit et pour la réponse). Un `.clone()` ajouté pour faire taire le compilateur cache souvent une mauvaise répartition des rôles.
- Partage entre tâches : `Arc<T>` (lecture seule) ; jamais `Rc` (non `Send`). Mutabilité partagée : la base de données, pas un `Mutex` global en mémoire (plusieurs instances et redémarrages).
- Travail CPU long (Argon2) : `tokio::task::spawn_blocking(move || …)` avec des données **possédées** (`String`, pas `&str`) car la closure doit être `'static` (`services/password.rs`).

## Borrowing (emprunt) et lifetimes

Règle : plusieurs `&T` **ou** un seul `&mut T` à la fois.

- Paramètres de service et de repository : emprunter, ne pas prendre possession — `state: &AppState`, `auth: &AuthUser`, `conn: &mut PgConnection`, `name: &str` (pas `&String`), `Option<&str>` via `.as_deref()`.
- Transaction : passer `&mut tx` à chaque appel ; l'emprunt mutable se termine à la fin de l'appel, ce qui permet de l'enchaîner (`repo::a(&mut tx).await?; repo::b(&mut tx).await?;`). Ne jamais garder deux emprunts de `tx` vivants en même temps (ex. un résultat qui emprunte encore la connexion).
- Structs d'écriture qui empruntent au lieu de copier : la lifetime `'a` dit « ne peut pas vivre plus longtemps que les données prêtées ».

```rust
pub struct NewExpense<'a> {   // repositories/expense_repo.rs
    pub id: Uuid,
    pub number: &'a str,      // prêté par la String `number` du service
    // …
}
repo::insert(&mut tx, repo::NewExpense { id, number: &number, /* … */ }).await?;
```

  Même modèle : `AuditEntry<'a>` (`action: &'a str`), `treasury_service::Entry<'a>`. La valeur prêtée (`number`, `reason`) doit rester vivante jusqu'à la fin de l'appel : la déclarer dans le service avant de construire la struct.
- `&'static str` = donnée présente pendant tout le programme : littéraux SQL, codes d'action d'audit (`"expense.create"`). Obligatoire pour le SQL (sqlx 0.9), ce qui interdit `format!` par construction.
- Lifetimes explicites seulement quand le compilateur les demande (struct qui contient une référence, fonction qui renvoie une référence issue d'un de plusieurs paramètres). Sinon, laisser l'élision.
- Erreur d'emprunt : restructurer (portée plus courte, valeur possédée, ordre des appels) avant d'envisager `clone()`, `Rc<RefCell>` ou `'static`.

## Sécurité mémoire ≠ sécurité globale

Le compilateur garantit, sans `unsafe` : pas d'accès après libération, pas de double libération, pas de pointeur nul, pas de course de données entre threads. Le projet n'a **aucun** bloc `unsafe` : le garder ainsi (toute exception = justification écrite et revue).

Il ne garantit **pas** :

| Risque | Parade dans ce projet |
|---|---|
| logique métier fausse (stock négatif, double encaissement) | contraintes `CHECK`, services uniques par effet (`add_stock`, `treasury_service::post`), tests d'intégration |
| course entre requêtes concurrentes (survente, solde) | transaction + `SELECT … FOR UPDATE` ; verrous consultatifs pour la clôture et les commissions |
| interblocage | ordre des verrous fixe (`CLAUDE.md`), produits triés, dépôts par id croissant |
| requête rejouée (réseau, hors ligne) | idempotence `idempotency_repo::claim` dans la même transaction |
| injection SQL | `&'static str` + `.bind()` |
| accès à un autre dépôt (IDOR) | `ensure_depot_access` (403) dans chaque service, et pour une ressource lue par son id : vérifier le dépôt de la ressource, pas seulement celui de l'URL |
| panique = requête perdue ou service arrêté | zéro `unwrap`/`expect`/indexation `[i]` non vérifiée en code métier ; `get(i)`, `?`, `ok_or_else` |
| dépassement d'entier (enveloppe silencieuse en release) | `Decimal` pour l'argent ; `checked_*` sur dates et compteurs (`checked_add_months`) |
| fuite de secret | jamais de mot de passe, jeton ou `DATABASE_URL` dans un log, un message d'erreur ou l'audit |
| déni de service | limites de taille (`DefaultBodyLimit`), de lignes (5 000), de lot (50 opérations), pagination |

Conclusion : « ça compile » prouve la sécurité mémoire, pas la justesse. Seuls les tests et la revue prouvent le reste.

## Agents et sous-agents

- Pas de sous-agent sans demande explicite de l'utilisateur : chacun repart à froid et redécouvre le contexte (coût et temps).
- Avant d'explorer le code : `graphify def|callers|callees|tests NOM`, `graphify query "…"` ; lire ensuite seulement les lignes indiquées. Recopier cette règle dans tout prompt de sous-agent qui explore.
- Quand un sous-agent est demandé, son prompt contient : le but, les fichiers et fonctions déjà identifiés, les règles qui s'appliquent (cette compétence, `CLAUDE.md`), ce qu'il ne doit pas toucher, et la forme exacte du compte rendu attendu (fichiers modifiés, commandes lancées avec leur résultat).
- Tâches indépendantes (lecture de plusieurs fichiers, commandes sans dépendance) : appels en parallèle dans un même tour, plutôt que des sous-agents.
- Le compte rendu d'un sous-agent est une **affirmation**, pas une preuve : relire le diff et relancer soi-même les tests avant de dire « fait ».
- Un sous-agent ne commite pas, ne pousse pas, ne touche pas à `.env*`, ni à la base de travail (scans et essais : base `gstock27_scan`).

## Tests corrigés et vérifiés

- Un bug corrigé = d'abord un test qui échoue et reproduit le bug, puis la correction, puis le test qui passe. Voir le test échouer prouve qu'il teste vraiment quelque chose.
- Un test rouge se corrige dans le **code**, pas en affaiblissant l'assertion. Modifier l'attente d'un test seulement si la règle métier a changé, et le dire.
- Jamais `#[ignore]`, assertion supprimée, `--no-verify` ou délai arbitraire pour faire passer une suite.
- Vérifier avant d'annoncer : lancer `cargo test` (ou `cargo test <nom>` puis la suite entière), lire la sortie (`test result: ok. N passed; 0 failed`), et rapporter le chiffre réel. « Ça devrait passer » n'est pas une vérification.
- Un test qui ne tourne pas (base absente, compilation échouée) n'est ni vert ni rouge : le signaler comme non exécuté.
- Après une correction : relancer aussi `cargo clippy --all-targets -- -D warnings` et, si une route a changé, régénérer `openapi.json` (sinon `tests/openapi.rs` échoue).
- Compte rendu final : tests lancés, résultat chiffré, ce qui n'a pas pu être vérifié et pourquoi.
