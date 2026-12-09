# Commandes fournisseurs — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** bons de commande fournisseur avec réceptions partielles et reliquat par ligne.

**Architecture:** tables `purchase_orders` / `purchase_order_lines` ; une réception appelle
`purchase_service::create_inner(.., Some(&OrderReceipt))` qui verrouille la commande avant le
stock et incrémente `received_quantity` dans la transaction de l'achat. Frontend : onglet
Commandes dans Achats, création, fiche avec réception / solde / annulation.

**Tech Stack:** Rust (axum, sqlx 0.9, rust_decimal), PostgreSQL 18, React 19 + TanStack Query.

**Spec:** `docs/superpowers/specs/2026-12-09-purchase-orders-design.md`

## Global Constraints
- SQL en littéraux `&'static str` (pas de `format!`), corps via `AppJson`, requêtes via `AppQuery`.
- Montants `NUMERIC`/`Decimal`, chaînes JSON via `dto::common::money` ; frontend `lib/money.ts`.
- Zéro `unwrap`/`expect` en code métier ; écritures en transaction ; audit dans la transaction.
- Droits : Admin/Superuser (`PURCHASERS`) + `ensure_depot_access` ; 404 pour un autre dépôt.
- Numéro `{code_dépôt}-BC{année}-{seq:06}`, compteur `document_counters` clé `purchase_order`.
- Ordre des verrous : commande → stock → fournisseur → emballages → caisse.
- Libellés en casse de phrase ; `Button` `type="button"` par défaut.

## Review Focus
1. Deux réceptions concurrentes du même reliquat → la seconde est refusée (verrou + CHECK), jamais de reçu > commandé. Test : réception dépassant le reliquat restant après une première réception → 400.
2. Rejeu d'une réception (même clé) → même achat, reçu non doublé. Test dans Task 2.
3. Même ligne de commande deux fois dans une réception → 400. Test Task 2.
4. Achat direct inchangé (sans commande) → tests `tests/purchases.rs` existants verts.
5. Commande d'un autre dépôt (GET/receive/close) → 404. Test Task 1 (GET) et Task 3.

---

### Task 1: Schéma, création, liste, détail

**Files:**
- Create: `backend/migrations/0019_purchase_orders.sql`, `backend/src/models/purchase_order.rs`,
  `backend/src/dto/purchase_order.rs`, `backend/src/repositories/purchase_order_repo.rs`,
  `backend/src/services/purchase_order_service.rs`, `backend/src/handlers/purchase_orders.rs`,
  `backend/tests/purchase_orders.rs`
- Modify: `mod.rs` de chaque couche, `backend/src/routes/mod.rs` (routes),
  `backend/src/models/purchase.rs` + `purchase_repo.rs` (`purchase_order_id`, `purchase_order_number` dans `PurchaseSummary`)

**Interfaces (Produces):**
- Migration : tables du spec ; `purchases.purchase_order_id`, `purchase_lines.purchase_order_line_id` ;
  CHECK `0 <= received_quantity <= quantity`, `close_reason` requis si `closed|cancelled`,
  UNIQUE `(purchase_order_id, packaging_id)`.
- `models::purchase_order::{PurchaseOrder, PurchaseOrderSummary (+ supplier_name, user_name, closed_by_name, remaining_lines), PurchaseOrderLine (+ product_name, packaging_name, units_per_package, remaining_quantity), OrderReceiptRef {id, number, total, created_at}}`
- `dto::purchase_order::{CreatePurchaseOrder {idempotency_key, supplier_id, expected_date: Option<NaiveDate>, notes, lines: Vec<CreatePurchaseOrderLine {packaging_id, quantity, unit_cost}>}, PurchaseOrderListParams {status, supplier_id, q, from, to, limit, offset}, PurchaseOrderResponse {#[flatten] order, lines, receipts}, ReceivePurchaseOrder, ReceiveLine, ClosePurchaseOrder {reason}}`
- `purchase_order_repo::{insert_order, insert_line, find, lock(conn, id) -> Option<PurchaseOrder>, lines, receipts, list, add_received(conn, line_id, qty) -> u64, set_status, mark_closed(conn, id, status, user, reason)}`
- Routes : `GET|POST /depots/{id}/purchase-orders`, `GET /purchase-orders/{id}`.

- [ ] Test `order_create_list_get` : Staff → 403 ; Admin → 201, `number` commence par `D1-BC`, `status = "open"`, `total = "9000"` (2 lignes 10×400 + 5×1000) ; ligne `remaining_quantity = 10` ; doublon de conditionnement → 400 ; fournisseur inactif → 400 ; rejeu même clé → 200 même id ; liste `?status=open` = 1, `?q=BC` = 1 ; GET depuis un Superuser sans accès au dépôt → 404 ; stock inchangé.
- [ ] `cargo test --test purchase_orders` → FAIL (route absente).
- [ ] Implémenter (statut de liste `open` = `open|partially_received` côté filtre ? non : filtre exact ; valeur spéciale `pending` = `open|partially_received` pour « en cours »).
- [ ] `cargo test --test purchase_orders` → PASS ; commit `feat(purchase-orders): schema, create, list and detail`.

### Task 2: Réception partielle

**Files:** Modify `purchase_service.rs` (`create` → `create_inner(state, auth, depot_id, req, order: Option<&OrderReceipt>)`), `purchase_repo::{insert_purchase, insert_line}` (colonnes de lien), `purchase_order_service.rs` (`receive`), handler + route `POST /purchase-orders/{id}/receive`, tests.

**Interfaces:**
- `pub(crate) struct OrderReceipt { pub order_id: Uuid, pub line_ids: Vec<Uuid> }` (même ordre que `req.lines`).
- `purchase_order_service::lock_for_receipt(conn, &OrderReceipt, depot_id, supplier_id, lines: &[(packaging_id, qty)]) -> AppResult<()>` : verrou, statut `open|partially_received` (sinon 409), lignes de la commande (sinon 400), pas de doublon (400), conditionnement = celui de la ligne, `qty ≤ reliquat` (400).
- Après les lignes d'achat : `add_received` par ligne puis statut recalculé (`received` si Σ reliquat = 0 sinon `partially_received`).
- `receive` construit un `CreatePurchase` (packaging de la ligne, quantité, coût saisi) ; idempotence `purchase.create` avec requête `{depot_id, purchase_order_id, body}`.

- [ ] Tests `order_partial_receipts` : commande 10 ; réception 4 (coût 450) → 201 achat `D1-A…`, `purchase_order_number` renseigné, commande `partially_received`, reste 6, stock +4, dette = 1800 ; rejeu → 200, reste toujours 6 ; réception 7 → 400 ; même ligne deux fois → 400 ; réception 6 → `received`, reste 0 ; nouvelle réception → 409 ; détail commande : 2 `receipts`.
- [ ] Run → FAIL ; implémenter ; `cargo test` (tout, dont `purchases`) → PASS ; commit `feat(purchase-orders): partial receipts through purchase flow`.

### Task 3: Solder / annuler

**Files:** `purchase_order_service::{close, cancel}`, handlers, routes `POST /purchase-orders/{id}/close|cancel`, tests.

- [ ] Tests `order_close_and_cancel` : annuler une commande ouverte (motif) → `cancelled`, audit `purchase_order.cancel` ; motif vide → 400 ; annuler après réception → 409 ; solder `open` → 409 ; solder `partially_received` → `closed`, `closed_by_name`, audit `purchase_order.close` ; réception sur soldée → 409 ; Staff → 403 ; autre dépôt → 404.
- [ ] Run → FAIL ; implémenter ; PASS ; `cargo clippy --all-targets -- -D warnings`, `cargo fmt` ; commit `feat(purchase-orders): close and cancel`.

### Task 4: Frontend — logique et requêtes

**Files:** Create `frontend/src/features/purchases/order.ts`, `order.test.ts` ; Modify `api/types.ts`, `api/queries.ts`.

**Interfaces:** types `PurchaseOrderSummary`, `PurchaseOrderDetail`, `PurchaseOrderLine`, `PurchaseOrderStatus` ; hooks `usePurchaseOrders(depotId, status, q)` (infinite), `usePurchaseOrder(id)`, `useCreatePurchaseOrder(depotId)`, `useReceivePurchaseOrder(id)`, `useClosePurchaseOrder(id, 'close'|'cancel')` ; `order.ts` : `orderPayload(OrderForm)` (règles de `purchasePayload` sans paiements ni doublon de conditionnement), `receiptForm(detail)` (lignes au reliquat, coût de commande), `receiptPayload(ReceiptForm)` (quantité vide/0 = ligne ignorée, ≤ reliquat, au moins une ligne, paiements comme `purchasePayload`), `ORDER_STATUS_LABEL`.
- [ ] Tests vitest : doublon de conditionnement refusé ; réception ignore les lignes vides ; quantité > reliquat refusée ; paiements > total refusés ; total exact `"1800"`.
- [ ] `npx vitest run src/features/purchases/order.test.ts` FAIL → implémenter → PASS ; commit.

### Task 5: Frontend — écrans

**Files:** Create `pages/PurchaseOrdersTab.tsx` (dans `PurchasesPage` via `?tab=orders`), `pages/NewPurchaseOrderPage.tsx`, `pages/PurchaseOrderPage.tsx`, `features/purchases/ReceiptForm.tsx` ; Modify `PurchasesPage.tsx` (onglets), `PurchaseDetailPage.tsx` (lien commande), routeur (`/purchase-orders/new`, `/purchase-orders/:id`, `ManagerOnly`, `lazy` non requis).
- Création : réutiliser la recherche produit / lignes de `NewPurchasePage` (extraire le composant de lignes si nécessaire).
- Fiche : tableau commandé / reçu / reste, réceptions liées, boutons selon statut, solde/annulation en deux temps avec motif ; réception avec `useCashOut` si espèces.
- [ ] `npm run build`, `npm run lint`, `npm test` → verts ; vérification manuelle dans le navigateur (création, réception partielle, solde) ; commit.

### Task 6: Documentation
- [ ] Ajouter une puce « Commandes fournisseurs » dans `CLAUDE.md` §0 (backend et frontend) ; commit.
