# Commissions vendeurs — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** commission mensuelle = % de la marge par vendeur, solde dû, versement en espèces audité.

**Architecture:** taux historisés (`seller_commission_rates`) ; commission calculée à la lecture
par une requête d'événements (vente / annulation / retour, chacun à sa date, taux à la date de
la vente) ; versements immuables (`commission_payouts`) adossés à une sortie de caisse.
Fuseau métier `BUSINESS_TIMEZONE` porté par `AppState`.

**Tech Stack:** Rust (axum, sqlx 0.9, rust_decimal), PostgreSQL 18, React 19 + TanStack Query.

**Spec:** `docs/superpowers/specs/2026-12-09-seller-commissions-design.md`

## Global Constraints
- SQL en littéraux `&'static str`, `AppJson` / `AppQuery`, zéro `unwrap`/`expect` métier.
- `Decimal` exact, aucun arrondi sauf le montant versé (`floor` à l'unité) ; JSON en chaînes.
- Écritures en transaction, audit dans la transaction, idempotence `idempotency_repo::claim`.
- Taux : 0 ≤ rate ≤ 100, 4 décimales max ; `effective_from ≥ 1er jour du mois courant` (fuseau métier).
- Mois `YYYY-MM` ; payable seulement si terminé (fin de mois ≤ maintenant).
- Frontend : montants via `lib/money.ts`, `Button` `type="button"` par défaut, casse de phrase.

## Review Focus
1. Vente annulée le mois suivant son versement → mois payé inchangé, mois d'annulation négatif. Test Task 2.
2. Changement de taux en cours de mois → chaque vente au taux de sa date ; retour au taux de la vente d'origine. Test Task 2.
3. Double versement concurrent / rejeu → un seul mouvement de caisse. Test Task 3 (rejeu + second appel → 409).
4. Montant affiché périmé (`expected_amount` ≠ calcul) → 409 sans effet. Test Task 3.
5. Vendeur Staff qui lit le relevé d'un autre → 403 ; le sien → 200. Test Task 2.

---

### Task 1: Schéma, fuseau métier, taux

**Files:** Create `migrations/0020_seller_commissions.sql`, `src/models/commission.rs`,
`src/dto/commission.rs`, `src/repositories/commission_repo.rs`,
`src/services/commission_service.rs`, `src/handlers/commissions.rs`, `tests/commissions.rs` ;
Modify `src/state.rs` (`business_tz: Arc<str>`), `src/config/mod.rs` (`BUSINESS_TIMEZONE`, défaut
`UTC`), `src/main.rs` (validation contre `pg_timezone_names` au démarrage, échec = arrêt),
`tests/common/mod.rs` + `tests/api.rs` (`business_tz: "UTC".into()`), `.env.example`, modules, routes.

**Interfaces (Produces):**
- Migration : tables du spec ; `cash_movements` : type `commission_payout` (montant < 0) ;
  `commission_payouts` immuable (trigger).
- `PUT /users/{id}/commission-rate` `{rate, effective_from?}` → `CommissionRate` (Admin, audité `commission.rate`, upsert même jour).
- `GET /users/{id}/commission-rates` → `Vec<CommissionRate>` (Admin ou soi-même), plus récent d'abord.
- `commission_service::month_start(tz)` / `current_month_first(conn, tz) -> NaiveDate` (via SQL `now() AT TIME ZONE`).

- [ ] Test `commission_rates` : Staff → 403 ; Admin `{"rate":"5"}` → 200, `effective_from` = aujourd'hui ; `"100.5"` → 400 ; `"1.12345"` → 400 ; date du mois précédent → 400 ; même jour `"7.5"` remplace (liste = 1 élément) ; lecture par le vendeur lui-même → 200, par un autre Staff → 403 ; audit `commission.rate`.
- [ ] RED → implémenter → GREEN (`cargo test --test commissions`) → commit `feat(commissions): schema, business timezone and seller rates`.

### Task 2: Calcul et relevés

**Files:** `commission_repo::events`, `commission_repo::due_before(conn, depot, seller, end)`,
`commission_service::{list, statement}`, handlers, routes, tests.

**Interfaces:**
- Événements (une requête, bornes `[start, end[` en UTC calculées en SQL par
  `($month::date)::timestamp AT TIME ZONE $tz`) : `kind` (`sale`|`cancel`|`return`), `at`,
  `document_number`, `sale_number`, `margin` (vente : `total − cost_total` ; annulation : −marge ;
  retour : `−refund_total + Σ cost_amount restocked`), `rate` (taux à la date locale de la vente
  d'origine, `COALESCE(.., 0)`).
- `CommissionEvent { kind, at, document_number, sale_number, margin, rate, commission }` ;
  commission = margin × rate / 100 (Rust, exact).
- `due` (fin du mois M) = Σ commissions de tous les événements `< end(M)` − Σ versements dépôt/vendeur.
- `GET /depots/{id}/commissions?month` → `CommissionRow { seller_id, seller_name, rate (actuel), margin, commission, due, payout: Option<PayoutRef>, payable, amount_payable }` ; vendeurs avec événement dans le mois ou `due ≠ 0`. Admin/Superuser + accès dépôt.
- `GET /depots/{id}/commissions/{seller_id}?month` → `CommissionStatement { row, events }` ; Admin/Superuser + accès dépôt, ou le vendeur lui-même (accès dépôt).

- [ ] Test `commission_statement` (taux 10 %, vente 1 : total 1000 coût 600 → +40 ; vente 2 même mois après passage du taux à 20 % → marge 200 → +40 ; retour partiel de vente 1 non remis en stock remboursé 500 → −50 ; mois = 30) ; le vendeur Staff lit son relevé (200) mais pas la liste (403) ni le relevé d'un autre (403).
  (Les dates passées sont obtenues en réécrivant `created_at` / `cancelled_at` en SQL dans le test.)
- [ ] Test `commission_cancel_next_month` : vente du mois M−2 (marge 400, taux 10 %) annulée au mois M−1 → relevé M−2 = +40 inchangé, M−1 = −40, `due` fin M−1 = 0.
- [ ] RED → implémenter → GREEN → commit `feat(commissions): monthly statements from margin events`.

### Task 3: Versements

**Files:** `cash_service::record_commission_payout`, `CashMovementType::CommissionPayout`,
`commission_service::pay`, `commission_repo::{insert_payout, payouts_total}`, handler, route, tests.

**Interfaces:** `POST /depots/{id}/commissions/{seller_id}/payouts`
`{idempotency_key, month, expected_amount, notes?}` → `CommissionStatement` (201 / 200 rejeu).
Ordre : claim → `pg_advisory_xact_lock(hashtextextended(depot||seller, 0))` → mois terminé
(sinon 400) → pas de versement pour ce mois (sinon 409) → `amount = floor(due)` > 0 (sinon 400)
→ `amount == expected_amount` (sinon 409) → caisse → insert → audit `commission.payout`.

- [ ] Test `commission_payout` : mois en cours → 400 ; sans caisse → 400 `CASH_SESSION_REQUIRED` ; `due` 30.5 → `expected_amount` "31" → 409 ; "30" → 201, caisse −30 ; rejeu → 200 même corps, un seul mouvement ; autre clé même mois → 409 ; mois suivant `due` = 0.5 + activité.
- [ ] RED → implémenter → GREEN ; `cargo clippy --all-targets -- -D warnings` ; suite complète ; commit `feat(commissions): cash payouts`.

### Task 4: Frontend — logique, types, requêtes

**Files:** `api/types.ts`, `api/queries.ts`, `features/commissions/commission.ts` (+ test).
**Interfaces:** hooks `useCommissionRates(userId)`, `useSetCommissionRate(userId)`,
`useCommissions(depotId, month)`, `useCommissionStatement(depotId, sellerId, month)`,
`usePayCommission(depotId, sellerId)` ; `commission.ts` : `previousMonth(date) -> 'YYYY-MM'`,
`monthLabel('2026-11') -> 'novembre 2026'`, `ratePayload(rate, effectiveFrom)` (0..100, 4 déc.),
`EVENT_LABEL`.
- [ ] Tests vitest : `previousMonth(new Date(2026,0,5)) === '2025-12'` ; `ratePayload('100,5')` erreur ; `ratePayload('5,25','')` → `{rate:'5.25'}`.
- [ ] RED → GREEN → commit.

### Task 5: Frontend — écrans
**Files:** `pages/CommissionsPage.tsx` (`/commissions`, `ManagerOnly`, liste + verser),
`pages/CommissionStatementPage.tsx` (`/commissions/:sellerId?month=`, imprimable),
Administration › fiche utilisateur (taux + historique), Mon compte (« Mes commissions » →
relevé du mois choisi), navigation Pilotage « Commissions ».
- [ ] `npm run build`, `npm run lint`, `npm test` verts ; vérification navigateur sur base jetable ; commit.

### Task 6: Documentation
- [ ] Puces « Commissions » dans `CLAUDE.md` §0 (backend + frontend) et `BUSINESS_TIMEZONE` ; commit.
