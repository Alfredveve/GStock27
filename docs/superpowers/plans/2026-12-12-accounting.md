# Comptabilité SYSCOHADA — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** produire, sans ressaisie, une comptabilité en partie double SYSCOHADA (journaux, grand livre, balance, clôture mensuelle figée, exports) à partir des opérations déjà enregistrées.

**Architecture :** calcul à la lecture (`accounting_service` lit les tables métier en lecture seule et construit les écritures d'un mois), puis clôture mensuelle qui recopie les écritures numérotées dans des tables immuables. Aucun service métier existant n'est modifié. Plan de comptes et affectations paramétrables (Admin), résolus au calcul et figés à la clôture.

**Tech Stack :** Rust (axum, sqlx 0.9, rust_decimal, utoipa, chrono), PostgreSQL 18, React 19 + TanStack Query, `export_service` (xlsx/pdf).

**Spec :** `docs/superpowers/specs/2026-12-12-accounting-design.md`

## Global Constraints

- Montants dans la **devise configurée** de l'installation (`settings_repo::currency`) ; la spec dit « FCFA » parce qu'elle précède la devise configurable. Aucune conversion, aucun arrondi : `Decimal` exact de la source à l'export ; notes d'export « Montants en {libellé}. » via `export_service::amounts_note`.
- Droits : **Admin uniquement** (`auth.require_role(&[Role::Admin])`) sur toutes les routes `/accounting/*`.
- **Aucune modification** des services métier existants ni de leurs tables. Une seule nouvelle migration : `backend/migrations/0024_accounting.sql`.
- Date comptable = horodatage serveur (`created_at`, `cancelled_at`, `closed_at`) converti dans `AppState.business_tz` ; mois = mois civil de ce fuseau (`commission_repo::month_bounds`, `commission_service::parse_month`).
- Journaux : `VE`, `AC`, `CA`, `BQ`, `OD`. Numéro à la clôture : `{journal}-{année}-{seq:06}`, séquence continue par journal et par année civile, ordre chronologique.
- Tiers : 411 / 401 + auxiliaire = `customers.code` / `suppliers.code` ; vente sans client : auxiliaire `COMPTOIR`.
- Chaque ligne porte le code du dépôt. Numéros de comptes : `^[0-9]{2,12}$`.
- Une écriture a ≥ 2 lignes, Σ débit = Σ crédit, chaque ligne a exactement un montant > 0 (lignes à 0 omises, écriture vide omise).
- Conventions du dépôt : routes → handlers → services → repositories ; SQL en `&'static str` ; `AppJson` / `AppQuery` ; `#[utoipa::path]` + entrée `paths(..)` + `openapi.json` régénéré ; paramètres de chemin `{period}`, `{account_number}` ; audit dans la transaction.
- CSV : séparateur `;`, UTF-8 avec BOM, montants `1234.5` (point, normalisés), une ligne par ligne d'écriture, colonnes `journal;numero;date;compte;auxiliaire;libelle;piece;debit;credit;depot`.

## Review Focus

1. **Écritures déséquilibrées sur données réelles anciennes** (fonds de caisse antérieurs à la trésorerie, ventes à consigne, retours partiels) : le brouillard ne doit jamais renvoyer une écriture déséquilibrée, et la clôture doit refuser (409) plutôt que figer. Test : `close_refuses_unbalanced_draft` (Task 5, via l'unité `check_balanced`).
2. **Concordance des tiers et de la trésorerie** : solde 411/401 par auxiliaire = `customers.balance` / `suppliers.balance`, solde 5712/5211 = `treasury_accounts.balance`, 5711 du dépôt = 0 quand toutes les sessions sont closes. Test : `balances_match_operational_ledgers` (Task 4).
3. **Écart de clôture de caisse** : un manquant passe en 6588 et l'excédent n'est jamais comptabilisé mais apparaît dans les points à vérifier. Tests : `cash_close_shortage_and_surplus` (Task 4), `checks_list_surplus_and_suspense` (Task 6).
4. **Clôture hors ordre ou rejouée** : mois en cours, mois dont le précédent n'est pas clos, double clôture → refus ; une opération créée après la clôture ne modifie jamais le mois clos. Test : `close_rules_and_frozen_period` (Task 5).
5. **Affectation changée après clôture** : un mois clos garde ses comptes et libellés figés, le mois ouvert prend la nouvelle affectation. Test : `mapping_change_spares_closed_period` (Task 5).

---

## Fichiers

Backend (créés) :
- `backend/migrations/0024_accounting.sql` — plan de comptes, affectations, périodes, écritures figées.
- `backend/src/models/accounting.rs` — `Journal`, `AccountRole`, `DraftEntry`, `DraftLine`, lignes de lecture.
- `backend/src/dto/accounting.rs` — requêtes/réponses (`ToSchema`, `IntoParams`).
- `backend/src/repositories/accounting_repo.rs` — plan de comptes, affectations, lectures des sources, périodes, écritures figées.
- `backend/src/services/accounting_chart.rs` — `Chart` : résolution rôle → compte.
- `backend/src/services/accounting_service.rs` — construction du brouillard d'un mois (toutes les sources).
- `backend/src/services/accounting_close_service.rs` — périodes, clôture, lecture journal (figé ou brouillard), grand livre, balance, points à vérifier.
- `backend/src/services/accounting_export_service.rs` — CSV / xlsx / pdf.
- `backend/src/handlers/accounting.rs` — handlers.
- `backend/tests/accounting_settings.rs`, `accounting_sales.rs`, `accounting_purchases.rs`, `accounting_treasury.rs`, `accounting_close.rs`, `accounting_reports.rs`, `tests/accounting_common/mod.rs` (aides partagées).

Backend (modifiés) : `src/models/mod.rs`, `src/dto/mod.rs`, `src/repositories/mod.rs`, `src/services/mod.rs`, `src/handlers/mod.rs`, `src/routes/mod.rs`, `src/openapi.rs`, `openapi.json`, `stackhawk.yml`, `CLAUDE.md`.

Frontend (créés) : `frontend/src/features/accounting/` (`accounting.ts` + test, `JournalTab.tsx`, `LedgerTab.tsx`, `BalanceTab.tsx`, `PeriodsTab.tsx`, `SettingsTab.tsx`), `frontend/src/pages/AccountingPage.tsx` + test. Modifiés : `api/types.ts`, `api/queries.ts`, `App.tsx`, `components/Layout.tsx`, `frontend/CLAUDE.md`.

---

### Task 1 : Plan de comptes et affectations

**Files :**
- Create : `backend/migrations/0024_accounting.sql`, `backend/src/models/accounting.rs`, `backend/src/dto/accounting.rs`, `backend/src/repositories/accounting_repo.rs`, `backend/src/services/accounting_chart.rs`, `backend/src/handlers/accounting.rs`
- Modify : les `mod.rs`, `routes/mod.rs`, `openapi.rs`, `openapi.json`
- Test : `backend/tests/accounting_settings.rs`

**Interfaces :**
- Produces :
  - Migration : `accounting_accounts(number TEXT PK CHECK (number ~ '^[0-9]{2,12}$'), label TEXT NOT NULL CHECK (btrim(label) <> '' AND length(label) <= 120), is_active BOOLEAN NOT NULL DEFAULT true, created_at, updated_at + trigger set_updated_at)` ; `accounting_mappings(role TEXT NOT NULL, key_id UUID, account_number TEXT NOT NULL REFERENCES accounting_accounts(number) ON DELETE RESTRICT, updated_at, UNIQUE NULLS NOT DISTINCT (role, key_id))`. Les tables de clôture (Task 5) vont dans la **même** migration, écrite entièrement dans cette tâche (`accounting_periods`, `journal_entries`, `journal_lines`, trigger `forbid_journal_change()` sur UPDATE/DELETE, sur le modèle de `forbid_invoice_change`).
  - Plan initial (numéro → intitulé) : 31 Marchandises · 401 Fournisseurs, dettes en compte · 411 Clients · 4194 Clients, dettes pour emballages et matériels consignés · 471 Comptes d'attente · 4718 Comptes d'attente, remboursements hors caisse · 5851 Virements de fonds, mobile money · 5852 Virements de fonds, carte bancaire · 5853 Virements de fonds, virement bancaire · 601 Achats de marchandises · 6031 Variations des stocks de marchandises · 6042 Matières combustibles · 6047 Fournitures de bureau · 605 Autres achats (eau, électricité) · 6181 Voyages et déplacements · 6222 Locations de bâtiments · 624 Entretien, réparations et maintenance · 641 Impôts et taxes directs · 658 Charges diverses · 6588 Autres charges diverses, manquants de caisse · 661 Rémunérations directes versées au personnel · 6612 Commissions · 701 Ventes de marchandises · 706 Services vendus.
  - `models::accounting::AccountRole` (serde `snake_case`, `ToSchema`) : `SalesGoods`(701) `SalesServices`(706) `Purchases`(601) `StockVariation`(6031) `Stock`(31) `Customers`(411) `Suppliers`(401) `ContainerDeposits`(4194) `MobileMoney`(5851) `Card`(5852) `BankTransfer`(5853) `OtherRefunds`(4718) `CashShortage`(6588) `Commissions`(6612) `Suspense`(471) — sans clé ; `CashRegister` (clé = dépôt, défaut `5711{rang:02}`, intitulé « Caisse {code} »), `Treasury` (clé = `treasury_accounts.id` ; coffre `5712{rang dépôt:02}` « Coffre {code} », banque `5211{rang banque:02}` « Banque {nom} »), `ExpenseCategory` (clé = catégorie ; par nom : Loyer 6222, Salaires 661, Carburant 6042, Électricité / eau 605, Transport 6181, Entretien 624, Fournitures 6047, Taxes 641, Divers 658, autre nom → 658). Rang = `ROW_NUMBER() OVER (ORDER BY created_at, id)` sur tous les dépôts (resp. tous les comptes `bank`), actifs ou non.
  - `services::accounting_chart::Chart` : `Chart::load(conn: &mut PgConnection) -> AppResult<Chart>` ; `fn account(&self, role: AccountRole, key: Option<Uuid>) -> AccountRef` où `AccountRef { number: String, label: String }` (affectation explicite sinon défaut ; intitulé = plan de comptes si le numéro y est, sinon intitulé dérivé) ; `fn depot_code(&self, depot_id: Uuid) -> String`.
  - Routes : `GET /accounting/accounts` → `Vec<AccountView{number,label,is_active,used:bool}>` ; `POST /accounting/accounts {number,label}` → 201 (409 si existe) ; `PATCH /accounting/accounts/{account_number} {label?, is_active?}` (désactivation refusée 409 si une affectation explicite le vise) ; `DELETE /accounting/accounts/{account_number}` → 204, 409 si utilisé (affectation ou `journal_lines`) ; `GET /accounting/mappings` → `Vec<MappingView{role,key_id,key_label,account_number,account_label,is_default}>` (une ligne par rôle sans clé, par dépôt, compte de trésorerie et catégorie de dépense) ; `PUT /accounting/mappings {role,key_id?,account_number?}` (`account_number` absent/null = retour au défaut ; compte existant et actif sinon 400 ; clé requise et existante pour les rôles à clé, interdite sinon). Écritures auditées `accounting.account` / `accounting.mapping` (`entity_type` `accounting`).

- [ ] **Step 1 : tests en échec** dans `tests/accounting_settings.rs` (`#[sqlx::test]`, `Ctx`) :
  - `chart_is_seeded_and_admin_only` : Admin `GET /accounting/accounts` contient `{"number":"701","label":"Ventes de marchandises","is_active":true}` ; Superuser et Staff → 403.
  - `mappings_default_per_depot_bank_and_category` : dépôts D1 puis D2 créés, compte bancaire « BICIGUI » créé (`POST /treasury/accounts`) → `GET /accounting/mappings` contient `cash_register`/D1 `571101` « Caisse D1 », `cash_register`/D2 `571102`, `treasury`/coffre D2 `571202` « Coffre D2 », `treasury`/BICIGUI `521101` « Banque BICIGUI », `expense_category`/Loyer `6222`, `customers` `411`, tous `is_default: true`.
  - `mapping_override_and_reset` : `POST /accounting/accounts {"number":"571","label":"Caisse"}` puis `PUT /accounting/mappings {"role":"cash_register","key_id":D1,"account_number":"571"}` → la ligne D1 vaut `571`, `is_default:false` ; compte inconnu `"999"` → 400 ; `key_id` absent pour `cash_register` → 400 ; `PUT` avec `account_number: null` → retour `571101` ; `DELETE /accounting/accounts/571` pendant l'affectation → 409, après remise au défaut → 204 ; `c.audit_actions()` contient `accounting.mapping` et `accounting.account`.
  - `account_number_validation` : `POST` numéro `"7A1"` → 400, libellé vide → 400, `PATCH /accounting/accounts/701 {"is_active":false}` → 200.
- [ ] **Step 2 :** `cd backend && cargo test --test accounting_settings` → échec (404 / compilation).
- [ ] **Step 3 :** implémenter migration, modèles, DTO, `accounting_repo` (comptes, affectations, rangs) et, dans `accounting_chart.rs`, `Chart` plus les fonctions de paramétrage appelées par les handlers (`list_accounts`, `create_account`, `update_account`, `delete_account`, `list_mappings`, `set_mapping`). Handlers + `#[utoipa::path]`, routes, `openapi.rs`, puis `cargo run --bin openapi > openapi.json`.
- [ ] **Step 4 :** `cargo test --test accounting_settings --test openapi` → PASS ; `cargo clippy --all-targets -- -D warnings` propre.
- [ ] **Step 5 :** commit `feat(accounting): chart of accounts and mappings`.

### Task 2 : Brouillard — ventes, paiements, annulations, retours

**Files :**
- Create : `backend/src/services/accounting_service.rs`, `backend/tests/accounting_common/mod.rs`, `backend/tests/accounting_sales.rs`
- Modify : `accounting_repo.rs` (lectures sources), `models/accounting.rs`, `dto/accounting.rs`, `handlers/accounting.rs`, routes, openapi

**Interfaces :**
- Consumes : `Chart` (Task 1).
- Produces :
  - `models::accounting::Journal` (`Ve|Ac|Ca|Bq|Od`, serde `"VE"`…) ; `DraftLine { account: String, account_label: String, auxiliary: Option<String>, label: String, debit: Decimal, credit: Decimal }` ; `DraftEntry { journal: Journal, at: DateTime<Utc>, date: NaiveDate, depot_id: Uuid, depot_code: String, piece: String, label: String, source_type: String, source_id: String, lines: Vec<DraftLine> }`.
  - `accounting_service::draft(conn: &mut PgConnection, tz: &str, first: NaiveDate) -> AppResult<Vec<DraftEntry>>` : toutes les écritures du mois `[first, first + 1 mois[`, triées par `(at, journal, source_type, source_id)`, lignes nulles omises, écritures vides omises. Chaque source = une fonction `fn sales_entries(..)`, etc., qui pousse dans le vecteur ; un `EntryBuilder` interne (`debit(acc, aux, amount)`, `credit(..)`, `build() -> Option<DraftEntry>`).
  - `GET /accounting/journal?period=AAAA-MM&journal&depot_id` → `JournalView { period, provisional: bool, currency_label, entries: Vec<EntryView{journal, number: Option<String>, date, piece, label, source_type, source_id, depot_code, debit_total, credit_total, lines: Vec<LineView{account, account_label, auxiliary, label, debit, credit}>}> }`. Dans cette tâche, toujours `provisional: true`, `number: null` (la lecture figée arrive en Task 5). `period` absent = mois courant ; mois futur → 400.
  - `source_type` : `sale`, `sale_payment`, `sale_cancel`, `sale_payment_cancel`, `sale_return`, `sale_return_refund`.
  - Aide de test `accounting_common::entry_lines(journal: &Value, source_type: &str, source_id: &str) -> Vec<(String, Option<String>, String, String)>` (compte, auxiliaire, débit, crédit, triés) et `accounting_common::shop(c, admin) -> Shop { depot, soda_pk (produit 650), wash_pk (service « Lavage » 1000), customer (code C1, plafond 100000) }` (fond de coffre, session de caisse ouverte).

Règles (spec, tableau « Écritures par opération ») :
- Vente (à `sales.created_at`, VE, pièce = n° de facture si `invoices.sale_id` existe, sinon n° de vente ; libellé « Vente {n°} {tiers} », + « (hors ligne {client_created_at local}) » si `is_offline`) : D tiers `total + deposit_total` ; C 701 / C 706 = Σ `line_total` des lignes par `products.kind` ; C 4194 `deposit_total`.
- Paiements (même date, `sale_payment`, journal CA si espèces nettes > 0 sinon OD) : D caisse du dépôt Σ`cash` − `change_due` ; D 5851/5852/5853 par moyen ; C tiers Σ. Les paiements `credit` ne produisent rien.
- Annulation (`cancelled_at`, mêmes journaux) : écritures `sale_cancel` / `sale_payment_cancel` = contre-passation exacte (débits ↔ crédits) des deux écritures de la vente, libellé « Annulation {n°} ».
- Retour (`sale_returns.created_at`, VE, pièce = n° d'avoir (`credit_notes.sale_return_id`) sinon n° de retour) : D 701/706 par `sale_return_lines.refund_amount` selon la nature ; C tiers `refund_total`. Remboursement `sale_return_refund` : `cash` → CA D tiers / C caisse ; `other` → OD D tiers / C 4718 ; `credit` → rien.

- [ ] **Step 1 : tests en échec** (`tests/accounting_sales.rs`, mois courant) :
  - `cash_sale_with_change` : vente anonyme 2 × soda (1300), espèces 1500 → `entry_lines(.., "sale", id)` = `[("411",Some("COMPTOIR"),"1300","0"),("701",None,"0","1300")]` ; `sale_payment` = `[("411",Some("COMPTOIR"),"0","1300"),("571101",None,"1300","0")]`, journal `"CA"`.
  - `mixed_sale_goods_service_credit_mobile` : client C1, 1 soda + 1 lavage (1650), paiements `mobile_money` 1000 + `credit` 650 → vente `[("411",Some("C1"),"1650","0"),("701",None,"0","650"),("706",None,"0","1000")]` ; paiement journal `"OD"` `[("411",Some("C1"),"0","1000"),("5851",None,"1000","0")]`.
  - `cancelled_sale_reverses_at_cancel_date` : vente espèces 650 puis annulation → `sale_cancel` = `[("411",Some("COMPTOIR"),"0","650"),("701",None,"650","0")]`, `sale_payment_cancel` = `[("411",Some("COMPTOIR"),"650","0"),("571101",None,"0","650")]` ; Σ des quatre écritures sur chaque compte = 0.
  - `return_cash_and_other` : vente C1 2 sodas espèces ; retour 1 soda `cash` → `sale_return` `[("411",Some("C1"),"0","650"),("701",None,"650","0")]`, `sale_return_refund` `[("411",Some("C1"),"650","0"),("571101",None,"0","650")]` ; second retour 1 soda `other` → refund `[("411",Some("C1"),"650","0"),("4718",None,"0","650")]`.
  - `every_entry_balanced_and_admin_only` : toutes les écritures du journal ont `debit_total == credit_total` ; Superuser → 403 ; `period=2099-01` → 400.
- [ ] **Step 2 :** `cargo test --test accounting_sales` → échec.
- [ ] **Step 3 :** lectures sources dans `accounting_repo` (une requête par source, bornes UTC du mois, jointures pour codes dépôt/tiers, nature produit, facture/avoir), `accounting_service::draft`, handler `journal`.
- [ ] **Step 4 :** `cargo test --test accounting_sales --test accounting_settings --test openapi` → PASS.
- [ ] **Step 5 :** commit `feat(accounting): draft entries for sales, payments, cancellations and returns`.

### Task 3 : Brouillard — achats, règlements, consignes, commissions

**Files :** Modify `accounting_service.rs`, `accounting_repo.rs` ; Test `backend/tests/accounting_purchases.rs`

**Interfaces :**
- Consumes : `draft`, `EntryBuilder`, `Chart`, aides `accounting_common` (Task 2).
- Produces : sources `purchase`, `supplier_payment`, `customer_payment`, `deposit_refund`, `commission_payout`.

Règles :
- Achat (`purchases.created_at`, AC, pièce = n° d'achat, libellé « Achat {n°} {fournisseur} {supplier_reference} ») : D 601 `total` ; C 401 auxiliaire fournisseur.
- Règlement fournisseur (`supplier_ledger` `entry_type='payment'`, montant = −`amount`, CA si `cash` sinon OD, pièce = n° d'achat si `reference_type='purchase'` sinon `RGF-{id}`) : D 401 aux ; C caisse du dépôt (`cash`) ou 5851/5852/5853.
- Règlement client (`customer_ledger` `entry_type='payment'`, pièce `RGC-{id}`, libellé avec `reference_id` s'il existe) : D caisse ou compte du moyen ; C 411 aux.
- Remboursement de consigne (`cash_movements` `movement_type='deposit_refund'`, montant = −`amount`, CA, pièce `CONS-{id}`) : D 4194 ; C caisse du dépôt.
- Commission (`commission_payouts.created_at`, CA, pièce `COM-{AAAA-MM}-{code vendeur = username}`) : D 6612 ; C caisse du dépôt.

- [ ] **Step 1 : tests en échec** (`tests/accounting_purchases.rs`) :
  - `purchase_with_cash_and_mobile_payment` : achat fournisseur F1 10 × 400 = 4000, paiements `cash` 1000 + `mobile_money` 500 → `purchase` `[("401",Some("F1"),"0","4000"),("601",None,"4000","0")]` ; deux `supplier_payment` : `[("401",Some("F1"),"1000","0"),("571101",None,"0","1000")]` (CA) et `[("401",Some("F1"),"500","0"),("5851",None,"0","500")]` (OD).
  - `customer_payment_cash` : vente crédit C1 650 puis règlement espèces 400 → `customer_payment` `[("411",Some("C1"),"0","400"),("571101",None,"400","0")]`.
  - `deposit_refund_entry` : emballage « Casier » consigne 3000 ; `deposit_refund` de 2 casiers → `[("4194",None,"6000","0"),("571101",None,"0","6000")]`.
  - `commission_payout_entry` : reprendre le scénario `last_month_activity` (copie locale dans le test) puis versement de 60 → écriture `commission_payout` `[("571101",None,"0","60"),("6612",None,"60","0")]` dans le journal du mois **courant** (date du versement).
- [ ] **Step 2 :** `cargo test --test accounting_purchases` → échec.
- [ ] **Step 3 :** sources dans `accounting_repo` + fonctions dans `accounting_service`.
- [ ] **Step 4 :** `cargo test --test accounting_purchases --test accounting_sales` → PASS.
- [ ] **Step 5 :** commit `feat(accounting): purchases, settlements, deposit refunds and commissions`.

### Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock

**Files :** Modify `accounting_service.rs`, `accounting_repo.rs` ; Test `backend/tests/accounting_treasury.rs`

**Interfaces :**
- Consumes : Task 2–3.
- Produces : sources `treasury` (une écriture par `treasury_movements` hors `transfer_*` et hors `expense*`), `cash_shortage`, `treasury_transfer`, `expense`, `expense_cancel`, `stock_variation`.

Règles (les montants de trésorerie sont signés : `+` entrée sur le compte de trésorerie) :
- `session_open` (montant < 0) et `cash_in` : CA, D caisse du dépôt du coffre ; C coffre `|amount|`. `session_close` et `cash_out` (> 0) : CA, D coffre ; C caisse. Pièce = `CS-{8 premiers caractères de reference_id}` si `reference_type='cash_session'`, sinon `TR-{id}`.
- Manquant (`cash_sessions` `status='closed'`, `difference < 0`, à `closed_at`, CA, pièce `CS-…`) : D 6588 ; C caisse `−difference`. Excédent : aucune écriture.
- `transfer_out`/`transfer_in` de même `transfer_id` : **une** écriture BQ à la date de la jambe `transfer_in`, D compte reçu ; C compte versé ; pièce `VIR-{8 premiers caractères de transfer_id}`.
- `bank_in` / `bank_out` / `adjustment` : journal BQ pour une banque, CA pour un coffre ; montant > 0 → D trésorerie / C 471, < 0 → D 471 / C trésorerie ; libellé = `reason`.
- Dépense (`expenses.created_at`, CA si payée par un coffre, BQ par une banque, pièce = n° de dépense, libellé « {catégorie} — {payee} — {reason} ») : D compte de la catégorie ; C trésorerie payeuse. Annulation (`cancelled_at`) : contre-passation `expense_cancel`. (Les mouvements `expense`/`expense_reversal` de trésorerie ne sont pas relus.)
- Variation de stock (OD, une écriture par dépôt avec Σ `stock_movements.value_delta` ≠ 0 sur le mois, date = dernier jour du mois, `at` = fin de mois − 1 µs, pièce `STK-{AAAA-MM}-{code}`) : Σ > 0 → D 31 / C 6031 ; Σ < 0 → D 6031 / C 31.

- [ ] **Step 1 : tests en échec** (`tests/accounting_treasury.rs`) :
  - `cash_session_open_close` : coffre D1 alimenté 50000 (`fund_safe`, donc `treasury` adjustment `[("471",None,"0","50000"),("571201",None,"50000","0")]`), session ouverte fond 10000 → `[("571101",None,"10000","0"),("571201",None,"0","10000")]` ; vente espèces 650 ; clôture comptée 10650 → `[("571101",None,"0","10650"),("571201",None,"10650","0")]` ; solde du compte 571101 sur le mois (Σ débits − Σ crédits de toutes les écritures) = `0`.
  - `cash_close_shortage_and_surplus` : session A fond 0, vente 650, comptée 600 → `cash_shortage` `[("571101",None,"0","50"),("6588",None,"50","0")]` et clôture reverse 600 ; session B (autre vendeur) vente 650, comptée 700 → aucune écriture `cash_shortage` pour B, reversement 650.
  - `bank_transfer_and_expense` : banque BICIGUI ; versement coffre → banque 20000 → une seule écriture `treasury_transfer` BQ `[("521101",None,"20000","0"),("571201",None,"0","20000")]` ; dépense « Loyer » 5000 payée par la banque → BQ `[("521101",None,"0","5000"),("6222",None,"5000","0")]` ; annulation → `expense_cancel` inverse.
  - `stock_variation_per_depot` : ajustement d'entrée 10 sodas à 400 puis vente 2 sodas → `stock_variation` `[("31",None,"3200","0"),("6031",None,"0","3200")]`, pièce `STK-{mois}-D1`.
  - `balances_match_operational_ledgers` : scénario combiné (ventes espèces/crédit/mobile, règlement client, achat partiellement payé, retour, dépense, versement banque, session close) → pour chaque client et fournisseur, solde 411/401 de l'auxiliaire = `customers.balance` / `suppliers.balance` ; solde 571201 et 521101 = `treasury_accounts.balance` (le coffre est alimenté **uniquement** via `fund_safe`, déjà dans le mois) ; solde 571101 = 0 ; Σ débits = Σ crédits du mois.
- [ ] **Step 2 :** `cargo test --test accounting_treasury` → échec.
- [ ] **Step 3 :** sources + fonctions.
- [ ] **Step 4 :** `cargo test --test accounting_treasury --test accounting_purchases --test accounting_sales` → PASS.
- [ ] **Step 5 :** commit `feat(accounting): treasury, expenses and monthly stock variation`.

### Task 5 : Périodes et clôture

**Files :** Create `backend/src/services/accounting_close_service.rs`, `backend/tests/accounting_close.rs` ; Modify `accounting_repo.rs`, handlers, routes, openapi

**Interfaces :**
- Consumes : `draft`, `Chart` (Tasks 1–4), tables `accounting_periods(period DATE PK CHECK (extract(day FROM period)=1), closed_at, closed_by → users, entry_count INT, debit_total NUMERIC)`, `journal_entries(id UUID PK, period DATE REFERENCES accounting_periods, journal TEXT, year INT, seq INT, number TEXT UNIQUE, entry_date DATE, posted_at TIMESTAMPTZ, depot_id UUID, depot_code TEXT, piece TEXT, label TEXT, source_type TEXT, source_id TEXT, UNIQUE (journal, year, seq))`, `journal_lines(entry_id → journal_entries, line_no INT, account_number TEXT, account_label TEXT, auxiliary TEXT, label TEXT, debit NUMERIC CHECK ≥ 0, credit NUMERIC CHECK ≥ 0, CHECK ((debit > 0) <> (credit > 0)), PK (entry_id, line_no))` (créées en Task 1).
- Produces :
  - `accounting_close_service::check_balanced(entries: &[DraftEntry]) -> AppResult<()>` : chaque écriture ≥ 2 lignes et Σ D = Σ C, sinon `AppError::Conflict("écriture déséquilibrée : {source_type} {source_id}")`.
  - `accounting_close_service::entries(conn, tz, first) -> AppResult<(bool /*provisional*/, Vec<EntryView>)>` : lit `journal_entries`/`journal_lines` si le mois est clos, sinon `draft` + `Chart`. `GET /accounting/journal` passe par elle.
  - `GET /accounting/periods` → `Vec<PeriodView{period:"AAAA-MM", status:"open"|"closed", closed_at, closed_by_name, entry_count}>` du mois de la première opération (MIN des `created_at` de `sales`, `purchases`, `treasury_movements`, `cash_movements`, `stock_movements`, `customer_ledger`, `supplier_ledger`, `expenses`, `commission_payouts` ; aucune → mois courant) au mois courant, du plus récent au plus ancien.
  - `POST /accounting/periods/{period}/close` → 201 `PeriodView`. Dans une transaction : `pg_advisory_xact_lock(hashtext('accounting.close'))` ; refus 400 si mois courant ou futur, 409 si déjà clos, 409 si le mois précédent existe dans la liste et n'est pas clos ; `draft` → `check_balanced` → numérotation par journal (`seq` = max(seq) de l'année + rang chronologique) → insertion `accounting_periods`, `journal_entries`, `journal_lines` (comptes et intitulés recopiés) → tout numéro de compte absent de `accounting_accounts` y est inséré avec son intitulé dérivé → audit `accounting.close` (`entity_type` `accounting_period`, `entity_id` = `AAAA-MM`, nouvel état `{entry_count, debit_total}`).
  - Aide de test `accounting_common::shift_to_previous_month(db)` : décale de −1 mois `created_at`, `opened_at`, `closed_at`, `cancelled_at` de toutes les tables sources (ne touche pas `invoices`/`credit_notes`, immuables : les scénarios de clôture n'en émettent pas).

- [ ] **Step 1 : tests en échec** (`tests/accounting_close.rs`) :
  - `close_numbers_and_freezes` : vente espèces + achat + session close ; `shift_to_previous_month` ; `GET /accounting/periods` → `[{period: courant, status:"open"}, {period: précédent, status:"open"}]` ; `POST …/{précédent}/close` → 201 ; journal du mois précédent : `provisional:false`, numéros `VE-{année}-000001`, `AC-{année}-000001`, `CA-{année}-000001`… ; `UPDATE journal_lines SET debit = 1` → erreur SQL (trigger) ; audit `accounting.close` présent.
  - `close_rules_and_frozen_period` : mois courant → 400 ; second `close` du mois → 409 ; deux mois d'activité décalés (−2 et −1) : clôturer −1 avant −2 → 409 ; après −2 puis −1 → numérotation continue (`VE-…-000002` dans −1) ; une vente créée ensuite puis décalée à −1 par SQL n'apparaît pas dans le journal figé de −1.
  - `mapping_change_spares_closed_period` : clôture de −1 avec 701 ; affectation `sales_goods` → `7011` (créé) ; journal −1 garde `701` « Ventes de marchandises », brouillard courant utilise `7011`.
  - `close_refuses_unbalanced_draft` (unitaire, dans `accounting_close_service` `#[cfg(test)]`) : `check_balanced` sur une écriture D 100 / C 90 → `Err(Conflict)` ; sur une seule ligne → `Err`.
  - `periods_admin_only` : Superuser `GET /accounting/periods` → 403.
- [ ] **Step 2 :** `cargo test --test accounting_close` + `cargo test --lib accounting_close` → échec.
- [ ] **Step 3 :** implémentation.
- [ ] **Step 4 :** `cargo test --test accounting_close --test accounting_sales --test accounting_treasury` + `--lib` → PASS.
- [ ] **Step 5 :** commit `feat(accounting): monthly closure with frozen numbered entries`.

### Task 6 : Grand livre, balance, points à vérifier

**Files :** Modify `accounting_close_service.rs`, dto, handlers, routes, openapi ; Test `backend/tests/accounting_reports.rs`

**Interfaces :**
- Consumes : `accounting_close_service::entries` (Task 5).
- Produces :
  - `GET /accounting/ledger?account=411&auxiliary=C1&from_period&to_period` (défaut : mois courant) → `LedgerView { account, account_label, auxiliary, opening, lines: Vec<{date, journal, number, piece, label, auxiliary, debit, credit, balance}>, debit_total, credit_total, closing }` ; `opening` = Σ (D − C) de toutes les périodes antérieures à `from_period` depuis la première ; `balance` cumulé ; `account` requis (400 sinon) ; `auxiliary` filtre exact.
  - `GET /accounting/balance?from_period&to_period&auxiliaries=bool` → `BalanceView { rows: Vec<{account, account_label, auxiliary, opening, debit, credit, closing}>, totals: {opening, debit, credit, closing} }`, triées par compte puis auxiliaire ; sans `auxiliaries` une ligne par compte. `totals.debit == totals.credit`.
  - `GET /accounting/checks?period` → `ChecksView { cash_surpluses: Vec<{cash_session_id, depot_code, user_name, closed_at, difference, closing_note}>, suspense_entries: Vec<EntryView> /* lignes au compte du rôle suspense */, offline_shortages: Vec<{sale_id, sale_number, offline_ref, product_name, shortage_base}> }`.
  - `from_period > to_period` → 400 ; période avant la première → opening 0.

- [ ] **Step 1 : tests en échec** (`tests/accounting_reports.rs`) :
  - `ledger_opening_and_running_balance` : vente crédit C1 650 décalée à −1 (`shift_to_previous_month`), puis règlement 400 ce mois → `ledger?account=411&auxiliary=C1` (mois courant) : `opening "650"`, ligne crédit `"400"` `balance "250"`, `closing "250"`.
  - `balance_totals_equal` : scénario `cash_sale_with_change` + achat → balance du mois : `totals.debit == totals.credit`, ligne `701` `credit "1300"` ; avec `auxiliaries=true` une ligne `411`/`COMPTOIR`.
  - `checks_list_surplus_and_suspense` : session close avec excédent 50 → `cash_surpluses[0].difference == "50"` ; `fund_safe` → `suspense_entries` non vide.
- [ ] **Step 2 :** `cargo test --test accounting_reports` → échec.
- [ ] **Step 3 :** implémentation (agrégation en Rust sur `entries` des périodes concernées).
- [ ] **Step 4 :** `cargo test --test accounting_reports --test accounting_close` → PASS.
- [ ] **Step 5 :** commit `feat(accounting): general ledger, trial balance and review points`.

### Task 7 : Exports

**Files :** Create `backend/src/services/accounting_export_service.rs` ; Modify handlers, routes, openapi ; Test : ajouter à `backend/tests/accounting_reports.rs`

**Interfaces :**
- Consumes : `entries`, ledger/balance (Tasks 5–6), `export_service::{Table, render, amounts_note}`, `common::pdf_text`.
- Produces : `GET /accounting/journal/export?period&format=csv|xlsx`, `GET /accounting/ledger/export?…&format=xlsx|pdf`, `GET /accounting/balance/export?…&format=xlsx|pdf` ; pièce jointe (`Content-Disposition: attachment; filename="journal-AAAA-MM.csv"`, `ledger-{compte}-…`, `balance-…`), `Cache-Control: no-store`. `fn journal_csv(entries: &[EntryView]) -> Vec<u8>` (BOM `EF BB BF`, en-tête de la Global Constraint, champ texte entre guillemets s'il contient `;`, `"` ou fin de ligne, guillemets doublés ; `numero` vide pour un brouillard). Titre PDF/xlsx avec « Provisoire » si la période est ouverte ; notes = `amounts_note(libellé courant)`.

- [ ] **Step 1 : tests en échec** :
  - `journal_csv_format` : vente `cash_sale_with_change` → `journal/export?format=csv` : commence par les octets BOM, première ligne = `journal;numero;date;compte;auxiliaire;libelle;piece;debit;credit;depot`, contient une ligne se terminant par `;701;;Vente … ;…;0;1300;D1` (vérifier les champs `compte=701`, `debit=0`, `credit=1300`, `depot=D1` après découpage par `;`).
  - `csv_escapes_semicolon` : unitaire `journal_csv` avec un libellé `a;b"c` → champ `"a;b""c"`.
  - `balance_pdf_and_xlsx` : `balance/export?format=pdf` → `pdf_text` contient « Montants en FCFA. » et « Provisoire » ; `format=xlsx` → corps commençant par `PK` ; `format=csv` sur la balance → 400.
- [ ] **Step 2 :** `cargo test --test accounting_reports` + `--lib accounting_export` → échec.
- [ ] **Step 3 :** implémentation.
- [ ] **Step 4 :** mêmes commandes → PASS.
- [ ] **Step 5 :** commit `feat(accounting): journal CSV/Excel and ledger/balance exports`.

### Task 8 : Écrans Comptabilité

**Files :** Create `frontend/src/features/accounting/{accounting.ts,accounting.test.ts,JournalTab.tsx,LedgerTab.tsx,BalanceTab.tsx,PeriodsTab.tsx,SettingsTab.tsx}`, `frontend/src/pages/AccountingPage.tsx`, `AccountingPage.test.tsx` ; Modify `api/types.ts`, `api/queries.ts`, `App.tsx` (route `accounting` dans `AdminOnly`), `components/Layout.tsx` (entrée « Comptabilité », icône `BookOpen`, groupe `manage`, Admin seulement)

**Interfaces :**
- Consumes : routes des Tasks 1–7 ; `formatMoney`, `addDecimal`, `compareDecimal` ; `api.download`.
- Produces : `/accounting?tab=journal|ledger|balance|periods|settings` (défaut `journal`). `accounting.ts` : `currentPeriod(today: Date) -> string` (AAAA-MM local), `previousPeriod(p: string) -> string`, `mappingPayload(role, keyId: string | null, account: string) -> {role, key_id, account_number: string | null}` (chaîne vide → `null`), `accountError(number, label) -> string | null` (« Numéro : chiffres uniquement (2 à 12) », « Intitulé requis »), `JOURNALS` (`VE` Ventes, `AC` Achats, `CA` Caisse, `BQ` Banque, `OD` Opérations diverses).

Écrans : Journal (période, journal, dépôt ; bandeau « Provisoire — période ouverte » ; écritures repliables avec lignes ; export CSV/Excel) · Grand livre (compte, auxiliaire, période début/fin ; solde d'ouverture, lignes, solde final ; export) · Balance (période, case « Détail par tiers », totaux ; export) · Clôtures (liste des périodes ; « Clôturer » sur la plus ancienne période ouverte et terminée seulement ; confirmation en deux temps avec avertissement « Définitif : les écritures seront numérotées et ne pourront plus changer. » ; points à vérifier de la période sélectionnée) · Paramètres (plan de comptes : ajout, intitulé, activation, suppression si non utilisé ; affectations par rôle avec sélection d'un compte actif et « Par défaut »).

- [ ] **Step 1 : tests en échec** :
  - `accounting.test.ts` : `currentPeriod(new Date(2026, 11, 12)) === '2026-12'`, `previousPeriod('2026-01') === '2025-12'`, `mappingPayload('cash_register','d1','') ` → `{role:'cash_register', key_id:'d1', account_number:null}`, `accountError('7A1','x')` → message numéro, `accountError('701',' ')` → « Intitulé requis », `accountError('701','Ventes') === null`.
  - `AccountingPage.test.tsx` (`vi.mock('../api/queries')` comme `CashSessionPage.test.tsx`) : `close_button_only_on_oldest_open_finished_period` — périodes `[{2026-12 open},{2026-11 open},{2026-10 open}]` avec `today = 2026-12-12` → un seul bouton « Clôturer » sur 2026-10 ; premier clic affiche l'avertissement « Définitif », le second appelle la mutation avec `'2026-10'`.
- [ ] **Step 2 :** `cd frontend && npx vitest run src/features/accounting src/pages/AccountingPage.test.tsx` → échec.
- [ ] **Step 3 :** implémentation (hooks `useAccountingPeriods`, `useJournal`, `useLedger`, `useBalance`, `useAccountingChecks`, `useAccounts`, `useMappings`, `useClosePeriodMutation`, `useSetMapping`, `useAccountMutations`).
- [ ] **Step 4 :** `npx vitest run` + `npm run lint` + `npm run build` → OK.
- [ ] **Step 5 :** commit `feat(ui): accounting screens`.

### Task 9 : Documentation, scan, contrôles complets

**Files :** Modify `CLAUDE.md` (nouvelle mention **Comptabilité** : tables, calcul à la lecture, clôture, numérotation, routes, Admin), `frontend/CLAUDE.md` (écran `/accounting`), `stackhawk.yml` (`customVariables` : `period` → `["2026-11"]`, `from_period`/`to_period` → `["2026-11"]`, `account_number` → `["701"]`, `account` → `["411"]` ; la clôture reste scannée : la base de scan est jetable).

- [ ] **Step 1 :** docs et `stackhawk.yml`.
- [ ] **Step 2 :** `cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` → tout vert ; `cd frontend && npm run lint && npm test -- --run && npm run build` → OK ; `cargo test --test openapi` → `openapi.json` à jour.
- [ ] **Step 3 :** commit `docs(accounting): conventions, scan variables`.
