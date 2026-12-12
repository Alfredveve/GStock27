# Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Importer catalogue, clients, fournisseurs, stock initial et emballages depuis un fichier Excel ou CSV, avec contrôle à blanc, application tout-ou-rien et soldes d'ouverture comptabilisés en journal `AN`.

**Architecture:** Un module `services/import/` lit le fichier (`sheet.rs`) puis un traitement par type (`products.rs`, `parties.rs`, `stock.rs`, `containers.rs`) écrit **toujours** dans une transaction via les services existants ; le mode `check` annule la transaction (simulation exacte), le mode `apply` la valide si aucune erreur. Nouveaux types `opening` (stock, grands livres tiers, emballages, trésorerie) ; `accounting_service::draft` produit le journal `AN` et exclut le stock repris de la variation mensuelle.

**Tech Stack:** Rust (axum 0.8, sqlx 0.9, rust_decimal), crates `calamine` (lecture xlsx) et `csv`, `rust_xlsxwriter` (modèles) ; React 19 + TanStack Query.

**Spec:** `docs/superpowers/specs/2026-12-12-data-import-design.md`

## Global Constraints

- Formats acceptés : `.xlsx` et `.csv` uniquement (tout autre `Content-Type` → 415 `UNSUPPORTED_FORMAT`).
- Taille max 5 Mio (`DefaultBodyLimit::max(5 * 1024 * 1024)` sur la seule route d'import), 5 000 lignes de données max (sinon 400 `TOO_MANY_ROWS`), octet NUL refusé (400).
- Admin uniquement (`auth.require_role(&[Role::Admin])`) sur toutes les routes `/imports/*`.
- Montants : `Decimal`, 4 décimales max, jamais de `f64` au-delà de la lecture de cellule (f64 → `to_string()` → `Decimal::from_str`).
- Écritures : stock via `stock_service::add_stock`, clients via `customer_repo::post_entry`, fournisseurs via `purchase_repo::post_entry`, emballages via `container_service::apply_deltas`, trésorerie via `treasury_service::post` ; audit `audit_repo::insert` dans la même transaction.
- SQL en littéraux `&'static str`, nouvelle migration `0025_opening_balances.sql` (LF), aucune migration existante modifiée.
- Toute route : `#[utoipa::path]` + entrée `openapi.rs`, paramètres nommés (`{kind}`), `openapi.json` régénéré (`cargo run --bin openapi > openapi.json`).
- Libellés d'interface en français, casse de phrase.

## Review Focus

- **Fichier Excel enregistré avec des montants en cellules numériques (ex. 1250.5, 0.1)** → montant exact `1250.5` / `0.1`, jamais `0.1000000000000000055…` ; un montant à 5 décimales → erreur de ligne, pas arrondi. (Task 2 : `money_from_float_cell`.)
- **CSV exporté par Excel français (séparateur `;`, BOM, décimales « 1 234,50 », fin de ligne CRLF)** → lu sans erreur. (Task 2 : `csv_excel_fr`.)
- **Même fichier appliqué deux fois avec deux clés différentes** → le second rejeté ligne par ligne (« solde d'ouverture déjà repris ») et rien écrit, sauf pour `products` (mise à jour idempotente). (Tasks 4, 5 : `apply_twice_rejected`.)
- **Erreur sur la dernière ligne d'un gros fichier** → aucune ligne précédente écrite. (Task 3 : `apply_with_error_writes_nothing`.)
- **Reprise faite après la clôture d'un mois précédent** → l'écriture `AN` tombe dans le mois (ouvert) de la reprise, les écritures figées du mois clos ne bougent pas ; une fois ce mois clos, elle est numérotée `AN-…` et triée avant `VE`. (Task 8 : `an_entry_in_import_month`.)

---

## File Structure

| Fichier | Rôle |
|---|---|
| `backend/migrations/0025_opening_balances.sql` | types `opening`, table `data_imports`, journal `AN` |
| `backend/src/services/import/mod.rs` | `ImportKind`, `ImportCtx`, `run` (transaction, idempotence, audit, rapport) |
| `backend/src/services/import/sheet.rs` | lecture xlsx/csv → `Sheet`, colonnes, parseurs de valeurs |
| `backend/src/services/import/products.rs` | type `products` |
| `backend/src/services/import/parties.rs` | types `customers` et `suppliers` |
| `backend/src/services/import/stock.rs` | type `stock` |
| `backend/src/services/import/containers.rs` | type `containers` |
| `backend/src/services/import/template.rs` | modèles xlsx/csv à partir des `Column` |
| `backend/src/repositories/import_repo.rs` | `data_imports`, requêtes « déjà actif ? » |
| `backend/src/dto/import.rs` | `ImportParams`, `ImportReport`, `RowError`, `ImportSummary`, `TemplateParams`, `DataImportView` |
| `backend/src/handlers/imports.rs` | handlers |
| `backend/tests/imports_*.rs`, `backend/tests/common/mod.rs` | tests (+ `Ctx::upload`) |
| `frontend/src/features/imports/*`, `frontend/src/pages/ImportsPage.tsx` | écran « Reprise des données » |

---

### Task 1: Migration et types `opening`

**Files:**
- Create: `backend/migrations/0025_opening_balances.sql`
- Modify: `backend/src/models/accounting.rs` (`Journal::An`, `AccountRole::OpeningBalance`), modèles des types de mouvements (stock `MovementType`, `ContainerMovementType`, trésorerie `MovementType`)
- Test: `backend/tests/imports_schema.rs`

**Interfaces:**
- Produces : valeurs SQL `'opening'` dans `stock_movements.movement_type`, `customer_ledger.entry_type`, `supplier_ledger.entry_type`, `container_movements.movement_type`, `treasury_movements.movement_type` ; `journal_entries.journal` accepte `'AN'` ; table `data_imports(id UUID PK, kind TEXT CHECK IN ('products','customers','suppliers','stock','containers'), depot_id UUID NULL REFERENCES depots, user_id UUID NOT NULL REFERENCES users, file_hash TEXT NOT NULL, row_count INT NOT NULL, summary JSONB NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT now())`, index `(created_at)`.
- Rust : `stock::MovementType::Opening`, `ContainerMovementType::Opening`, `treasury::MovementType::Opening`, `Journal::An` déclaré **en premier** dans l'enum (ordre dérivé : AN avant VE), `as_str` → `"AN"` ; `AccountRole::OpeningBalance` (`as_str` `"opening_balance"`, `default_number` `Some("4719")`, libellé « Reprise des soldes d'ouverture », ajouté à `ALL` → `[AccountRole; 19]`).

Contraintes SQL à poser (recréer chaque `CHECK` existant avec `'opening'` en plus) :
- `customer_ledger_sign` : `entry_type = 'opening'` → `amount <> 0` (signé) ; `supplier_ledger_sign` idem.
- `container_movements_party` : `movement_type = 'opening'` → au plus un tiers renseigné ; sans tiers ⇒ `party_delta = 0 AND empty_delta > 0` ; avec tiers ⇒ `empty_delta = 0 AND party_delta > 0`.
- `treasury_movements` : `'opening'` dans la liste.

- [ ] **Step 1: Write the failing test** `opening_types_accepted` (`#[sqlx::test]`) : insère directement une ligne `customer_ledger` `entry_type='opening'` montant `-1500` et une `supplier_ledger` `'opening'` `2500`, une `data_imports` `kind='stock'`, une `journal_entries` journal `'AN'` (avec les colonnes requises par 0024) ; assert `Ok` pour chacune. `opening_container_party_rules` : ligne `opening` avec client et `empty_delta = 3` → erreur de contrainte.
- [ ] **Step 2:** `cargo test --test imports_schema` → FAIL (contrainte `CHECK`).
- [ ] **Step 3:** Écrire la migration et les variantes Rust (toute `match` exhaustive sur ces enums doit compiler : variantes `Opening` traitées comme « entrée » là où un sens est requis).
- [ ] **Step 4:** `cargo test --test imports_schema` → PASS ; `cargo test --test accounting_settings` → PASS (rôle ajouté au plan, compte 4719 listé `used`).
- [ ] **Step 5:** Commit `feat(import): opening movement types and data_imports`.

### Task 2: Lecture des fichiers

**Files:**
- Create: `backend/src/services/import/sheet.rs`, `backend/src/services/import/mod.rs` (déclaration du module seulement)
- Modify: `backend/Cargo.toml` (`calamine`, `csv`)
- Test: tests unitaires `#[cfg(test)]` dans `sheet.rs` (fichiers xlsx de test générés en mémoire avec `rust_xlsxwriter`)

**Interfaces:**
- Produces :
```rust
pub enum FileFormat { Xlsx, Csv }
impl FileFormat { pub fn from_content_type(ct: &str) -> Option<FileFormat> } // xlsx: application/vnd.openxmlformats-officedocument.spreadsheetml.sheet ; csv: text/csv, application/csv
pub struct Column { pub key: &'static str, pub label: &'static str, pub required: bool, pub help: &'static str }
pub struct Row { pub line: u32, values: HashMap<&'static str, String> }   // valeurs trimées, "" = vide
impl Row { pub fn get(&self, key: &str) -> Option<&str> }               // None si vide
pub struct Sheet { pub rows: Vec<Row> }
pub fn read(bytes: &[u8], format: FileFormat, columns: &[Column]) -> Result<Sheet, Vec<RowError>>
pub fn money(v: &str) -> Result<Decimal, String>          // ≥ 0, ≤ 4 décimales
pub fn signed_money(v: &str) -> Result<Decimal, String>   // signé, ≤ 4 décimales
pub fn positive_int(v: &str) -> Result<i64, String>       // > 0
pub fn boolean(v: &str) -> Result<bool, String>           // oui/non/1/0/vrai/faux, insensible casse
pub fn normalize_header(h: &str) -> String                // minuscules, sans accents, espaces simples
```
- `RowError { line: u32, column: Option<String>, code: String, message: String }` est défini dans `dto/import.rs` (créé ici avec `ToSchema`).
- Règles : ligne 1 = en-têtes ; en-tête rapproché d'une `Column` par `normalize_header(label) == normalize_header(cellule)` ; colonne requise absente → erreur `line: 1, code "MISSING_COLUMN"` ; colonnes inconnues ignorées ; lignes entièrement vides ignorées ; `line` = numéro de ligne du fichier (1-based). CSV : BOM retiré, séparateur `;` si l'en-tête contient plus de `;` que de `,`, sinon `,`. Montants texte : espaces (y compris U+00A0 et U+202F) retirés, `,` → `.`. Cellule xlsx numérique : `f64::to_string()` puis même parseur ; cellule entière (`1250.0`) → `"1250"`. Première feuille seulement. Plus de 5 000 lignes non vides → `Err` `TOO_MANY_ROWS`.

- [ ] **Step 1: Write the failing tests** :
  - `csv_excel_fr` : octets `"\u{FEFF}SKU;Prix détail\r\nBIERE-65;1 234,50\r\n"`, colonnes `sku`/« SKU », `price_retail`/« Prix détail » → 1 ligne, `line == 2`, `money(row.get("price_retail"))== dec!(1234.50)`.
  - `csv_comma` : `"SKU,Prix detail\nX,10.5\n"` → en-tête sans accent reconnu, `10.5`.
  - `money_from_float_cell` : xlsx avec cellules numériques `1250.5`, `0.1`, `1250.0` → `"1250.5"`, `"0.1"`, `"1250"` ; `money("0.12345")` → `Err`.
  - `missing_required_column` → `Err` avec `code == "MISSING_COLUMN"`, `line == 1`.
  - `blank_rows_skipped`, `too_many_rows` (5 001 lignes) → `TOO_MANY_ROWS`.
  - `boolean("Oui")==Ok(true)`, `boolean("peut-être")` → `Err`.
- [ ] **Step 2:** `cargo test --lib import::sheet` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --lib import::sheet` → PASS ; `cargo clippy --all-targets -- -D warnings` propre.
- [ ] **Step 5:** Commit `feat(import): xlsx and csv sheet reader`.

### Task 3: Socle d'import, route, modèles et type `products`

**Files:**
- Create: `backend/src/services/import/{mod.rs,products.rs,template.rs}`, `backend/src/repositories/import_repo.rs`, `backend/src/dto/import.rs`, `backend/src/handlers/imports.rs`
- Modify: `routes/mod.rs`, `openapi.rs`, `handlers/mod.rs`, `repositories/mod.rs`, `dto/mod.rs`, `services/mod.rs`, `openapi.json`, `tests/common/mod.rs`
- Test: `backend/tests/imports_products.rs`

**Interfaces:**
- Routes :
  - `POST /imports/{kind}?mode=check|apply&depot_id&idempotency_key` — corps = octets du fichier, `Content-Type` → `FileFormat`. `depot_id` requis pour `customers`, `suppliers`, `stock`, `containers` (400 sinon, accès vérifié par `ensure_depot_access`), ignoré pour `products`. `idempotency_key` requis si `mode=apply` (400 sinon). Réponse 200 `ImportReport` (check, ou apply réussi) ; 422 `ImportReport` si `apply` avec erreurs.
  - `GET /imports/templates/{kind}?format=xlsx|csv` — pièce jointe `modele-{kind}.{ext}`, `no-store`.
  - `GET /imports?kind&limit&offset` — `Vec<DataImportView>` (id, kind, depot_code, user_name, row_count, summary, created_at).
- DTO :
```rust
pub enum ImportKind { Products, Customers, Suppliers, Stock, Containers } // serde snake_case, chemin {kind}
pub enum ImportMode { Check, Apply }
pub struct ImportSummary { pub created: u32, pub updated: u32,
    pub stock_value: Option<Decimal>, pub customer_balance: Option<Decimal>,
    pub supplier_balance: Option<Decimal>, pub container_quantity: Option<i64> } // montants en chaîne (money)
pub struct ImportReport { pub kind: ImportKind, pub mode: ImportMode, pub rows: u32, pub valid: bool,
    pub errors: Vec<RowError>, pub summary: ImportSummary, pub file_hash: String, pub import_id: Option<Uuid> }
```
- Service :
```rust
pub struct ImportCtx { pub import_id: Uuid, pub user_id: Uuid, pub depot_id: Option<Uuid> }
pub async fn run(state: &AppState, auth: &AuthUser, kind: ImportKind, p: ImportParams, ct: &str, body: &[u8]) -> AppResult<(StatusCode, ImportReport)>
// chaque type expose :
pub const COLUMNS: &[Column];
pub async fn process(tx: &mut PgConnection, ctx: &ImportCtx, sheet: &Sheet) -> AppResult<(Vec<RowError>, ImportSummary)>
```
- Algorithme de `run` : NUL → 400 ; `sha256(body)` ; lecture `sheet::read` (erreurs de lecture → rapport `valid=false`, 200 en check / 422 en apply) ; `BEGIN` ; si apply : `idempotency_repo::claim(user, key, "import.{kind}", {"hash": …, "depot_id": …})` (rejeu → renvoyer le rapport stocké ; requête différente → 409) puis `import_repo::insert` de `data_imports` ; `process` ; si check **ou** erreurs → `ROLLBACK` ; sinon audit `import.{kind}` (`entity_type "data_import"`, `entity_id` = import_id, `new_values` = résumé + hash + lignes) et `COMMIT`. En check, `import_id` = `None`.
- `products` (colonnes, clés) : `sku`* « SKU », `name`* « Nom du produit », `category` « Catégorie », `kind` « Type » (`produit`/`service`, défaut produit), `alcoholic` « Alcoolisé » (défaut non), `packaging`* « Conditionnement », `units`* « Unités par conditionnement », `barcode` « Code-barres », `price_retail` « Prix détail », `price_wholesale` « Prix gros », `sellable` « Vendable » (défaut oui), `purchasable` « Achetable » (défaut oui), `containers` « Emballages » (`Nom:quantité;Nom:quantité`).
  - Regroupement par SKU (insensible à la casse) ; les champs produit (nom, catégorie, type, alcoolisé) doivent être identiques sur les lignes d'un même SKU (sinon `INCONSISTENT_PRODUCT`).
  - Nouveau produit : exactement une ligne `units = 1` (`BASE_REQUIRED`) ; créé via la logique de `catalog_service::create_product` (extraire une fonction `create_product_tx(conn, …)` si nécessaire, sans changer l'API existante). Produit existant : mise à jour par le même chemin que le PATCH existant (historique des prix préservé) ; conditionnement existant (même nom, insensible à la casse) avec `units` différent → `UNITS_IMMUTABLE` ; deuxième base → `BASE_REQUIRED`. Catégorie absente → créée. Emballage inconnu → `UNKNOWN_CONTAINER` ; composition appliquée comme `PUT …/containers`. Service avec composition ou `units ≠ 1` → `SERVICE_PACKAGING`.
  - `created`/`updated` comptent les **produits**.
- `tests/common` : `pub async fn upload(&self, uri: &str, token: &str, content_type: &str, body: Vec<u8>) -> R<(StatusCode, Value)>` (POST brut).

- [ ] **Step 1: Write the failing tests** (`imports_products.rs`) :
  - `check_reports_without_writing` : CSV 3 lignes (BIERE base 1 + casier 24, EAU base 1) → 200, `valid`, `summary.created == 2`, `import_id == null` ; `GET /products?search=BIERE` vide.
  - `apply_creates_products` : même fichier, `mode=apply&idempotency_key=k1` → 200, produits et conditionnements présents (casier `units_per_package == 24`), `audit_actions()` contient `import.products`, `GET /imports` 1 entrée.
  - `reimport_updates_prices` : réimport avec prix détail casier changé → `updated == 1`, `created == 0`, prix mis à jour.
  - `units_immutable` : casier `12` au réimport → erreur `UNITS_IMMUTABLE` à la bonne `line`, 422 en apply, rien changé.
  - `apply_with_error_writes_nothing` : 40 lignes valides + dernière ligne `units = 0` → 422, aucun produit créé.
  - `same_key_replays` : apply deux fois `k1` → même `import_id` ; `k1` avec autre fichier → 409.
  - `admin_only` : Superuser → 403 ; `Content-Type: application/json` → 415 ; corps > 5 Mio → 413.
  - `template_csv_and_xlsx` : `GET /imports/templates/products?format=csv` → 200, première ligne = libellés des colonnes séparés par `;` ; `format=xlsx` → octets commençant par `PK`.
- [ ] **Step 2:** `cargo test --test imports_products` → FAIL.
- [ ] **Step 3:** Implémenter socle, `products`, modèles (`template.rs` : xlsx = feuille « Données » (en-têtes + une ligne d'exemple par type, définie à côté de `COLUMNS` comme `EXAMPLE: &[&str]`) + feuille « Aide » (libellé, obligatoire, `help`) ; csv = en-têtes + exemple, `;`, UTF-8 BOM, CRLF).
- [ ] **Step 4:** `cargo test --test imports_products --test openapi` → PASS (après `cargo run --bin openapi > openapi.json`).
- [ ] **Step 5:** Commit `feat(import): import framework and products`.

### Task 4: Types `customers` et `suppliers`

**Files:**
- Create: `backend/src/services/import/parties.rs`
- Modify: `services/import/mod.rs`, `repositories/import_repo.rs`
- Test: `backend/tests/imports_parties.rs`

**Interfaces:**
- Consumes : `ImportCtx`, `Sheet`, `customer_repo::post_entry`/`purchase_repo::post_entry` (`NewEntry { entry_type: "opening", reference_type: Some("import"), reference_id: Some(&import_id.to_string()), payment_method: None, note: Some("Reprise des soldes d'ouverture"), depot_id: ctx.depot_id }`).
- Produces : `import_repo::customer_has_entries(conn, id) -> bool`, `supplier_has_entries(conn, id) -> bool`.
- Colonnes clients : `code`* « Code », `name`* « Nom », `phone` « Téléphone », `address` « Adresse », `credit_limit` « Plafond de crédit » (`money`), `balance` « Solde dû » (`signed_money`, vide ou 0 = pas de reprise). Fournisseurs : idem sans plafond.
- Règles : code en double dans le fichier → `DUPLICATE_CODE` ; `COMPTOIR` → `RESERVED_CODE` ; tiers existant (code insensible à la casse) → mise à jour nom/téléphone/adresse/plafond ; solde ≠ 0 sur tiers ayant déjà une écriture de grand livre → `OPENING_ALREADY_SET` ; verrou du tiers (`SELECT … FOR UPDATE`) avant `post_entry`, tiers triés par id. Résumé : `customer_balance` / `supplier_balance` = Σ soldes repris.

- [ ] **Step 1: Write the failing tests** : `customers_with_opening_balance` (2 clients, soldes `15000` et `-2000,5`) → `GET /customers/{id}` `balance` `"15000"` et `"-2000.5"`, grand livre 1 écriture `opening` ; `suppliers_with_opening_balance` ; `apply_twice_rejected` (second fichier, autre clé, même client et solde → `OPENING_ALREADY_SET`, 422) ; `reserved_code` ; `depot_required` (sans `depot_id` → 400) ; `existing_customer_updated_without_balance`.
- [ ] **Step 2:** `cargo test --test imports_parties` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --test imports_parties` → PASS.
- [ ] **Step 5:** Commit `feat(import): customers and suppliers with opening balances`.

### Task 5: Type `stock`

**Files:**
- Create: `backend/src/services/import/stock.rs`
- Modify: `services/import/mod.rs`, `repositories/import_repo.rs`
- Test: `backend/tests/imports_stock.rs`

**Interfaces:**
- Consumes : `stock_service::add_stock(conn, &MoveCtx { operation_id: ctx.import_id, depot_id, user_id: Some(ctx.user_id), movement_type: MovementType::Opening, reference_type: Some("import"), reference_id: Some(&id), reason: Some("Reprise du stock") }, &pk, qty, Valuation::PerPackage(unit_cost))`, `stock_repo::packaging_infos`.
- Produces : `import_repo::stock_has_movements(conn, depot_id, product_id) -> bool`.
- Colonnes : `sku`* « SKU », `packaging`* « Conditionnement », `quantity`* « Quantité » (`positive_int`), `unit_cost`* « Coût unitaire » (`money`).
- Règles : SKU/conditionnement inconnu → `UNKNOWN_PACKAGING` ; service ou `track_stock = false` → `NOT_STOCKED` ; produit avec mouvements dans ce dépôt (avant l'import) → `OPENING_ALREADY_SET` ; doublon (même SKU+conditionnement) → `DUPLICATE_LINE` ; lignes appliquées par `product_id` croissant (ordre des verrous). Résumé : `stock_value` = Σ quantité × coût.

- [ ] **Step 1: Write the failing tests** : `opening_stock_valued` (casier 10 × `18000`, bouteille 5 × `800`) → stock total 245 bouteilles, `stock_value == "184000"`, mouvements `opening` ; `apply_twice_rejected` ; `service_refused` ; `product_with_activity_refused` (un ajustement préalable → `OPENING_ALREADY_SET`).
- [ ] **Step 2:** `cargo test --test imports_stock` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --test imports_stock` → PASS.
- [ ] **Step 5:** Commit `feat(import): opening stock`.

### Task 6: Type `containers`

**Files:**
- Create: `backend/src/services/import/containers.rs`
- Modify: `services/import/mod.rs`, `services/container_service.rs` (`Opening` dans la table de correspondance tiers : `Party::None` → vides, `Customer`/`Supplier` → solde tiers), `repositories/import_repo.rs`
- Test: `backend/tests/imports_containers.rs`

**Interfaces:**
- Consumes : `container_service::apply_deltas(conn, &ApplyCtx { operation_id: ctx.import_id, depot_id, party, reference_type: Some("import"), reference_id: Some(&id), user_id, reason: Some("Reprise des emballages") }, deltas)` avec `ContainerDelta { kind: Opening, empty_delta: q (dépôt) | 0, party_delta: 0 | q (tiers), spill_to_empties: false }` ; un appel par détenteur (tiers triés : dépôt, puis clients puis fournisseurs par id).
- Produces : `import_repo::container_has_movements(conn, depot_id, party: &Party, container_id) -> bool`.
- Colonnes : `holder`* « Détenteur » (`depot`/`dépôt`, `client`, `fournisseur`), `code` « Code du tiers » (requis sauf dépôt), `container`* « Emballage » (code ou nom), `quantity`* « Quantité » (`positive_int`).
- Règles : tiers inconnu → `UNKNOWN_PARTY` ; emballage inconnu → `UNKNOWN_CONTAINER` ; mouvement antérieur pour ce couple → `OPENING_ALREADY_SET`. Résumé : `container_quantity` = Σ quantités.

- [ ] **Step 1: Write the failing tests** : `opening_containers` (dépôt 50 casiers, client C001 12 casiers, fournisseur F001 30 bouteilles) → soldes `container_stock`, `customer_containers`, `supplier_containers` corrects, mouvements `opening` dans le journal des emballages ; `apply_twice_rejected` ; `unknown_party`.
- [ ] **Step 2:** `cargo test --test imports_containers` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --test imports_containers --test containers` → PASS.
- [ ] **Step 5:** Commit `feat(import): opening containers`.

### Task 7: Reprise de trésorerie `opening`

**Files:**
- Modify: `dto/treasury.rs` (type d'écriture `opening`), `services/treasury_service.rs` (écriture Admin), `repositories/treasury_repo.rs`, `openapi.json`
- Test: `backend/tests/treasury.rs` (ajouts)

**Interfaces:**
- `POST /treasury/accounts/{account_id}/entries` accepte `kind: "opening"` : montant > 0, refus 409 `OPENING_ALREADY_SET` si le compte a déjà un mouvement, motif facultatif, idempotent, audit `treasury.opening`.
- Produces : `treasury_movements.movement_type = 'opening'` (montant positif).

- [ ] **Step 1: Write the failing tests** : `opening_entry_sets_balance` (coffre neuf, `opening 250000` → solde `"250000"`) ; `opening_refused_after_movement` (409) ; `opening_admin_only` (Superuser 403).
- [ ] **Step 2:** `cargo test --test treasury` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --test treasury` → PASS.
- [ ] **Step 5:** Commit `feat(treasury): opening balance entry`.

### Task 8: Journal `AN` en comptabilité

**Files:**
- Modify: `services/accounting_service.rs` (`opening_entries`, filtre de la variation), `repositories/accounting_repo.rs`, `services/accounting_close_service.rs` (`checks`), `dto/accounting.rs`, `services/accounting_export_service.rs` si le journal y est énuméré, `openapi.json`
- Test: `backend/tests/accounting_opening.rs`

**Interfaces:**
- `async fn opening_entries(conn, tz, chart, (start, end), out)` appelé dans `draft` : une écriture par `data_imports` de type `customers`, `suppliers`, `stock` créée dans la période (journal `AN`, `at` = `created_at`, pièce `REP-{8 premiers caractères de l'id}`, libellé « Reprise des soldes d'ouverture », `source_type "import"`, `source_id` = id) :
  - stock : Σ `value_delta` des mouvements `opening` de l'import → D `Stock` / C `OpeningBalance` ;
  - clients : par écriture `opening` : montant > 0 → D `Customers` aux. code client ; < 0 → C `Customers` aux. ; contrepartie `OpeningBalance` ;
  - fournisseurs : > 0 → C `Suppliers` aux. ; < 0 → D `Suppliers` aux. ;
  - contrepartie `OpeningBalance` regroupée en une ligne au débit et/ou une au crédit (jamais une ligne à double montant).
- Une écriture par mouvement de trésorerie `opening` : D `Treasury` (clé = compte) / C `OpeningBalance`, journal `AN`.
- `repo::stock_variation_in_period` exclut `movement_type = 'opening'`.
- `first_activity_month` inchangé (les mouvements `opening` y figurent déjà via `stock_movements`, grands livres, `treasury_movements`).
- `ChecksView.opening_balance: Decimal` (chaîne) = solde débit − crédit du compte du rôle `OpeningBalance` cumulé jusqu'à la fin de la période (via `range_entries`).
- Interface frontend : `JOURNALS` doit contenir `AN` « À-nouveaux (reprise) » (fait en Task 9).

- [ ] **Step 1: Write the failing tests** (`accounting_opening.rs`, avec `accounting_common`) :
  - `an_entry_balanced` : reprise clients (`15000`, `-2000`), fournisseurs (`30000`), stock (`184000`) → `GET /accounting/journal?period=` courant contient 3 écritures `AN` ; chacune Σ débit = Σ crédit ; compte `4719` crédité de `15000 − 2000 + 184000 = 197000` et débité de `30000` au total.
  - `opening_stock_not_in_variation` : seulement la reprise stock → aucune écriture `OD` de variation ce mois.
  - `party_concordance_after_import` : `GET /accounting/checks` → `party_mismatches` vide, `opening_balance == "-167000"`.
  - `treasury_opening_in_an` : `opening 250000` coffre → écriture `AN` D 5711… (compte du coffre) / C 4719.
  - `an_entry_in_import_month` + clôture : `shift_to_previous_month` la reprise, clôture du mois → écritures figées numérotées `AN-{année}-000001`, triées avant `VE`.
- [ ] **Step 2:** `cargo test --test accounting_opening` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `cargo test --test accounting_opening --test accounting_close --test accounting_reports` → PASS.
- [ ] **Step 5:** Commit `feat(accounting): opening entries journal`.

### Task 9: Écran « Reprise des données »

**Files:**
- Create: `frontend/src/features/imports/{imports.ts,imports.test.ts,ImportPanel.tsx,ImportReport.tsx}`, `frontend/src/pages/ImportsPage.tsx`, `frontend/src/pages/ImportsPage.test.tsx`
- Modify: `frontend/src/lib/api.ts` (`api.upload`), `src/api/queries.ts`, `src/api/types.ts`, `src/App.tsx` (route `/imports`, `AdminOnly`), `src/components/Layout.tsx` (entrée « Reprise des données » sous Administration), `src/features/accounting/accounting.ts` (`JOURNALS` + `AN`, `ROLE_LABEL.opening_balance`), `src/features/treasury/EntryForm.tsx` (option « Solde d'ouverture » si le compte n'a aucun mouvement)

**Interfaces:**
- `api.upload<T>(path: string, file: File, query: Query): Promise<T>` — `POST`, `Content-Type` = `file.type` sinon déduit de l'extension (`.xlsx`/`.csv`), corps = `file` ; un 422 renvoie le `ImportReport` (pas une `ApiError`) : `upload` résout `{ status, report }`.
- `imports.ts` : `IMPORT_KINDS` (clé, libellé, `needsDepot`), `contentTypeFor(file: File): string | null` (refus des autres extensions avant envoi), `summaryLines(report: ImportReport, decimals: number): string[]`.
- Hooks : `useImportCheck`, `useImportApply` (mutations), `useImports(kind?)`, `downloadTemplate(kind, format)` via `api.download`.
- Écran : choix du type, dépôt courant affiché pour les types avec dépôt, liens « Modèle Excel » / « Modèle CSV », sélection du fichier → contrôle automatique → tableau des erreurs (ligne, colonne, message) ou récapitulatif ; « Appliquer » actif seulement si `valid`, confirmation en deux temps reprenant les totaux, `idempotencyKey` (UUID) renouvelée à chaque nouveau fichier ; historique des reprises en bas.

- [ ] **Step 1: Write the failing tests** : `imports.test.ts` — `contentTypeFor` (`a.xlsx` → type xlsx, `a.CSV` → `text/csv`, `a.ods` → `null`), `summaryLines` (montants formatés) ; `ImportsPage.test.tsx` — rapport avec erreurs : bouton « Appliquer » désactivé et lignes d'erreur affichées ; rapport valide : confirmation puis appel apply avec la même clé.
- [ ] **Step 2:** `npx vitest run src/features/imports src/pages/ImportsPage.test.tsx` → FAIL.
- [ ] **Step 3:** Implémenter.
- [ ] **Step 4:** `npm test && npm run lint && npm run build` → PASS.
- [ ] **Step 5:** Commit `feat(import): data import screen`.

### Task 10: Documentation et vérification finale

**Files:**
- Modify: `CLAUDE.md` (puce « Reprise des données » : routes, types, règles `opening`, journal `AN`, rôle `OpeningBalance` 4719), `frontend/CLAUDE.md` (écran `/imports`), `stackhawk.yml` si des variables sont nécessaires pour atteindre `/imports/*`

- [ ] **Step 1:** Rédiger les deux puces (style des puces existantes, une phrase par règle).
- [ ] **Step 2:** `cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -j 2` → tout vert ; `cd frontend && npm test && npm run lint && npm run build` → vert.
- [ ] **Step 3:** Commit `docs(import): conventions`.
