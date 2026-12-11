# Caisse hors ligne — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** La caisse vend au comptoir pendant une coupure, garde les ventes sur l'appareil et les envoie au retour du réseau avec un statut par vente ; le stock insuffisant devient négatif et est signalé « à régulariser ».

**Architecture:** Serveur : instantané complet du dépôt (`GET …/sync/snapshot`, ETag) et envoi par lots (`POST …/sync/push`, une transaction par vente) qui réutilise `sale_service::create_inner` en mode hors ligne (prix envoyés vérifiés contre l'historique 36 h, stock négatif autorisé). Interface : IndexedDB (instantané + file d'envoi), moteur de synchronisation, Service Worker (`vite-plugin-pwa`), session persistante sur poste de caisse.

**Tech Stack:** Rust (axum 0.8, sqlx 0.9, rust_decimal, utoipa), PostgreSQL 18 ; React 19 + TS, Zustand, TanStack Query v5, `idb`, `vite-plugin-pwa`, `fake-indexeddb` (tests).

**Spec:** `docs/superpowers/specs/2026-12-11-offline-pos-design.md`

## Global Constraints

- Hors ligne = vente au comptoir uniquement ; paiement `credit` toujours rejeté dans `sync/push` (`CREDIT_OFFLINE_FORBIDDEN`, non relançable).
- Seules les ventes du mode hors ligne peuvent rendre le stock négatif ; `POST /depots/{depot_id}/sales` garde `400 InsufficientStock`.
- Prix hors ligne acceptés : prix catalogue actuel, ou prix en vigueur dans les **36 dernières heures** (`packaging_price_history`) ; sinon `PRICE_UNKNOWN`.
- Coût de la partie manquante = `stock_items.last_avg_cost` (0 si jamais connu).
- `sync/push` : 1 à **50** opérations, traitées dans l'ordre, **une transaction par opération** ; vendeur = utilisateur authentifié ; `operation_id` = clé d'idempotence, portée `sale.create`, requête stockée = forme canonique identique à `POST /sales`.
- Lots de 50, nouvel essai à délai croissant 2 s → 4 s → 8 s … plafond **5 min** ; instantané rafraîchi toutes les **2 min** en ligne.
- Session persistante (`localStorage`) **uniquement** sur un appareil déclaré poste de caisse ; expiration `JWT_TTL_MINUTES` inchangée (8 h).
- Conventions du dépôt : SQL `&'static str`, montants `Decimal`/chaînes, pas de `unwrap`/`expect` hors tests, `AppJson`/`AppQuery`, `#[utoipa::path]` + `openapi.json` régénéré, paramètres de chemin nommés (`{depot_id}`), écritures auditées dans la transaction, nouvelle migration (jamais modifier une appliquée), libellés en casse de phrase.

## Review Focus

1. **Vente tentée en ligne, réponse perdue, puis mise en file** : le push avec la même clé renvoie la vente existante (`applied`, même `sale_id`), jamais un doublon ni un 409 → test `push_replays_online_sale_with_same_key` (Task 3).
2. **Achat en casiers alors que les bouteilles sont négatives** : le solde bouteille revient ≥ 0 par déconditionnement, total exact → test `add_stock_covers_negative_balance_by_unpacking` (Task 2).
3. **Lot où la 2ᵉ vente échoue** : la 1ʳᵉ et la 3ᵉ sont appliquées, statut par vente → test `push_isolates_failures_in_batch` (Task 3).
4. **Jeton expiré pendant l'envoi** : la file reste intacte après le 401 et la déconnexion forcée → test `push_on_401_keeps_outbox` (Task 8).
5. **Inventaire ouvert sur un produit négatif** : le comptage fige une quantité attendue négative sans erreur → test `inventory_count_accepts_negative_expected` (Task 2).

---

### Task 1: Migration hors ligne

**Files:**
- Create: `backend/migrations/0022_offline_sales.sql`
- Test: `backend/tests/offline_schema.rs`

**Interfaces:**
- Produces (schéma) :
  - `stock_items.quantity_base` et `stock_balances.quantity` peuvent être < 0 ; `stock_items.stock_value` peut être < 0 ; contrainte vide remplacée par `CHECK (quantity_base > 0 OR (quantity_base = 0 AND stock_value = 0) OR (quantity_base < 0 AND stock_value <= 0))`.
  - `stock_items.last_avg_cost NUMERIC NOT NULL DEFAULT 0 CHECK (last_avg_cost >= 0)`, initialisé à `stock_value / quantity_base` là où `quantity_base > 0`.
  - `inventory_lines.expected_quantity` sans `>= 0`.
  - `sales.is_offline BOOLEAN NOT NULL DEFAULT false`, `sales.offline_ref TEXT`, `sales.client_created_at TIMESTAMPTZ`, index unique `(depot_id, offline_ref) WHERE offline_ref IS NOT NULL`.
  - `sale_lines.shortage_base BIGINT NOT NULL DEFAULT 0 CHECK (shortage_base >= 0)`, `sale_lines.price_mismatch BOOLEAN NOT NULL DEFAULT false`.
  - `packaging_price_history (id UUID PK, packaging_id UUID FK, price_type TEXT CHECK IN ('retail','wholesale'), price NUMERIC NOT NULL, valid_from TIMESTAMPTZ NOT NULL, valid_to TIMESTAMPTZ NULL)` + index `(packaging_id, price_type, valid_to)` ; déclencheur `AFTER UPDATE OF price_retail, price_wholesale ON product_packagings` qui ferme la ligne ouverte (`valid_to = now()`) et ouvre la nouvelle si le prix n'est pas NULL ; amorçage d'une ligne ouverte par prix existant.

- [ ] **Step 1: Write the failing tests** in `tests/offline_schema.rs` (`#[sqlx::test]`, produit créé via `Ctx`) :
  - `price_change_writes_history` : `PATCH` du `price_retail` 650 → 700 ; `SELECT price, valid_to IS NULL FROM packaging_price_history WHERE packaging_id=$1 AND price_type='retail' ORDER BY valid_from` = `[(650, false), (700, true)]`.
  - `negative_stock_is_storable` : `UPDATE stock_items SET quantity_base=-3, stock_value=-1500` réussit ; `stock_value=10` avec `quantity_base=-3` échoue.
- [ ] **Step 2: Run** `cargo test --test offline_schema` → FAIL (table absente).
- [ ] **Step 3: Write `0022_offline_sales.sql`** (noms exacts des contraintes à lire dans `0003_stock.sql`, `0010_inventories.sql` ; `ALTER TABLE … DROP CONSTRAINT …`).
- [ ] **Step 4: Run** `cargo test --test offline_schema` → PASS ; `cargo test` complet → PASS (aucune régression).
- [ ] **Step 5: Commit** `feat(db): offline sales schema, negative stock, price history`.

### Task 2: Stock négatif dans le moteur de stock

**Files:**
- Modify: `backend/src/services/unpack.rs`, `backend/src/services/stock_service.rs`, `backend/src/repositories/stock_repo.rs`
- Test: `backend/src/services/unpack.rs` (module `tests`), `backend/tests/stock_negative.rs`

**Interfaces:**
- Produces:
  - `unpack::plan_with_shortage(balances: &[Bal], target: Uuid, need: i64) -> Result<(Vec<Unpack>, i64), PlanError>` — mêmes ouvertures que `plan` sur ce qui existe (soldes négatifs comptés comme 0), renvoie le manque restant en conditionnements cibles (≥ 0) au lieu de `Insufficient`.
  - `unpack::cover_negatives(balances: &[Bal]) -> Result<Vec<Unpack>, PlanError>` — pour chaque conditionnement négatif (du plus petit facteur au plus grand), ouvre le plus petit conditionnement supérieur positif jusqu'à ≥ 0 ou épuisement.
  - `pub struct Removal { pub movements: Vec<Movement>, pub shortage_base: i64, pub value_out: Decimal }`
  - `stock_service::remove_stock_allowing_shortage(conn: &mut PgConnection, ctx: &MoveCtx<'_>, pk: &PackagingInfo, qty: i64) -> AppResult<Removal>` — partie couverte au CUMP (règle actuelle), partie manquante × `last_avg_cost` (par unité de base), solde du conditionnement vendu négatif du manque.
  - `add_stock` (signature inchangée) : après l'entrée, applique `cover_negatives` (mouvements `unpack`) ; `Valuation::CurrentAverage` sur stock ≤ 0 utilise `last_avg_cost`.
  - `stock_repo::set_item_totals` met aussi à jour `last_avg_cost = new_v / new_q` quand `new_q > 0` (inchangé sinon).
  - `remove_stock` existant : inchangé (refuse le manque ; soldes négatifs = 0 disponible).

- [ ] **Step 1: Unit tests** dans `unpack.rs` :
  - `shortage_after_unpacking` : bouteille 2, casier(24) 0, besoin 5 → `([], 3)`.
  - `shortage_uses_larger_first` : bouteille 0, casier 1, besoin 30 → 1 ouverture (24) et manque 6.
  - `cover_negatives_opens_one_case` : bouteille −3, casier 2 → 1 ouverture de casier (into_target 24).
  - `cover_negatives_noop_when_positive`.
- [ ] **Step 2: Integration tests** `tests/stock_negative.rs` (produit bière bouteille/casier 24, achat 1 casier à 12 000 → CUMP 500) :
  - `removal_with_shortage_costs_last_cump` : retirer 30 bouteilles → `shortage_base = 6`, `value_out = 12000 + 6×500 = 15000`, `stock_items = (-6, -3000)`, solde bouteille −6.
  - `add_stock_covers_negative_balance_by_unpacking` : puis achat 1 casier à 13 200 → `quantity_base = 18`, solde bouteille 18, casier 0, `stock_value = 10200`.
  - `online_remove_still_refuses_shortage` : `remove_stock` 30 → `InsufficientStock`.
  - `inventory_count_accepts_negative_expected` : stock −6, inventaire ouvert, `PUT /inventories/{inventory_id}/counts` bouteille 0 → 200, `expected_quantity = -6`.
- [ ] **Step 3: Run** `cargo test unpack:: --lib` et `cargo test --test stock_negative` → FAIL.
- [ ] **Step 4: Implement** les fonctions ci-dessus.
- [ ] **Step 5: Run** les deux commandes → PASS ; `cargo test` → PASS.
- [ ] **Step 6: Commit** `feat(stock): allow shortages for offline sales, auto-cover negatives on entry`.

### Task 3: Endpoint `sync/push` (ventes hors ligne)

**Files:**
- Create: `backend/src/dto/sync.rs`, `backend/src/services/sync_service.rs`, `backend/src/handlers/sync.rs`
- Modify: `backend/src/services/sale_service.rs`, `backend/src/repositories/sale_repo.rs`, `backend/src/routes/mod.rs`, `backend/src/openapi.rs`, `backend/src/dto/mod.rs`, `backend/src/services/mod.rs`, `backend/src/handlers/mod.rs`, `backend/openapi.json`
- Test: `backend/tests/sync_push.rs`

**Interfaces:**
- Consumes: `stock_service::remove_stock_allowing_shortage` (Task 2).
- Produces:
  - DTO `SyncPush { operations: Vec<SyncOperation> }` ; `SyncOperation { operation_id: Uuid, kind: SyncKind /* "sale" */, client_created_at: DateTime<Utc>, offline_ref: String /* 1..=40, [A-Za-z0-9-] */, sale: OfflineSale }` ; `OfflineSale` = champs de `CreateSale` sans `idempotency_key`, lignes `OfflineSaleLine { packaging_id, quantity, discount: Option<Decimal>, unit_price: Decimal }`.
  - Réponse `SyncPushResponse { results: Vec<SyncResult> }` ; `SyncResult { operation_id, status: SyncStatus /* applied | applied_with_shortage | rejected */, sale_id: Option<Uuid>, number: Option<String>, shortages: Vec<Shortage { product_id, packaging_id, missing_base: i64 }>, price_mismatches: Vec<Uuid /* packaging_id */>, error: Option<SyncError { code: String, message: String, retryable: bool }> }`.
  - `pub struct OfflineMeta { pub offline_ref: String, pub client_created_at: DateTime<Utc>, pub unit_prices: Vec<Decimal> }` ; `sale_service::create_inner(state, auth, depot_id, req: CreateSale, quote_id: Option<Uuid>, offline: Option<&OfflineMeta>) -> AppResult<(bool, Value)>` (les appels existants passent `None`). En mode hors ligne : `remove_stock_allowing_shortage`, `shortage_base` par ligne, colonnes `is_offline/offline_ref/client_created_at`, audit `sale.offline_sync`. Requête idempotente stockée = `json!({"depot_id", "quote_id": null, "body": <CreateSale canonique>})` (identique au chemin en ligne) ; la clé = `operation_id.to_string()`.
  - Route `POST /depots/{depot_id}/sync/push` → `handlers::sync::push` (tout utilisateur du dépôt, `AppJson`) ; `sync_service::push(state, auth, depot_id, req) -> AppResult<SyncPushResponse>` : validation du lot (1..=50 sinon 400), puis chaque opération dans son propre appel `create_inner` ; erreur métier → `rejected` avec code (`CREDIT_OFFLINE_FORBIDDEN` vérifié avant l'appel ; `CASH_SESSION_REQUIRED` retryable ; autres `AppError` → code de l'erreur, non relançable) ; `InsufficientStock` n'arrive plus en mode hors ligne.
  - Dans cette tâche, `unit_prices` est vérifié contre le **prix actuel seulement** (différent → `PRICE_UNKNOWN`) ; Task 4 élargit.

- [ ] **Step 1: Write failing tests** `tests/sync_push.rs` (boutique du test `sales.rs` : bouteille 650, casier 24, stock 2 casiers, caisse ouverte avec `fund_safe`) :
  - `push_applies_offline_sale` : 1 opération 2 bouteilles espèces 1300 → `status = "applied"`, `number` commence par `D1-V`, vente `is_offline = true`, `offline_ref` renvoyé par `GET /sales/{sale_id}`, espèces +1300 sur la session.
  - `push_shortage_goes_negative` : 60 bouteilles (stock 48) → `applied_with_shortage`, `shortages[0].missing_base = 12`, `GET /depots/{depot_id}/stock?product_id=` → `quantity_base = -12`.
  - `push_is_idempotent` : même lot deux fois → même `sale_id`, une seule vente en base.
  - `push_replays_online_sale_with_same_key` : `POST /sales` avec `idempotency_key = K`, puis push `operation_id = K` mêmes lignes/paiements → `applied`, même `sale_id`.
  - `push_rejects_credit` : paiement `credit` → `rejected`, `error.code = "CREDIT_OFFLINE_FORBIDDEN"`, `retryable = false`.
  - `push_rejects_without_cash_session` : session clôturée → `rejected`, `CASH_SESSION_REQUIRED`, `retryable = true`.
  - `push_isolates_failures_in_batch` : [ok, crédit, ok] → statuts `[applied, rejected, applied]`.
  - `push_rejects_batch_over_50` : 51 opérations → 400.
  - `push_uses_authenticated_seller` : vente créée avec `seller_id` = utilisateur du jeton.
  - `online_sale_still_refuses_shortage` : `POST /sales` 60 bouteilles → 400.
- [ ] **Step 2: Run** `cargo test --test sync_push` → FAIL (404).
- [ ] **Step 3: Implement** DTO, `OfflineMeta`, `create_inner(.., offline)`, `sync_service::push`, handler `#[utoipa::path]`, route, `openapi.rs` ; `cargo run --bin openapi > openapi.json`.
- [ ] **Step 4: Run** `cargo test --test sync_push` → PASS ; `cargo test` (dont `tests/openapi.rs`) → PASS ; `cargo clippy --all-targets -- -D warnings` → OK.
- [ ] **Step 5: Commit** `feat(api): batched offline sale sync with per-operation status`.

### Task 4: Prix hors ligne (historique 36 h)

**Files:**
- Modify: `backend/src/services/sale_service.rs`, `backend/src/repositories/catalog_repo.rs`
- Test: `backend/tests/sync_push.rs`

**Interfaces:**
- Consumes: `packaging_price_history` (Task 1), `OfflineMeta.unit_prices` (Task 3).
- Produces: `catalog_repo::price_seen_since(conn: &mut PgConnection, packaging_id: Uuid, price_type: PriceType, price: Decimal, since: DateTime<Utc>) -> AppResult<bool>` (ligne de l'historique de ce prix avec `valid_to IS NULL OR valid_to >= since`, comparaison décimale exacte) ; en mode hors ligne, prix ≠ actuel mais vu depuis `now() - 36 h` → ligne au prix envoyé, `price_mismatch = true`, `packaging_id` dans `price_mismatches` ; sinon `PRICE_UNKNOWN`. Remise : `discount ≤ quantité × prix envoyé`.

- [ ] **Step 1: Failing tests** :
  - `push_accepts_recent_old_price` : prix 650 → 700 ; push à 650 → `applied`, `price_mismatches = [bouteille]`, `sale_lines.unit_price = 650`, `price_mismatch = true`.
  - `push_rejects_unknown_price` : push à 100 → `rejected`, `PRICE_UNKNOWN`.
  - `push_rejects_price_older_than_36h` : historique fermé avec `valid_to = now() - 37 h` (UPDATE direct en base) → `PRICE_UNKNOWN`.
- [ ] **Step 2: Run** `cargo test --test sync_push push_ -- --nocapture` → les 3 FAIL.
- [ ] **Step 3: Implement** `price_seen_since` et la vérification dans `create_inner`.
- [ ] **Step 4: Run** `cargo test --test sync_push` → PASS ; `cargo test` → PASS.
- [ ] **Step 5: Commit** `feat(sales): accept offline prices seen within 36 hours, flag mismatches`.

### Task 5: Endpoint `sync/snapshot`

**Files:**
- Create: `backend/src/repositories/sync_repo.rs`
- Modify: `backend/src/dto/sync.rs`, `backend/src/services/sync_service.rs`, `backend/src/handlers/sync.rs`, `backend/src/routes/mod.rs`, `backend/src/openapi.rs`, `backend/openapi.json`
- Test: `backend/tests/sync_snapshot.rs`

**Interfaces:**
- Produces: `GET /depots/{depot_id}/sync/snapshot` (tout utilisateur du dépôt) → `SyncSnapshot { generated_at, depot: { id, code, name }, user: { id, role }, cash_session_id: Option<Uuid>, products: [{ id, sku, name, track_stock, packagings: [{ id, name, units_per_package, is_base, is_sellable, price_retail: Option<String>, price_wholesale: Option<String>, containers: [{ container_id, quantity }] }] }], containers: [{ id, name, deposit_price }], stock: [{ product_id, quantity_base, balances: [{ packaging_id, quantity }] }], customers: [{ id, code, name, phone, containers: [{ container_id, quantity }] }] }` — produits/conditionnements/clients actifs seulement ; aucun coût, CUMP, plafond ni solde client. En-têtes `ETag: "<sha256 hex du corps>"`, `Cache-Control: no-store` ; `If-None-Match` égal → `304` sans corps. Empreinte via `sha2` (déjà présent sinon ajouter `sha2`).

- [ ] **Step 1: Failing tests** :
  - `snapshot_lists_catalog_stock_customers` : contient la bouteille (prix `"650"`), stock 48, client actif ; ne contient ni `avg_cost`, ni `stock_value`, ni `credit_limit`, ni `balance` (recherche de clés dans le JSON).
  - `snapshot_304_when_unchanged` : 2ᵉ appel avec `If-None-Match` = ETag → 304 ; après une vente → 200 et ETag différent.
  - `snapshot_requires_depot_access` : Staff sans le dépôt → 403.
- [ ] **Step 2: Run** `cargo test --test sync_snapshot` → FAIL.
- [ ] **Step 3: Implement** (`Ctx::raw` pour lire les en-têtes dans les tests).
- [ ] **Step 4: Run** → PASS ; `cargo test` → PASS ; openapi à jour.
- [ ] **Step 5: Commit** `feat(api): depot snapshot for offline POS with ETag`.

### Task 6: Lecture « à régulariser » et traçabilité des ventes

**Files:**
- Modify: `backend/src/dto/stock.rs`, `backend/src/services/stock_service.rs`, `backend/src/repositories/stock_repo.rs`, `backend/src/services/report_service.rs` (tableau de bord), `backend/src/models/sale.rs`, `backend/src/repositories/sale_repo.rs`, `backend/openapi.json`
- Test: `backend/tests/sync_push.rs`, `backend/tests/stock.rs`

**Interfaces:**
- Produces:
  - `GET /depots/{depot_id}/stock?negative_only=true` (produits `quantity_base < 0`) ; `StockView.to_regularize: bool` ; `avg_cost` = `None` si `quantity_base <= 0`.
  - Tableau de bord : champ `to_regularize: i64` (nombre de produits négatifs du dépôt, instantané, hors période).
  - `Sale`/`SaleResponse` : `is_offline`, `offline_ref`, `client_created_at` ; lignes : `shortage_base`, `price_mismatch` ; `SaleSummary.offline_ref` ; `GET /depots/{depot_id}/sales?q=` cherche aussi `offline_ref`.

- [ ] **Step 1: Failing tests** : `stock_negative_only_filter`, `dashboard_counts_to_regularize`, `sale_detail_shows_offline_fields`, `sales_search_by_offline_ref`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement** ; régénérer `openapi.json`.
- [ ] **Step 4: Run** `cargo test` → PASS ; clippy OK.
- [ ] **Step 5: Commit** `feat(api): expose offline sale traceability and to-regularize stock`.

### Task 7: Stockage local (IndexedDB) et appareil

**Files:**
- Create: `frontend/src/features/offline/db.ts`, `frontend/src/features/offline/outbox.ts`, `frontend/src/features/offline/device.ts`, `frontend/src/features/offline/types.ts`
- Modify: `frontend/package.json` (`idb`, dev `fake-indexeddb`), `frontend/src/test-setup.ts` (`import 'fake-indexeddb/auto'`), `frontend/src/api/types.ts` (types `SyncSnapshot`, `SyncOperation`, `SyncResult`)
- Test: `frontend/src/features/offline/outbox.test.ts`, `frontend/src/features/offline/device.test.ts`

**Interfaces:**
- Produces:
  - `openOfflineDb(): Promise<IDBPDatabase<OfflineSchema>>` — stores `snapshots` (clé `${userId}:${depotId}` → `{ etag, data: SyncSnapshot, savedAt }`), `outbox` (clé `operation_id`, index `by_owner` = `[userId, depotId]`), `rejected` (même forme + `error`), `meta`.
  - `type OutboxItem = { operation_id: string; userId: string; depotId: string; createdAt: string; offline_ref: string; sale: OfflineSale; lastError?: SyncError }`
  - `enqueueSale(item: OutboxItem): Promise<void>`, `pendingFor(userId, depotId): Promise<OutboxItem[]>` (ordre `createdAt`), `countPending(userId, depotId): Promise<number>`, `applyResults(results: SyncResult[]): Promise<{ applied: number; shortages: SyncResult[]; rejected: number }>` (applied/applied_with_shortage → supprimés ; rejected `retryable` → `lastError` ; rejected définitif → déplacé vers `rejected`), `listRejected(userId, depotId)`, `saveSnapshot/loadSnapshot(userId, depotId)`, `clearUserData(userId)` (refuse si `countPending > 0` : renvoie `false`).
  - `device.ts` : `getDevice(): { id: string; label: string | null; isCashier: boolean }` (localStorage `gstock27-device`), `setCashierDevice(label: string | null)` (label `^[A-Z0-9-]{1,12}$`, null = retirer), `nextOfflineRef(): string` → `HL-${label ?? id.slice(0,6).toUpperCase()}-${seq:04}` (séquence persistée).
- [ ] **Step 1: Failing tests** : `enqueue_then_pending_in_order`, `apply_results_routes_by_status` (applied supprimé, retryable conservé avec `lastError`, définitif → `rejected`), `clear_refused_while_pending`, `offline_ref_increments_and_persists`, `cashier_label_validated`.
- [ ] **Step 2: Run** `npx vitest run src/features/offline` → FAIL.
- [ ] **Step 3: Implement.** `npm install idb` et `npm install -D fake-indexeddb`.
- [ ] **Step 4: Run** → PASS ; `npm run lint` → OK.
- [ ] **Step 5: Commit** `feat(pos): local IndexedDB store for snapshot and outbox`.

### Task 8: Moteur de synchronisation et connectivité

**Files:**
- Create: `frontend/src/features/offline/sync.ts`, `frontend/src/features/offline/useOffline.ts`
- Modify: `frontend/src/lib/api.ts`
- Test: `frontend/src/features/offline/sync.test.ts`

**Interfaces:**
- Consumes: Task 7.
- Produces:
  - `pushPending(userId: string, depotId: string): Promise<PushOutcome>` — envoie par lots de 50 via `api.post('/depots/{depot_id}/sync/push')`, applique `applyResults` ; `PushOutcome = { status: 'done' | 'offline' | 'unauthorized' | 'error'; applied: number; shortages: SyncResult[]; rejected: number }` ; sur 401 : `unauthorized`, file intacte ; sur réseau/502/503/504 : `offline`. Exclusion par `navigator.locks.request('gstock27-sync', …)` (repli sans verrou si absent).
  - `nextDelay(attempt: number): number` = `min(2000 × 2^attempt, 300000)`.
  - `refreshSnapshot(userId, depotId): Promise<'updated' | 'unchanged' | 'offline'>` (envoie `If-None-Match`).
  - Hook `useOffline()` → `{ online: boolean; syncing: boolean; pending: number; rejected: number; syncNow(): void }` ; boucle : à `online`, au démarrage, toutes les 2 min et après chaque mise en file ; met à jour les requêtes TanStack (`stock`, `sales`) après envoi.
  - `lib/api.ts` : `isNetworkError(e: unknown): boolean` (TypeError fetch, 502/503/504, délai) ; la déconnexion forcée sur 401 n'efface pas IndexedDB.
- [ ] **Step 1: Failing tests** (fetch simulé) : `push_sends_batches_of_50` (120 éléments → 3 appels), `push_on_401_keeps_outbox`, `push_offline_on_503`, `next_delay_caps_at_5_minutes` (`nextDelay(20) === 300000`), `snapshot_uses_etag_and_handles_304`.
- [ ] **Step 2: Run** `npx vitest run src/features/offline/sync.test.ts` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** → PASS ; lint OK.
- [ ] **Step 5: Commit** `feat(pos): sync engine with batching, backoff and connectivity hook`.

### Task 9: Caisse sur l'instantané et encaissement hors ligne

**Files:**
- Modify: `frontend/src/api/queries.ts` (`useProducts`, stock POS, `useCustomers`, `useCompositions` lisent l'instantané), `frontend/src/features/pos/CheckoutDialog.tsx`, `frontend/src/features/pos/Receipt.tsx`, `frontend/src/features/pos/ProductGrid.tsx`, `frontend/src/features/pos/CustomerPicker.tsx`
- Create: `frontend/src/features/offline/offlineSale.ts`
- Test: `frontend/src/features/offline/offlineSale.test.ts`

**Interfaces:**
- Consumes: Tasks 7–8 (`loadSnapshot`, `enqueueSale`, `nextOfflineRef`, `useOffline`, `isNetworkError`).
- Produces:
  - `toOfflineSale(payload: CreateSalePayload, cart: CartLine[], priceType): OfflineSale` (ajoute `unit_price` = prix catalogue de la ligne au moment de la vente, retire `idempotency_key`).
  - `canSellOffline(payments): boolean` (faux si un paiement `credit`).
  - Encaissement : en ligne → `useCreateSale` ; si `isNetworkError` ou hors ligne → `enqueueSale` avec `operation_id = cart.idempotencyKey`, ticket provisoire (`offline_ref`, « Vente hors ligne — numéro définitif à la synchronisation »), panier vidé ; crédit désactivé hors ligne avec explication.
- [ ] **Step 1: Failing tests** : `offline_sale_carries_unit_prices`, `offline_sale_uses_cart_idempotency_key`, `credit_blocks_offline`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement** ; la grille et la recherche client lisent l'instantané (rafraîchi par `useOffline`).
- [ ] **Step 4: Run** `npm test` → PASS ; `npm run build` → OK.
- [ ] **Step 5: Commit** `feat(pos): sell from snapshot and queue sales when offline`.

### Task 10: Poste de caisse, garde-fous et indicateur

**Files:**
- Modify: `frontend/src/stores/auth.ts`, `frontend/src/components/Layout.tsx`, `frontend/src/features/cash/` (clôture), `frontend/src/features/admin/` (réglage « Ce poste est une caisse »)
- Create: `frontend/src/features/offline/OfflineStatus.tsx`, `frontend/src/features/offline/RejectedSales.tsx`
- Test: `frontend/src/stores/auth.test.ts`, `frontend/src/features/offline/OfflineStatus.test.tsx`

**Interfaces:**
- Consumes: `getDevice`, `setCashierDevice`, `useOffline`, `countPending`, `listRejected`.
- Produces:
  - Store d'authentification : stockage `localStorage` si `getDevice().isCashier`, sinon `sessionStorage` (choix au chargement ; activer/désactiver le poste migre la session) ; expiration inchangée.
  - `OfflineStatus` dans l'en-tête : « En ligne » / « Hors ligne — N ventes en attente » / « Synchronisation… » / « N ventes à traiter » (lien vers `RejectedSales`).
  - Garde-fous : déconnexion (« Fin de service » sur poste de caisse), clôture de caisse et changement de dépôt désactivés avec le message « N ventes en attente d'envoi » quand `pending > 0`.
  - Réglage Admin/Superuser connecté sur l'appareil : déclarer/retirer le poste de caisse avec libellé.
  - Déconnexion volontaire (file vide) : `clearUserData(userId)` efface l'instantané local (noms et téléphones clients) ; la déconnexion forcée sur 401 ne l'appelle pas.
- [ ] **Step 1: Failing tests** : `cashier_device_persists_session_in_local_storage`, `regular_device_uses_session_storage`, `status_shows_pending_count`, `logout_blocked_while_pending`.
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test` → PASS ; lint OK.
- [ ] **Step 5: Commit** `feat(pos): cashier device session, offline status and guards`.

### Task 11: Écrans du gérant

**Files:**
- Modify: `frontend/src/features/stock/` (filtre « À régulariser »), `frontend/src/pages/DashboardPage.tsx`, `frontend/src/pages/SaleDetailPage.tsx`, `frontend/src/features/sales/` (recherche), `frontend/src/api/queries.ts`, `frontend/src/api/types.ts`
- Test: `frontend/src/features/stock/stock.test.ts` (ou fichier existant équivalent)

**Interfaces:**
- Consumes: Task 6 (`negative_only`, `to_regularize`, champs hors ligne des ventes).
- Produces: filtre « À régulariser » (badge rouge, quantité négative), carte « À régulariser » au tableau de bord (lien vers le filtre), fiche vente « Vendue hors ligne (HL-…) » avec heure de l'appareil, lignes « X unités vendues sans stock », « prix différent du catalogue ».
- [ ] **Step 1: Failing test** : `breakdown_formats_negative_balances` (affiche `−6 bouteilles`).
- [ ] **Step 2: Run** → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `npm test` → PASS ; `npm run build` → OK.
- [ ] **Step 5: Commit** `feat(ui): to-regularize stock and offline sale details`.

### Task 12: Application installable, documentation, vérification de bout en bout

**Files:**
- Modify: `frontend/package.json` (dev `vite-plugin-pwa`), `frontend/vite.config.ts`, `frontend/index.html`, `docs/deploiement.md`, `CLAUDE.md`, `frontend/CLAUDE.md`
- Create: `frontend/public/` icônes PWA (192/512, depuis `favicon.svg`)

**Interfaces:**
- Produces: `VitePWA({ registerType: 'prompt', workbox: { navigateFallback: '/index.html', navigateFallbackDenylist: [/^\/api\//], runtimeCaching: [] } })` (aucun cache `/api`) ; manifeste `name: 'GStock27'`, `display: 'standalone'`, couleurs du thème (`brand-950`) ; message « Mode hors ligne indisponible (HTTPS requis) » si `!window.isSecureContext`.
- [ ] **Step 1: Implement** la configuration ; `npm run build` → `dist/sw.js` et `dist/manifest.webmanifest` présents.
- [ ] **Step 2: End-to-end** (serveur `STATIC_DIR` sur `localhost`, Playwright) : connexion, caisse ouverte, passage hors ligne (`context.setOffline(true)`), vente espèces → ticket `HL-…`, indicateur « 1 vente en attente », retour en ligne → vente `applied`, numéro définitif visible dans l'historique ; vente au-delà du stock hors ligne → produit dans « À régulariser ».
- [ ] **Step 3: Docs** : `docs/deploiement.md` (HTTPS requis pour le hors ligne, déclarer les postes de caisse) ; `CLAUDE.md` (ligne Ventes : mode hors ligne, `sync/push`, stock négatif) ; `frontend/CLAUDE.md` (module `features/offline/`).
- [ ] **Step 4: Run** contrôles complets : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run lint`, `npm test`, `npm run build` → tous OK.
- [ ] **Step 5: Commit** `feat(pos): installable PWA and offline documentation`.
