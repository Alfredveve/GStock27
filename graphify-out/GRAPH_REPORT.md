# Graph Report - GStock27  (2026-12-25)

## Corpus Check
- 539 files · ~326,899 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5686 nodes · 20145 edges · 211 communities (189 shown, 22 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 693 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7247ddf3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- totals.ts
- LedgerTab.tsx
- queries.ts
- id_of
- transfer_service.rs
- ImportPanel.tsx
- purchase_service.rs
- accounting_service.rs
- sync_service.rs
- AccountRole
- Ctx
- ui.tsx
- useAuth
- AppJson
- export_service.rs
- handlers/purchases.rs
- AppResult
- tests/purchases.rs
- audit_repo.rs
- unpack.rs
- handlers/treasury.rs
- dto/quote.rs
- expense_repo.rs
- accounting_export_service.rs
- formatMoney
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- AppState
- import/mod.rs
- commission_repo.rs
- sheet.rs
- purchase_order_service.rs
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- container_service.rs
- tests/containers.rs
- expense_service.rs
- sale_service.rs
- PurchaseFields.tsx
- inventory_service.rs
- accounting_close.rs
- users.rs
- handlers/customers.rs
- package.json
- products.rs
- parties.rs
- app
- common.rs
- AppState
- DashboardPage.tsx
- Button
- dto/sale.rs
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- account_service.rs
- purchase_repo.rs
- quote_repo.rs
- import_repo.rs
- import/containers.rs
- user_repo.rs
- quote_service.rs
- invoice_repo.rs
- commission_service.rs
- template.rs
- ContainerMovement
- GStock27
- posData.ts
- jwt.rs
- sale_return_service.rs
- path
- imports_containers.rs
- routes/mod.rs
- stock_negative.rs
- device.ts
- sync_pull_repo.rs
- MovementType
- ContainersPage.tsx
- password.rs
- compilerOptions
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- AppError
- customer_repo.rs
- treasury_repo.rs
- static_files.rs
- Caisse hors ligne — conception
- handlers/stock.rs
- CashMovementType
- credit_note_repo.rs
- handlers/transfers.rs
- handlers/sales.rs
- common.rs
- period.ts
- sync_repo.rs
- imports_products.rs
- Reprise des données : import du catalogue et des soldes d'ouverture
- compilerOptions
- tests/sales.rs
- Commissions vendeurs — conception
- seed_scan.py
- report_export_service.rs
- imports_parties.rs
- invoice_service.rs
- CommissionsPage.tsx
- notification_service.rs
- imports_stock.rs
- tests/stock.rs
- import/stock.rs
- app
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- toschema
- api.rs
- handlers/sync.rs
- container_flows.rs
- dto/transfer.rs
- Comptabilité — conception
- CheckoutDialog.tsx
- activity.ts
- models/customer.rs
- Review Focus
- accounts.rs
- models/accounting.rs
- run
- File Structure
- Trésorerie — conception
- pg-common.ps1
- Design — synchronisation différentielle `GET /sync/pull`
- outbox.ts
- MovementType
- sync_service.rs
- Review Focus
- dto/treasury.rs
- depot_repo.rs
- models/purchase.rs
- id_of
- Review Focus
- postgres
- tests/purchase_orders.rs
- receivable_service.rs
- handlers/quotes.rs
- handlers/expenses.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- models/transfer.rs
- tests/treasury.rs
- PaymentMethod
- NewTransferPage.tsx
- ci.yml
- Routage économe en tokens
- credit_note_service.rs
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- stock_totals.rs
- backup.sh
- Nettoyage des caches de compilation
- Review Focus
- tsconfig.json
- default_limit
- .claude/CLAUDE.md
- exploitation/SKILL.md
- gstock27-backend
- imports.rs
- quotes.ts
- backend
- frontend-audit
- Ctx
- on
- R
- handlers/commissions.rs
- dto/commission.rs
- Fichiers
- Layout.tsx
- RowKind
- Review Focus
- config/mod.rs
- CLAUDE.md
- models/sale.rs
- handlers/cash.rs
- Chart
- Disposition UI/UX — GStock27
- ProductGrid
- handlers/invoices.rs
- Movement
- queue
- tests/transfers.rs
- dto/container.rs
- models/inventory.rs
- ContainerMovement
- handlers/sale_returns.rs
- PriceType

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 555 edges
2. `AppState` - 402 edges
3. `R` - 384 edges
4. `AuthUser` - 367 edges
5. `Button()` - 192 edges
6. `ErrorBox()` - 191 edges
7. `errorMessage()` - 191 edges
8. `Ctx` - 162 edges
9. `formatMoney()` - 157 edges
10. `id_of()` - 143 edges

## Surprising Connections (you probably didn't know these)
- `Task 6: Lecture « à régulariser » et traçabilité des ventes` --references--> `SaleResponse`  [INFERRED]
  docs/superpowers/plans/2026-12-11-offline-pos.md → frontend/src/api/types.ts
- `2. Serveur — envoi` --references--> `CreateSale`  [INFERRED]
  docs/superpowers/specs/2026-12-11-offline-pos-design.md → frontend/src/api/types.ts
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts

## Import Cycles
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`

## Communities (211 total, 22 thin omitted)

### Community 0 - "totals.ts"
Cohesion: 0.10
Nodes (38): PriceType, QuoteResponse, UnitPriceType, Stepper(), provisionalReceipt(), ProvisionalSale, toOfflineSale(), useCartRepricing() (+30 more)

### Community 1 - "LedgerTab.tsx"
Cohesion: 0.05
Nodes (96): 1. Règle d'or : palette inchangée, Task 8 : Écrans Comptabilité, BalanceFilter, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting() (+88 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (114): 0. Commandes, Task 4: Frontend — logique et requêtes, Task 5: Frontend — types, requêtes, logique, Task 1: Migration et types `opening`, AuditFilter, browserTz, cashKeys, CatalogFilter (+106 more)

### Community 3 - "id_of"
Cohesion: 0.05
Nodes (35): actions(), audit_log_rights_and_filters(), admin_sets_currency_and_it_is_audited(), get_currency_defaults_to_fcfa(), gnf(), put_currency_rejects_bad_denominations(), put_currency_requires_admin(), category() (+27 more)

### Community 4 - "transfer_service.rs"
Cohesion: 0.14
Nodes (14): Claim, claim(), New, Replay, store_response(), create(), get(), list() (+6 more)

### Community 5 - "ImportPanel.tsx"
Cohesion: 0.09
Nodes (35): Task 4: Écran « Devise » de l'Administration, documentation, Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useDepots(), useImportApply(), useImportCheck() (+27 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.07
Nodes (43): CreatePurchase, CreatePurchaseLine, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment (+35 more)

### Community 7 - "accounting_service.rs"
Cohesion: 0.26
Nodes (21): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+13 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.16
Nodes (23): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+15 more)

### Community 9 - "AccountRole"
Cohesion: 0.06
Nodes (28): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+20 more)

### Community 10 - "Ctx"
Cohesion: 0.10
Nodes (45): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+37 more)

### Community 11 - "ui.tsx"
Cohesion: 0.10
Nodes (29): useChangePassword(), useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice(), AuthShell() (+21 more)

### Community 12 - "useAuth"
Cohesion: 0.05
Nodes (106): Fichiers modèles, nextOffset(), useAuditLogs(), useCashSessionById(), useCreditNotes(), useExpenses(), useExpenseSummary(), useImports() (+98 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (42): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+34 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (58): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, Cell, Empty, Int (+50 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.18
Nodes (21): add_composition(), add_customer(), add_empty(), add_supplier(), clear_composition(), composition_for(), customer_balances(), depot_balances() (+13 more)

### Community 16 - "AppResult"
Cohesion: 0.21
Nodes (20): AppResult, audit_code(), audit_credit(), charge_sale(), check_credit(), create(), credit_back(), credit_limit_is_inclusive() (+12 more)

### Community 17 - "tests/purchases.rs"
Cohesion: 0.20
Nodes (13): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id(), dec() (+5 more)

### Community 18 - "audit_repo.rs"
Cohesion: 0.16
Nodes (13): AuditEntry, AuditFilter, insert(), list(), validate_policy(), audit(), change_password(), create() (+5 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 21 - "dto/quote.rs"
Cohesion: 0.18
Nodes (10): ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled, Converted (+2 more)

### Community 22 - "expense_repo.rs"
Cohesion: 0.20
Nodes (15): CategoryTotal, ExpenseCategory, ExpenseView, cancel(), categories(), category(), current_month(), find() (+7 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.15
Nodes (25): BalanceExportParams, LedgerExportParams, ExportFormatParam, Pdf, Xlsx, balance(), col(), csv_amount() (+17 more)

### Community 24 - "formatMoney"
Cohesion: 0.06
Nodes (68): Montants, Erreurs fréquentes, CreateSaleReturnInput, downloadCreditNote(), downloadInvoice(), useCancelSale(), useCashMovement(), useCloseCashSession() (+60 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.15
Nodes (18): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage (+10 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.10
Nodes (53): auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account(), delete_mapping() (+45 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.10
Nodes (39): CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams, SessionResponse (+31 more)

### Community 29 - "AppState"
Cohesion: 0.09
Nodes (41): AccountView, BalanceParams, CreateAccount, JournalExportParams, JournalParams, JournalView, MappingView, SetMapping (+33 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.08
Nodes (25): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+17 more)

### Community 31 - "commission_repo.rs"
Cohesion: 0.19
Nodes (16): CommissionPayout, CommissionRate, MarginEvent, current_rates(), events(), insert_payout(), local_today(), lock_seller() (+8 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (30): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+22 more)

### Community 33 - "purchase_order_service.rs"
Cohesion: 0.05
Nodes (56): ClosePurchaseOrder, CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived (+48 more)

### Community 34 - "with"
Cohesion: 0.23
Nodes (13): steps, steps, steps, steps, run, uses, with, cache (+5 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.12
Nodes (34): PackagingInfo, activity(), add_stock(), adjust(), DEFAULT_HORIZON_DAYS, Delta, ensure_active_depot(), factor() (+26 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.08
Nodes (50): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksParams, ChecksView, EntryView, JournalExportFormat (+42 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.18
Nodes (22): add_balance(), balances_for(), balances_tx(), depot_is_active(), depot_totals(), DepotTotalRow, insert_movement(), item_tx() (+14 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.25
Nodes (35): walk_in(), bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage() (+27 more)

### Community 39 - "container_service.rs"
Cohesion: 0.11
Nodes (28): BalancesResponse, apply_deltas(), ApplyCtx, balances(), ContainerDelta, customer_balances(), deltas_for(), depot_balances() (+20 more)

### Community 40 - "tests/containers.rs"
Cohesion: 0.13
Nodes (13): Role, Admin, Staff, Superuser, dec(), setup(), stock_reconciliation_balanced_after_partial_removal(), containers_composition_and_balances() (+5 more)

### Community 41 - "expense_service.rs"
Cohesion: 0.12
Nodes (23): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+15 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.12
Nodes (25): cancel(), CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+17 more)

### Community 43 - "PurchaseFields.tsx"
Cohesion: 0.05
Nodes (83): Task 5: Frontend — écrans, CreatePurchaseInput, CreatePurchaseOrderInput, NonCreditMethod, PurchaseOrderFilter, ReceivePurchaseOrderInput, useCashSession(), useClosePurchaseOrder() (+75 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.06
Nodes (41): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, AppError (+33 more)

### Community 45 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 46 - "users.rs"
Cohesion: 0.41
Nodes (7): ResetPassword, UserResponse, create(), get(), list(), reset_password(), update()

### Community 47 - "handlers/customers.rs"
Cohesion: 0.17
Nodes (11): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, create(), get(), ledger() (+3 more)

### Community 48 - "package.json"
Cohesion: 0.04
Nodes (62): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-dom@^19.3.1 (+54 more)

### Community 49 - "products.rs"
Cohesion: 0.12
Nodes (22): ProductKind, Product, Service, BARCODE_MAX, category_id(), Cells, Cells<'a>, check_group() (+14 more)

### Community 50 - "parties.rs"
Cohesion: 0.13
Nodes (27): ADDRESS, ADDRESS_MAX, BALANCE, CODE, CODE_MAX, columns(), CREDIT_LIMIT, CUSTOMER_COLUMNS (+19 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.19
Nodes (11): CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update(), DepotKind (+3 more)

### Community 53 - "AppState"
Cohesion: 0.10
Nodes (26): ContainerListParams, CreateContainer, UpdateContainer, create(), customer_balances(), depot_balances(), get_composition(), list() (+18 more)

### Community 54 - "DashboardPage.tsx"
Cohesion: 0.05
Nodes (76): AdjustmentInput, invalidateStock(), StockSort, useCancelInventory(), useCountInventory(), useDashboard(), useInventory(), useInventoryWrite() (+68 more)

### Community 55 - "Button"
Cohesion: 0.04
Nodes (107): ProductInput, useAddPackaging(), useAllDepots(), useCatalog(), useCatalogUpdated(), useCategories(), useCommissionRates(), useComposition() (+99 more)

### Community 56 - "dto/sale.rs"
Cohesion: 0.22
Nodes (9): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleStatusParam, Cancelled, Completed (+1 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (23): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+15 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.14
Nodes (20): optional_text(), accessible(), claim(), create_bank(), DEFAULT_LIMIT, Entry, key_of(), list_accounts() (+12 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.16
Nodes (23): applicable_prices(), count_products_in_category(), delete_category(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category() (+15 more)

### Community 60 - "account_service.rs"
Cohesion: 0.12
Nodes (24): CreateUser, PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse, UpdateUser, dismiss_reset_request(), list_reset_requests() (+16 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.13
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "user_repo.rs"
Cohesion: 0.16
Nodes (19): User, admin_exists(), delete(), depot_ids(), depot_ids_for(), depot_ids_tx(), find_by_username(), find_for_update() (+11 more)

### Community 66 - "quote_service.rs"
Cohesion: 0.16
Nodes (14): cancel(), convert(), create(), get(), list(), load(), lock_for_sale(), MANAGERS (+6 more)

### Community 67 - "invoice_repo.rs"
Cohesion: 0.18
Nodes (10): Invoice, InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines() (+2 more)

### Community 68 - "commission_service.rs"
Cohesion: 0.15
Nodes (20): find_by_id(), commission(), d(), exact_commission_and_floor(), HUNDRED, list(), load_statement(), MANAGERS (+12 more)

### Community 69 - "template.rs"
Cohesion: 0.18
Nodes (9): TemplateFormat, Csv, Xlsx, XLSX_CONTENT_TYPE, csv(), csv_field(), template(), xlsx() (+1 more)

### Community 70 - "ContainerMovement"
Cohesion: 0.17
Nodes (10): ContainerMovementType, Adjustment, CustomerOut, CustomerReturn, DepositRefund, Exchange, Opening, SaleCancel (+2 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "posData.ts"
Cohesion: 0.15
Nodes (24): Task 9: Caisse sur l'instantané et encaissement hors ligne, useCompositions(), useCustomers(), useStock(), CompositionItem, newSaleKey(), payload, snap (+16 more)

### Community 73 - "jwt.rs"
Cohesion: 0.19
Nodes (6): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET

### Community 74 - "sale_return_service.rs"
Cohesion: 0.07
Nodes (30): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturnResponse, SaleReturn (+22 more)

### Community 75 - "path"
Cohesion: 0.15
Nodes (9): OverdueParams, PaymentTermRequest, PaymentTermView, get(), list(), pdf(), get_payment_term(), overdue() (+1 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.14
Nodes (6): api(), api_v1(), finish(), router(), router_with_static(), static_headers()

### Community 78 - "stock_negative.rs"
Cohesion: 0.38
Nodes (17): add_bottles(), add_stock_covers_negative_balance_by_unpacking(), balance(), ctx(), entry_at_zero_with_inexact_cump_leaves_no_residue(), entry_landing_at_zero_at_other_cost(), entry_staying_negative_at_higher_cost(), info() (+9 more)

### Community 79 - "device.ts"
Cohesion: 0.14
Nodes (19): TermCheck, termPayload(), submit(), CashierDeviceForm(), remove(), save(), Device, DeviceState (+11 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "ContainersPage.tsx"
Cohesion: 0.15
Nodes (21): useAllContainers(), useContainerMovements(), useContainerOperation(), useDepotContainers(), MOVEMENT_LABEL, OPERATION, OperationForm, operationPayload() (+13 more)

### Community 83 - "password.rs"
Cohesion: 0.17
Nodes (10): DUMMY_HASH, hash(), hash_sync(), hash_then_verify(), MAX_PASSWORD_LEN, MIN_PASSWORD_LEN, policy_rejects_short_password(), unknown_user_never_verifies() (+2 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (29): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+21 more)

### Community 86 - "AppError"
Cohesion: 0.06
Nodes (32): AppError, AccountPending, BadRequest, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden, CustomerPhoneRequired (+24 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.22
Nodes (12): CustomerFilter, find(), find_by_phone(), insert(), ledger(), list(), lock(), lock_phone() (+4 more)

### Community 88 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 89 - "static_files.rs"
Cohesion: 0.28
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (18): 1. Serveur — instantané, 2. Serveur — envoi, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche ») (+10 more)

### Community 91 - "handlers/stock.rs"
Cohesion: 0.15
Nodes (23): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, DepotTotalView, MovementListParams, ProductTotalView, ReplenishmentParams (+15 more)

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (12): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+4 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "handlers/transfers.rs"
Cohesion: 0.35
Nodes (3): create(), get(), list()

### Community 95 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 96 - "common.rs"
Cohesion: 0.13
Nodes (14): DEFAULT_LIMIT, ListParams, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse() (+6 more)

### Community 97 - "period.ts"
Cohesion: 0.23
Nodes (13): addDays(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset, PRESETS, PREVIOUS_TEXT (+5 more)

### Community 98 - "sync_repo.rs"
Cohesion: 0.24
Nodes (17): BalanceRow, balances(), compositions(), ContainerLink, ContainerRow, containers(), customer_containers(), CustomerRow (+9 more)

### Community 99 - "imports_products.rs"
Cohesion: 0.33
Nodes (14): admin_only(), apply_creates_products(), apply_with_error_writes_nothing(), base_file(), check_reports_without_writing(), CSV, file(), HEADER (+6 more)

### Community 100 - "Reprise des données : import du catalogue et des soldes d'ouverture"
Cohesion: 0.12
Nodes (16): Anti-objectifs (échec même si « ça marche »), Approches considérées, Comptabilité, Conception, Contraintes du projet, Décisions laissées au constructeur, Déroulé (API), Fichiers (+8 more)

### Community 101 - "compilerOptions"
Cohesion: 0.12
Nodes (16): compilerOptions, allowImportingTsExtensions, erasableSyntaxOnly, lib, module, moduleDetection, noEmit, noFallthroughCasesInSwitch (+8 more)

### Community 102 - "tests/sales.rs"
Cohesion: 0.32
Nodes (15): cancel_returns_stock_at_original_cost(), cancel_wholesale_keeps_packaging_and_scope(), history_filters_and_names(), idempotent_sale_and_access(), mixed_sale_prices_each_line_by_its_packaging(), open_cash(), payment_and_stock_failures_leave_nothing(), retail_sale_with_unpack_and_change() (+7 more)

### Community 103 - "Commissions vendeurs — conception"
Cohesion: 0.12
Nodes (15): Anti-objectifs, Approches, Commissions vendeurs — conception, Conception, Configuration, Données (migration `0020_seller_commissions.sql`), Frontend, Intention (+7 more)

### Community 104 - "seed_scan.py"
Cohesion: 0.13
Nodes (11): call(), har_entry(), har_only(), ident(), key(), main(), sale(), param_value() (+3 more)

### Community 105 - "report_export_service.rs"
Cohesion: 0.22
Nodes (14): StockExportParams, pdf(), ExportFormat, Pdf, Xlsx, col(), depot_label(), ExportFile (+6 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "invoice_service.rs"
Cohesion: 0.17
Nodes (14): InvoiceListParams, InvoiceResponse, IssueInvoice, doc_party(), document(), get(), issue(), list() (+6 more)

### Community 108 - "CommissionsPage.tsx"
Cohesion: 0.22
Nodes (18): useCommissions(), useCommissionStatement(), usePayCommission(), CommissionRow, currentMonth(), EVENT_LABEL, monthLabel(), pad() (+10 more)

### Community 109 - "notification_service.rs"
Cohesion: 0.20
Nodes (11): NotificationListParams, NotificationPage, ReadAllResult, list(), read(), read_all(), KIND_LOW_STOCK, list() (+3 more)

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "import/stock.rs"
Cohesion: 0.19
Nodes (11): ImportCtx, COLUMNS, EXAMPLE, Line, PACKAGING, process(), QUANTITY, read_line() (+3 more)

### Community 113 - "app"
Cohesion: 0.15
Nodes (12): app, applicationId, env, excludePaths, host, hawk, spider, ajax (+4 more)

### Community 114 - "Commandes fournisseurs — conception"
Cohesion: 0.13
Nodes (14): Anti-objectifs, API (Admin/Superuser + accès dépôt, comme les achats), Approches, Commandes fournisseurs — conception, Conception, Données (migration `0019_purchase_orders.sql`), Frontend (`features/purchases/`, `ManagerOnly`), Intention (+6 more)

### Community 115 - "tests/openapi.rs"
Cohesion: 0.11
Nodes (12): API_PREFIX, ApiDoc, BearerAuth, document(), collect_refs(), declared_routes(), documented_routes(), METHODS (+4 more)

### Community 116 - "settings_service.rs"
Cohesion: 0.16
Nodes (21): Currency, MarginSettings, SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin() (+13 more)

### Community 117 - "toschema"
Cohesion: 0.20
Nodes (11): BootstrapAdmin, LoginRequest, LoginResponse, MeResponse, ChangePassword, change_password(), login(), me() (+3 more)

### Community 118 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 119 - "handlers/sync.rs"
Cohesion: 0.33
Nodes (6): SyncPullParams, SyncPush, SyncPushResponse, pull(), push(), snapshot()

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "dto/transfer.rs"
Cohesion: 0.13
Nodes (11): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse, Category (+3 more)

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "CheckoutDialog.tsx"
Cohesion: 0.06
Nodes (59): Task 6: Type `containers`, ConvertQuoteInput, useConvertQuote(), useCreateSale(), useCustomer(), useCustomerContainers(), useCustomerLedger(), useCustomerList() (+51 more)

### Community 124 - "activity.ts"
Cohesion: 0.10
Nodes (31): useMarkAllNotificationsRead(), useMarkNotificationRead(), useNotifications(), useStockActivity(), ActivityMovement, AppNotification, StockMovementType, ACTIVITY_ICON (+23 more)

### Community 126 - "Review Focus"
Cohesion: 0.13
Nodes (14): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 10: Poste de caisse, garde-fous et indicateur, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock (+6 more)

### Community 127 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 128 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 129 - "run"
Cohesion: 0.18
Nodes (11): defaults, name, runs-on, defaults, run, defaults, name, runs-on (+3 more)

### Community 130 - "File Structure"
Cohesion: 0.17
Nodes (11): File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products`, Task 4: Types `customers` et `suppliers` (+3 more)

### Community 131 - "Trésorerie — conception"
Cohesion: 0.17
Nodes (11): Anti-objectifs, API (sous `/api/v1`), Approches, Hors périmètre (v1), Intention, Laissé au constructeur, Mise en service, Objectifs (+3 more)

### Community 132 - "pg-common.ps1"
Cohesion: 0.24
Nodes (3): Find-PgTool(), Get-DatabaseUrl(), Set-UrlDatabase()

### Community 133 - "Design — synchronisation différentielle `GET /sync/pull`"
Cohesion: 0.17
Nodes (11): 1. Constat (vérifié dans le code), 2. Pièges à traiter avant tout code, 3. Périmètre, 4. Contrat, 5. Décisions à valider, 6. Ordre de construction (inchangé dans la chronologie), 7. Révisions à l'implémentation (étape 2), Côté frontend (plus tard, après validation backend) (+3 more)

### Community 134 - "outbox.ts"
Cohesion: 0.09
Nodes (50): Task 7: Stockage local (IndexedDB) et appareil, OfflineSale, SyncError, SyncOperation, SyncResult, SyncSnapshot, OfflineSchema, openOfflineDb() (+42 more)

### Community 135 - "MovementType"
Cohesion: 0.17
Nodes (11): MovementType, Adjustment, Inventory, Opening, Receipt, Sale, SaleCancel, SaleReturn (+3 more)

### Community 136 - "sync_service.rs"
Cohesion: 0.24
Nodes (10): applied(), apply(), audit_rejection(), etag(), group_links(), MAX_OPERATIONS, push(), rejected() (+2 more)

### Community 137 - "Review Focus"
Cohesion: 0.18
Nodes (10): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 3: Versements, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans (+2 more)

### Community 138 - "dto/treasury.rs"
Cohesion: 0.18
Nodes (11): double_option(), CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening, ManualEntry (+3 more)

### Community 139 - "depot_repo.rs"
Cohesion: 0.19
Nodes (12): find(), find_for_update(), insert(), list(), NewDepot, update(), CODE_MAX, FREE_TEXT_MAX (+4 more)

### Community 140 - "models/purchase.rs"
Cohesion: 0.53
Nodes (5): Purchase, PurchaseLine, PurchaseSummary, Supplier, SupplierLedgerEntry

### Community 141 - "id_of"
Cohesion: 0.10
Nodes (30): cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup(), biere(), create_product_with_packagings() (+22 more)

### Community 142 - "Review Focus"
Cohesion: 0.20
Nodes (9): Global Constraints, Review Focus, Task 1: Schéma, comptes, ajustements, journal, Task 2: Caisse ↔ coffre, Task 3: Transferts, Task 4: Dépenses et catégories, Task 6: Frontend — écrans, Task 7: Documentation (+1 more)

### Community 143 - "postgres"
Cohesion: 0.22
Nodes (9): services, POSTGRES_DB, POSTGRES_PASSWORD, POSTGRES_USER, env, image, options, ports (+1 more)

### Community 144 - "tests/purchase_orders.rs"
Cohesion: 0.44
Nodes (9): create_order(), order(), order_close_and_cancel(), order_create_list_get(), order_partial_receipts(), receive(), Setup, setup() (+1 more)

### Community 145 - "receivable_service.rs"
Cohesion: 0.06
Nodes (42): NotificationRow, LedgerDayRow, OverdueCustomer, insert_for_depot(), insert_for_managers_once(), list(), mark_all_read(), mark_read() (+34 more)

### Community 146 - "handlers/quotes.rs"
Cohesion: 0.33
Nodes (7): CancelQuote, cancel(), convert(), create(), created(), get(), list()

### Community 148 - "handlers/expenses.rs"
Cohesion: 0.34
Nodes (8): cancel(), categories(), create(), create_category(), get(), list(), summary(), update_category()

### Community 150 - "Alerte de marge minimale — conception"
Cohesion: 0.18
Nodes (10): Alerte de marge minimale — conception, Anti-objectifs, Approches, Décision de méthode de coût, Intention, Non-objectifs (v1), Objectifs, Questions ouvertes (+2 more)

### Community 151 - "report_service.rs"
Cohesion: 0.07
Nodes (53): ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesExportParams, SalesGroupBy, Day (+45 more)

### Community 153 - "tests/treasury.rs"
Cohesion: 0.42
Nodes (13): accounts(), bal(), code(), depot(), entry(), opening_admin_only(), opening_entry_sets_balance(), opening_refused_after_movement() (+5 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "NewTransferPage.tsx"
Cohesion: 0.21
Nodes (12): CreateTransferInput, useCreateTransfer(), MAX_LINE_QTY, MAX_LINES, TransferLineForm, transferPayload(), TransferResult, newKey() (+4 more)

### Community 156 - "ci.yml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.17
Nodes (10): CreditNoteListParams, CreditNoteResponse, document(), get(), issue_for_return(), list(), not_found(), refund_label() (+2 more)

### Community 159 - "Devise de l'installation — conception courte"
Cohesion: 0.29
Nodes (6): Approches, Choix faits sans l'utilisateur (à vérifier), Devise de l'installation — conception courte, Hors périmètre, Intention, Règles

### Community 160 - ".oxlintrc.json"
Cohesion: 0.33
Nodes (5): plugins, rules, react/only-export-components, react/rules-of-hooks, $schema

### Community 161 - "restore.sh"
Cohesion: 0.70
Nodes (4): fail(), restore.sh script, sql(), url_for()

### Community 162 - "stock_totals.rs"
Cohesion: 0.51
Nodes (7): admin_sees_sum_of_all_active_depots(), inactive_depot_is_excluded(), line(), search_filters_by_name_or_sku(), setup(), superuser_sees_only_assigned_depots(), totals()

### Community 163 - "backup.sh"
Cohesion: 1.00
Nodes (3): fail(), log(), backup.sh script

### Community 165 - "Review Focus"
Cohesion: 0.33
Nodes (5): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale

### Community 169 - "default_limit"
Cohesion: 0.16
Nodes (5): AuditListParams, list(), AuditLogView, list(), token()

### Community 181 - "imports.rs"
Cohesion: 0.29
Nodes (5): TemplateParams, kind_of(), list(), run(), template()

### Community 182 - "quotes.ts"
Cohesion: 0.24
Nodes (10): CreateQuoteInput, Quote, TONE, DEFAULT_VALIDITY_DAYS, localDate(), quotePayload(), QuoteState, quoteState() (+2 more)

### Community 183 - "backend"
Cohesion: 0.33
Nodes (6): env, name, runs-on, CARGO_TERM_COLOR, DATABASE_URL, backend

### Community 184 - "frontend-audit"
Cohesion: 0.50
Nodes (4): defaults, name, runs-on, frontend-audit

### Community 185 - "Ctx"
Cohesion: 0.06
Nodes (34): commission_shop(), last_month_activity(), month_first(), move_sale(), rate_at(), sell_beer(), category(), cash() (+26 more)

### Community 186 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 187 - "R"
Cohesion: 0.09
Nodes (44): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+36 more)

### Community 188 - "handlers/commissions.rs"
Cohesion: 0.35
Nodes (6): MonthParams, list(), pay(), rates(), set_rate(), statement()

### Community 189 - "dto/commission.rs"
Cohesion: 0.40
Nodes (6): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, PayCommission, SetCommissionRate

### Community 190 - "Fichiers"
Cohesion: 0.15
Nodes (13): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 1 : Plan de comptes et affectations, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock (+5 more)

### Community 191 - "Layout.tsx"
Cohesion: 0.15
Nodes (24): Task 3: Devise côté client (store, saisie, ticket, billetage), useCurrencySync(), useMe(), useResetRequests(), useUsers(), BrandMark(), DepotSelect(), Group (+16 more)

### Community 192 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 194 - "config/mod.rs"
Cohesion: 0.26
Nodes (6): Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 196 - "models/sale.rs"
Cohesion: 0.48
Nodes (7): SaleResponse, Sale, SaleContainer, SaleLine, SaleNames, SalePayment, SaleSummary

### Community 197 - "handlers/cash.rs"
Cohesion: 0.41
Nodes (6): add_movement(), close(), current(), get(), list(), open()

### Community 198 - "Chart"
Cohesion: 0.37
Nodes (4): category_default(), Chart, DepotInfo, TreasuryInfo

### Community 199 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 200 - "ProductGrid"
Cohesion: 0.26
Nodes (10): AvailabilityLine, engagedUnits(), packagingCap(), cap(), packagingPrice(), ProductGrid(), addPackaging(), isShort() (+2 more)

### Community 201 - "handlers/invoices.rs"
Cohesion: 0.39
Nodes (4): get(), issue(), list(), pdf()

### Community 202 - "Movement"
Cohesion: 0.40
Nodes (6): ActivityMovement, BalanceRow, Movement, ReplenishmentRow, SoldRow, StockItemRow

### Community 203 - "queue"
Cohesion: 0.31
Nodes (9): WalkIn, canSellOffline(), unqueueableReason(), syncNow(), queue(), submit(), walkInDigits(), walkInError() (+1 more)

### Community 204 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 205 - "dto/container.rs"
Cohesion: 0.40
Nodes (6): CompositionIn, ContainerMovementParams, ContainerOperation, ContainerOpLine, OperationResponse, SetComposition

### Community 207 - "ContainerMovement"
Cohesion: 0.44
Nodes (5): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementView

### Community 209 - "PriceType"
Cohesion: 0.33
Nodes (4): PriceType, Mixed, Retail, Wholesale

## Knowledge Gaps
- **179 isolated node(s):** `Pdf`, `Xlsx`, `Pdf`, `Xlsx`, `Incoming` (+174 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1027 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `expense_service.rs` to `transfer_service.rs`, `useAuth`, `AppJson`, `AppResult`, `audit_repo.rs`, `AppState`, `treasury_repo.rs`, `sale_repo.rs`, `treasury_service.rs`, `AppState`?**
  _High betweenness centrality (0.405) - this node is a cross-community bridge._
- **What connects `Pdf`, `Xlsx`, `Pdf` to the rest of the system?**
  _179 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `totals.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.10033670033670034 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `useAuth` to `expense_service.rs`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`, `LedgerTab.tsx`?**
  _High betweenness centrality (0.405) - this node is a cross-community bridge._
- **Should `LedgerTab.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.049857742853271915 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `transfer_service.rs`, `purchase_service.rs`, `accounting_service.rs`, `sync_service.rs`, `depot_repo.rs`, `AppJson`, `export_service.rs`, `receivable_service.rs`, `handlers/quotes.rs`, `audit_repo.rs`, `handlers/expenses.rs`, `handlers/treasury.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `cash_service.rs`, `AppState`, `credit_note_service.rs`, `import/mod.rs`, `purchase_order_service.rs`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `default_limit`, `expense_service.rs`, `sale_service.rs`, `inventory_service.rs`, `users.rs`, `handlers/customers.rs`, `products.rs`, `parties.rs`, `common.rs`, `AppState`, `imports.rs`, `treasury_service.rs`, `catalog_repo.rs`, `handlers/commissions.rs`, `account_service.rs`, `import_repo.rs`, `import/containers.rs`, `user_repo.rs`, `quote_service.rs`, `commission_service.rs`, `handlers/cash.rs`, `template.rs`, `handlers/invoices.rs`, `jwt.rs`, `path`, `sale_return_service.rs`, `handlers/sale_returns.rs`, `password.rs`, `AppError`, `handlers/stock.rs`, `handlers/transfers.rs`, `handlers/sales.rs`, `common.rs`, `report_export_service.rs`, `invoice_service.rs`, `notification_service.rs`, `import/stock.rs`, `settings_service.rs`, `toschema`, `handlers/sync.rs`?**
  _High betweenness centrality (0.206) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.030622418458908986 - nodes in this community are weakly interconnected._