# Devise de l'installation — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** une devise unique par installation (code, libellé, décimales, coupures), réglée par l'Admin, affichée partout à la place de « FCFA » en dur.

**Architecture:** table à ligne unique `currency_settings` (migration 0023) lue par `settings_repo`, exposée par `GET`/`PUT /settings/currency` et dans `sync/snapshot` ; factures et avoirs figent code + libellé à l'émission ; le frontend garde la dernière devise connue dans un store Zustand persistant (`stores/currency.ts`) utilisé par le ticket, le billetage et la saisie des montants.

**Tech Stack:** Rust (axum, sqlx 0.9, rust_decimal, utoipa), PostgreSQL 18, React 19 + TanStack Query + Zustand, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-12-currency-setting-design.md`

## Global Constraints

- Valeur initiale : code `XOF`, libellé `FCFA`, 0 décimale, coupures `10000, 5000, 2000, 1000, 500, 250, 200, 100, 50, 25, 10, 5`.
- Code : 3 lettres `A-Z` ; libellé : 1 à 8 caractères, non vide après `trim` ; décimales : 0 à 4 ; coupures : 1 à 20 montants > 0, strictement décroissants, chacun avec au plus `decimals` décimales (via `money::validate` + contrôle d'échelle).
- Aucune conversion de montant ; changement audité `settings.currency` (avant/après) dans la transaction.
- Préréglages écran : GNF (« GNF », 0, `20000, 10000, 5000, 2000, 1000, 500, 100, 50, 25, 10, 5, 1`), FCFA (valeur initiale), USD (« $ », 2, `100, 50, 20, 10, 5, 1, 0.25, 0.1, 0.05, 0.01`), EUR (« € », 2, `500, 200, 100, 50, 20, 10, 5, 2, 1, 0.5, 0.2, 0.1, 0.05, 0.02, 0.01`).
- Conventions du dépôt : SQL `&'static str`, `AppJson`, `#[utoipa::path]` + `openapi.json` régénéré, montants en chaînes, nouvelle migration (jamais modifier une appliquée), libellés en casse de phrase, `.ps1` non concernés.

## Review Focus

1. **Devise changée après émission de factures** : le PDF réimprimé d'une ancienne facture garde « Montants en FCFA » → test `invoice_pdf_keeps_issue_currency` (Task 2).
2. **Coupures mal saisies** (désordre, doublon, 0, trop de décimales pour la devise) → 400, rien d'enregistré → test `put_currency_rejects_bad_denominations` (Task 1).
3. **Saisie « 1 500,5 » en GNF (0 décimale)** → refusée à l'écran ; « 12,34 » accepté en USD → test `parse_amount_input_respects_currency_decimals` (Task 3).
4. **Caisse hors ligne** : ticket provisoire et billetage avec la devise de l'instantané, sans réseau → test `snapshot_updates_currency_store` (Task 3).
5. **Commission due 10,57 en USD** → payable 10,57 ; en GNF 10 → test `payable_amount_truncates_to_currency_decimals` (Task 2).

---

### Task 1: Paramètre de devise (base, API, instantané)

**Files:**
- Create: `backend/migrations/0023_currency_settings.sql`, `backend/src/repositories/settings_repo.rs`, `backend/src/services/settings_service.rs`, `backend/src/handlers/settings.rs`, `backend/src/dto/settings.rs`, `backend/tests/currency.rs`
- Modify: `backend/src/{repositories,services,handlers,dto}/mod.rs`, `backend/src/routes/mod.rs`, `backend/src/openapi.rs`, `backend/src/dto/sync.rs` + service du snapshot, `backend/openapi.json`

**Interfaces:**
- Produces (SQL, migration 0023, tout le schéma du plan) :
  - `currency_settings (id BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id), code TEXT NOT NULL CHECK (code ~ '^[A-Z]{3}$'), label TEXT NOT NULL, decimals SMALLINT NOT NULL CHECK (decimals BETWEEN 0 AND 4), denominations NUMERIC[] NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT now())` + ligne initiale (Global Constraints) ;
  - `ALTER TABLE invoices ADD COLUMN currency_code TEXT NOT NULL DEFAULT 'XOF', ADD COLUMN currency_label TEXT NOT NULL DEFAULT 'FCFA'` ; idem `credit_notes` (vérifier que le trigger d'immutabilité ne bloque pas l'`ALTER` ; il porte sur `UPDATE`/`DELETE`) ;
  - `commission_payouts` : remplacer `amount = trunc(amount)` par `amount = trunc(amount, 4)` (nom exact de la contrainte à lire dans le catalogue ; `DROP CONSTRAINT` + `ADD CONSTRAINT`).
- Produces (Rust) :
  - `dto::settings::Currency { code: String, label: String, decimals: i16, denominations: Vec<Decimal> }` (`Serialize`, `ToSchema`, montants en chaînes via `dto::common::money`) et `SetCurrency` (même forme, `Deserialize`, `ToSchema`) ;
  - `settings_repo::currency(conn: &mut PgConnection) -> AppResult<Currency>` ; `settings_repo::set_currency(conn, &Currency) -> AppResult<()>` ;
  - `settings_service::get(state) -> AppResult<Currency>` ; `settings_service::set(state, auth, SetCurrency) -> AppResult<Currency>` (Admin, validation, audit `settings.currency`, `entity_type` `settings`) ;
  - routes `GET /settings/currency` (tout utilisateur connecté, `SessionUser` non requis : `AuthUser`) et `PUT /settings/currency` (Admin) ;
  - `SyncSnapshot.currency: Currency` (inclus dans l'empreinte ETag).

- [ ] **Step 1: Failing tests** `tests/currency.rs` (`#[sqlx::test]`, `Ctx`) :
  - `get_currency_defaults_to_fcfa` : Staff → 200, `{"code":"XOF","label":"FCFA","decimals":0}`, 12 coupures, première `"10000"`.
  - `admin_sets_currency_and_it_is_audited` : PUT GNF (préréglage) → 200 ; GET renvoie GNF ; `ctx.audit_actions()` contient `settings.currency`.
  - `put_currency_requires_admin` : Superuser → 403, Staff → 403.
  - `put_currency_rejects_bad_denominations` : coupures `["500","1000"]`, `["1000","1000"]`, `["0"]`, `["0.5"]` avec `decimals: 0`, `[]`, code `"gn"`, libellé `"  "`, `decimals: 5` → 400 chacun ; GET toujours FCFA.
  - `snapshot_includes_currency` (dans `tests/sync_snapshot.rs`) : après PUT GNF, l'instantané porte `currency.code == "GNF"` et son ETag a changé.
- [ ] **Step 2: Run** `cargo test --test currency` → FAIL (404).
- [ ] **Step 3: Implement** migration, repo, service, handler `#[utoipa::path]`, routes, `openapi.rs`, champ du snapshot ; `cargo run --bin openapi > openapi.json`.
- [ ] **Step 4: Run** `cargo test --test currency --test sync_snapshot --test openapi` → PASS ; `cargo test` → PASS ; `cargo clippy --all-targets -- -D warnings` → OK.
- [ ] **Step 5: Commit** `feat(settings): configurable installation currency`.

### Task 2: Devise figée sur factures/avoirs, commissions à la décimale

**Files:**
- Modify: `backend/src/services/report_service.rs` (exports ventes/stock), `backend/src/services/invoice_service.rs`, `backend/src/repositories/invoice_repo.rs`, `backend/src/dto/invoice.rs`, `backend/src/services/credit_note_service.rs`, `backend/src/repositories/credit_note_repo.rs`, `backend/src/dto/credit_note.rs`, `backend/src/services/commission_service.rs`, `backend/openapi.json`
- Test: `backend/tests/invoices.rs`, `backend/tests/sale_returns.rs` (ou fichier des avoirs existant), `backend/tests/commissions.rs`, tests unitaires de `commission_service`

**Interfaces:**
- Consumes: `settings_repo::currency` (Task 1).
- Produces: `InvoiceResponse.currency_code`, `.currency_label` ; idem `CreditNoteResponse` ; notes PDF `"Montants en {currency_label}. TVA non applicable."` (avoir : même début, suite du texte actuel inchangée) ; exports PDF ventes/stock : note `"Montants en {label}."` (devise courante) ; `commission_service::payable_amount(due: Decimal, decimals: u32) -> Decimal` = `due.trunc_with_scale(decimals)` si `due > 0`, sinon 0.

- [ ] **Step 1: Failing tests** :
  - `invoice_pdf_keeps_issue_currency` : facture émise (FCFA), PUT devise GNF, nouvelle facture → réponses `currency_label` `FCFA` puis `GNF` ; `invoice_service::document` de la première contient la note `Montants en FCFA.`, de la seconde `Montants en GNF.`
  - `credit_note_freezes_currency` : même scénario pour un avoir.
  - `sales_export_mentions_currency` (`tests/exports.rs`) : devise GNF → le `Table` du rapport de ventes porte la note `Montants en GNF.`
  - unitaire `payable_amount_truncates_to_currency_decimals` : `payable_amount(dec!(10.5789), 2) == dec!(10.57)`, `payable_amount(dec!(10.5789), 0) == dec!(10)`, `payable_amount(dec!(-3), 2) == 0`.
  - `commission_payout_in_usd_pays_cents` (`tests/commissions.rs`) : devise USD, due 10,57… → `amount_payable == "10.57"`, versement accepté (contrainte relâchée).
- [ ] **Step 2: Run** `cargo test --test invoices --test commissions` et `cargo test payable_amount --lib` → FAIL.
- [ ] **Step 3: Implement** : lecture de la devise dans la transaction d'émission, colonnes insérées, notes PDF depuis la réponse ; `payable_amount` avec les décimales lues par le service.
- [ ] **Step 4: Run** les mêmes commandes → PASS ; `cargo test` → PASS ; `openapi.json` régénéré.
- [ ] **Step 5: Commit** `feat(settings): freeze currency on invoices and credit notes, commissions to the minor unit`.

### Task 3: Devise côté client (store, saisie, ticket, billetage)

**Files:**
- Create: `frontend/src/stores/currency.ts`, `frontend/src/stores/currency.test.ts`
- Modify: `frontend/src/api/types.ts`, `frontend/src/api/queries.ts`, `frontend/src/lib/money.ts`, `frontend/src/lib/money.test.ts`, `frontend/src/features/pos/Receipt.tsx`, `frontend/src/features/cash/summary.ts`, `frontend/src/features/cash/CloseForm.tsx`, `frontend/src/pages/CashSessionPage.tsx` (rapport de clôture : « Montants en {label} »), `frontend/src/features/offline/sync.ts` (ou l'endroit qui enregistre l'instantané), `frontend/src/components/Layout.tsx` (montage du hook)

**Interfaces:**
- Consumes: `GET /settings/currency`, `SyncSnapshot.currency` (Task 1).
- Produces:
  - `type Currency = { code: string; label: string; decimals: number; denominations: string[] }` dans `api/types.ts` ;
  - `useCurrency` : store Zustand persistant (`localStorage`, clé `gstock27-currency`), état initial = valeur initiale des Global Constraints, action `setCurrency(c: Currency)` ;
  - `useCurrencySync()` (dans `queries.ts`, monté dans `Layout`) : `GET /settings/currency` → `setCurrency` ; l'enregistrement de l'instantané appelle aussi `setCurrency(snapshot.currency)` ;
  - `parseAmountInput(v: string, decimals = useCurrency.getState().decimals): string | null` refuse plus de `decimals` décimales ;
  - `DENOMINATIONS` supprimé ; `CloseForm` lit `useCurrency((s) => s.denominations)` ; ticket : « Montants en {label}. Merci de votre visite. » ; rapport de clôture : « Montants en {label}. »

- [ ] **Step 1: Failing tests** :
  - `parse_amount_input_respects_currency_decimals` (`lib/money.test.ts`) : `parseAmountInput('1 500,5', 0) === null`, `parseAmountInput('1 500', 0) === '1500'`, `parseAmountInput('12,34', 2) === '12.34'`, `parseAmountInput('12,345', 2) === null`.
  - `snapshot_updates_currency_store` (`stores/currency.test.ts` ou test existant de l'enregistrement d'instantané) : instantané avec `currency.code = 'GNF'` enregistré → `useCurrency.getState().code === 'GNF'`.
  - `close_form_uses_configured_denominations` : store USD → les champs du billetage affichent `100` … `0,01`.
  - `receipt_shows_currency_label` : store GNF → « Montants en GNF. »
- [ ] **Step 2: Run** `npx vitest run src/lib/money.test.ts src/stores/currency.test.ts src/features/cash src/features/pos` → FAIL.
- [ ] **Step 3: Implement** ; vérifier que les appels existants de `parseAmountInput` (15 fichiers) compilent sans changement (paramètre par défaut).
- [ ] **Step 4: Run** `npm test` → PASS ; `npm run lint` → OK.
- [ ] **Step 5: Commit** `feat(ui): currency from settings on receipts, cash count and amount input`.

### Task 4: Écran « Devise » de l'Administration, documentation

**Files:**
- Create: `frontend/src/features/admin/CurrencyForm.tsx`, `frontend/src/features/admin/currency.ts`, `frontend/src/features/admin/currency.test.ts`
- Modify: `frontend/src/pages/AdminPage.tsx` (onglet `?tab=currency`), `frontend/src/api/queries.ts` (`useSetCurrency`), `CLAUDE.md`, `frontend/CLAUDE.md`

**Interfaces:**
- Consumes: `PUT /settings/currency`, `useCurrency` (Task 3).
- Produces: `CURRENCY_PRESETS: Record<'GNF' | 'XOF' | 'USD' | 'EUR', Currency>` (valeurs des Global Constraints) ; `currencyPayload(form): { value: Currency } | { error: string }` (mêmes règles que le serveur, coupures saisies une par ligne, « , » ou « . » décimal).

- [ ] **Step 1: Failing tests** `currency.test.ts` : `currency_payload_validates_like_server` (cas invalides de `put_currency_rejects_bad_denominations` → `error`, préréglage GNF → `value` identique) ; `presets_match_spec` (GNF 0 décimale, 12 coupures, première `20000`).
- [ ] **Step 2: Run** `npx vitest run src/features/admin/currency.test.ts` → FAIL.
- [ ] **Step 3: Implement** l'onglet : devise actuelle, boutons de préréglage, champs code/libellé/décimales/coupures, avertissement « Aucun montant n'est converti : seuls l'affichage et les nouveaux documents changent. », confirmation en deux temps, succès → `setCurrency`. Docs : `CLAUDE.md` (ligne Factures/Avoirs : devise figée ; nouvelle mention Devise : `currency_settings`, `GET`/`PUT /settings/currency`, snapshot, commissions à la décimale) ; `frontend/CLAUDE.md` (store `currency`, `parseAmountInput` aux décimales, onglet Devise).
- [ ] **Step 4: Run** contrôles complets : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run lint`, `npm test`, `npm run build` → tous OK.
- [ ] **Step 5: Commit** `feat(admin): currency settings tab`.
