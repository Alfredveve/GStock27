# Graph Report - GStock27  (2026-12-17)

## Corpus Check
- 509 files · ~311,744 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5434 nodes · 19233 edges · 196 communities (174 shown, 22 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 674 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f38873f4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- frontend/CLAUDE.md
- queries.ts
- sync_snapshot.rs
- SupplierPaymentForm.tsx
- vitest
- purchase_service.rs
- commission_service.rs
- sync_service.rs
- AccountRole
- accounting_treasury.rs
- ErrorBox
- ErrorBox
- AppJson
- export_service.rs
- handlers/purchases.rs
- AppResult
- handlers/sales.rs
- stock.ts
- unpack.rs
- handlers/treasury.rs
- CustomerPage.tsx
- expense_repo.rs
- accounting_export_service.rs
- TreasuryPage.tsx
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- AppQuery
- import/mod.rs
- Notifications.tsx
- sheet.rs
- inventory_repo.rs
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- container_service.rs
- tests/transfers.rs
- AuthUser
- sale_service.rs
- PurchaseFields.tsx
- inventory_service.rs
- id_of
- models/accounting.rs
- AppQuery
- intoparams
- products.rs
- parties.rs
- app
- common.rs
- accounting_service.rs
- accounting_close.rs
- Chart
- dto/sale.rs
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- account_service.rs
- purchase_repo.rs
- quote_repo.rs
- dto/treasury.rs
- import/containers.rs
- user_service.rs
- quote_service.rs
- invoice_repo.rs
- report_export_service.rs
- import_repo.rs
- sync_service.rs
- GStock27
- dto/accounting.rs
- handlers/quotes.rs
- sale_return_service.rs
- handlers/purchase_orders.rs
- imports_containers.rs
- routes/mod.rs
- stock_negative.rs
- cash_repo.rs
- sync_pull_repo.rs
- MovementType
- user_repo.rs
- sync.test.ts
- compilerOptions
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- AppError
- customer_repo.rs
- treasury_repo.rs
- static_files.rs
- Caisse hors ligne — conception
- extract.rs
- CashMovementType
- credit_note_repo.rs
- AuditLogView
- import/mod.rs
- common.rs
- sale_return_service.rs
- sync_repo.rs
- imports_products.rs
- Reprise des données : import du catalogue et des soldes d'ouverture
- compilerOptions
- tests/sales.rs
- Commissions vendeurs — conception
- seed_scan.py
- Layout.tsx
- imports_parties.rs
- auth_service.rs
- invoice_service.rs
- accounting_opening.rs
- imports_stock.rs
- tests/stock.rs
- Review Focus
- Fichiers
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- dto/transfer.rs
- jwt.rs
- import/stock.rs
- container_flows.rs
- device.ts
- Comptabilité — conception
- api.ts
- DashboardPage.tsx
- models/customer.rs
- password.rs
- accounts.rs
- useOffline.ts
- models/sale.rs
- File Structure
- Trésorerie — conception
- pg-common.ps1
- MovementType
- outbox.ts
- api.rs
- devDependencies
- Review Focus
- handlers/stock.rs
- depot_repo.rs
- models/purchase.rs
- tests/purchase_orders.rs
- Review Focus
- Design — synchronisation différentielle `GET /sync/pull`
- tests/containers.rs
- audit.ts
- handlers/commissions.rs
- PasswordResetRequestView
- models/inventory.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- serialize
- tests/treasury.rs
- PaymentMethod
- handlers/transfers.rs
- config/mod.rs
- Routage économe en tokens
- credit_note_service.rs
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- tests/customers.rs
- backup.sh
- Nettoyage des caches de compilation
- Review Focus
- tsconfig.json
- Movement
- .claude/CLAUDE.md
- exploitation/SKILL.md
- gstock27-backend
- Cell
- tests/purchases.rs
- Ctx
- main.tsx
- R
- models/catalog.rs
- scripts
- Disposition UI/UX — GStock27
- Review Focus
- CLAUDE.md
- src/openapi.rs
- tests/expenses.rs
- offline_schema.rs

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 527 edges
2. `AppState` - 378 edges
3. `R` - 356 edges
4. `AuthUser` - 345 edges
5. `ErrorBox()` - 187 edges
6. `errorMessage()` - 187 edges
7. `Button()` - 182 edges
8. `formatMoney()` - 155 edges
9. `Ctx` - 148 edges
10. `useAuth` - 128 edges

## Surprising Connections (you probably didn't know these)
- `2. Serveur — envoi` --references--> `CreateSale`  [INFERRED]
  docs/superpowers/specs/2026-12-11-offline-pos-design.md → frontend/src/api/types.ts
- `Task 6: Lecture « à régulariser » et traçabilité des ventes` --references--> `SaleResponse`  [INFERRED]
  docs/superpowers/plans/2026-12-11-offline-pos.md → frontend/src/api/types.ts
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts

## Import Cycles
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`

## Communities (196 total, 22 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (125): Montants, ConvertQuoteInput, CreateQuoteInput, useCancelSale(), useCashSession(), useCompositions(), useConvertQuote(), useCreateQuote() (+117 more)

### Community 1 - "frontend/CLAUDE.md"
Cohesion: 0.08
Nodes (61): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+53 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (130): 0. Commandes, Task 4: Frontend — logique et requêtes, Task 1: Migration et types `opening`, AuditFilter, BalanceFilter, browserTz, cashKeys, CatalogFilter (+122 more)

### Community 3 - "sync_snapshot.rs"
Cohesion: 0.38
Nodes (6): has_key(), shop(), snapshot_304_when_unchanged(), snapshot_includes_currency(), snapshot_lists_catalog_stock_customers(), snapshot_requires_depot_access()

### Community 4 - "SupplierPaymentForm.tsx"
Cohesion: 0.12
Nodes (30): Task 5: Frontend — écrans, useCommissions(), useCommissionStatement(), usePayCommission(), useSupplierPayment(), CommissionRow, CommissionStatement, CashOutAlert() (+22 more)

### Community 5 - "vitest"
Cohesion: 0.07
Nodes (42): Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useImportApply(), useImportCheck(), useImports(), useSetCurrency() (+34 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.08
Nodes (40): CreatePurchase, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment, UpdateSupplier (+32 more)

### Community 7 - "commission_service.rs"
Cohesion: 0.06
Nodes (47): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, PayCommission, SetCommissionRate, CommissionPayout, CommissionRate (+39 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.15
Nodes (24): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+16 more)

### Community 9 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 10 - "accounting_treasury.rs"
Cohesion: 0.12
Nodes (40): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+32 more)

### Community 11 - "ErrorBox"
Cohesion: 0.04
Nodes (158): downloadCreditNote(), invalidateStock(), nextOffset(), PurchaseOrderFilter, useAuditLogs(), useCancelExpense(), useCancelInventory(), useCashSessionById() (+150 more)

### Community 12 - "ErrorBox"
Cohesion: 0.04
Nodes (127): 1. Règle d'or : palette inchangée, ProductInput, useAddPackaging(), useAllContainers(), useAllDepots(), useCatalog(), useCatalogUpdated(), useCategories() (+119 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (39): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+31 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (53): BODY, BODY_SMALL, BOLD, BRAND, col_widths(), Column, column_header(), columns_fit_between_margins() (+45 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.09
Nodes (36): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType, Adjustment, CustomerOut, CustomerReturn (+28 more)

### Community 16 - "AppResult"
Cohesion: 0.10
Nodes (25): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, create(), get(), ledger() (+17 more)

### Community 17 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 18 - "stock.ts"
Cohesion: 0.08
Nodes (32): AdjustmentInput, CreateTransferInput, StockSort, useCreateTransfer(), useProducts(), useStock(), useStockAdjust(), StockBalance (+24 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 21 - "CustomerPage.tsx"
Cohesion: 0.13
Nodes (27): useCustomer(), useCustomerLedger(), useCustomerPayment(), useSaveCustomer(), Customer, LedgerEntry, KpiCard(), checkPayment() (+19 more)

### Community 22 - "expense_repo.rs"
Cohesion: 0.20
Nodes (15): CategoryTotal, ExpenseCategory, ExpenseView, cancel(), categories(), category(), current_month(), find() (+7 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.12
Nodes (31): BalanceExportParams, JournalExportFormat, Csv, Xlsx, JournalExportParams, LedgerExportParams, ExportFormatParam, Pdf (+23 more)

### Community 24 - "TreasuryPage.tsx"
Cohesion: 0.09
Nodes (50): Fichiers modèles, Task 5: Frontend — types, requêtes, logique, invalidateTreasury(), useCashMovement(), useCreateExpense(), useExpenseCategories(), useExpenses(), useSaveBankAccount() (+42 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.15
Nodes (18): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage (+10 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.11
Nodes (50): auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account(), delete_mapping() (+42 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.11
Nodes (34): CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams, SessionResponse (+26 more)

### Community 29 - "AppQuery"
Cohesion: 0.08
Nodes (40): AccountView, CreateAccount, JournalParams, JournalView, MappingView, PeriodView, SetMapping, balance() (+32 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.12
Nodes (13): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+5 more)

### Community 31 - "Notifications.tsx"
Cohesion: 0.18
Nodes (18): useStockActivity(), ActivityMovement, StockMovementType, ACTIVITY_ICON, ActivityRow(), Notice, NotificationBell(), toneCls (+10 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (29): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+21 more)

### Community 33 - "inventory_repo.rs"
Cohesion: 0.29
Nodes (11): current_balance(), find(), insert(), lines(), list(), lock(), mark_cancelled(), mark_validated() (+3 more)

### Community 34 - "with"
Cohesion: 0.05
Nodes (43): defaults, env, name, runs-on, services, steps, concurrency, cancel-in-progress (+35 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.12
Nodes (29): PackagingInfo, activity(), add_stock(), adjust(), Delta, factor(), list(), load_bals() (+21 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.13
Nodes (25): BalanceParams, ChecksParams, DraftLine, any_open(), balance(), checks(), CLOSE_GRACE_MINUTES, close_refuses_bad_line_amounts() (+17 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.21
Nodes (17): add_balance(), balances_for(), balances_tx(), depot_is_active(), insert_movement(), item_tx(), ItemFilter, last_avg_cost() (+9 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.24
Nodes (34): bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage(), op() (+26 more)

### Community 39 - "container_service.rs"
Cohesion: 0.07
Nodes (54): BalancesResponse, CompositionIn, ContainerListParams, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse (+46 more)

### Community 40 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 41 - "AuthUser"
Cohesion: 0.17
Nodes (17): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+9 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.12
Nodes (24): cancel(), CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+16 more)

### Community 43 - "PurchaseFields.tsx"
Cohesion: 0.07
Nodes (54): Task 6: Type `containers`, CreatePurchaseInput, CreatePurchaseOrderInput, NonCreditMethod, ReceivePurchaseOrderInput, useCreatePurchase(), useCreatePurchaseOrder(), useReceivePurchaseOrder() (+46 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.13
Nodes (25): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+17 more)

### Community 45 - "id_of"
Cohesion: 0.06
Nodes (40): actions(), audit_log_rights_and_filters(), cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup() (+32 more)

### Community 46 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 47 - "AppQuery"
Cohesion: 0.08
Nodes (21): TemplateFormat, Csv, Xlsx, TemplateParams, AppQuery, list(), kind_of(), list() (+13 more)

### Community 49 - "products.rs"
Cohesion: 0.11
Nodes (22): ProductKind, Product, Service, BARCODE_MAX, category_id(), Cells, Cells<'a>, check_group() (+14 more)

### Community 50 - "parties.rs"
Cohesion: 0.11
Nodes (33): ImportSummary, process(), ImportCtx, process(), ADDRESS, ADDRESS_MAX, BALANCE, CODE (+25 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.19
Nodes (10): CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update(), DepotKind (+2 more)

### Community 53 - "accounting_service.rs"
Cohesion: 0.27
Nodes (21): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+13 more)

### Community 54 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 55 - "Chart"
Cohesion: 0.38
Nodes (4): category_default(), Chart, DepotInfo, TreasuryInfo

### Community 56 - "dto/sale.rs"
Cohesion: 0.23
Nodes (8): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleStatusParam, Cancelled, Completed

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (24): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+16 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.05
Nodes (75): required_text(), CreatePurchaseLine, AppResult, change_password(), AuditEntry, insert(), ensure_party_code_editable(), set_rate() (+67 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.18
Nodes (20): applicable_prices(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category(), insert_packaging(), insert_product() (+12 more)

### Community 60 - "account_service.rs"
Cohesion: 0.20
Nodes (16): PasswordResetRequestCreate, RegisterRequest, RegisterResponse, dismiss_reset_request(), register(), reject_registration(), request_password_reset(), lock_and_count_pending() (+8 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "dto/treasury.rs"
Cohesion: 0.18
Nodes (11): double_option(), CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening, ManualEntry (+3 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.13
Nodes (18): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+10 more)

### Community 65 - "user_service.rs"
Cohesion: 0.16
Nodes (20): ListParams, CreateUser, ResetPassword, UpdateUser, UserResponse, create(), get(), list() (+12 more)

### Community 66 - "quote_service.rs"
Cohesion: 0.16
Nodes (14): cancel(), convert(), create(), get(), list(), load(), lock_for_sale(), MANAGERS (+6 more)

### Community 67 - "invoice_repo.rs"
Cohesion: 0.18
Nodes (10): Invoice, InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines() (+2 more)

### Community 68 - "report_export_service.rs"
Cohesion: 0.24
Nodes (13): StockExportParams, ExportFormat, Pdf, Xlsx, col(), depot_label(), ExportFile, file() (+5 more)

### Community 69 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 70 - "sync_service.rs"
Cohesion: 0.14
Nodes (15): SyncPullParams, SyncPush, SyncPushResponse, pull(), push(), snapshot(), applied(), apply() (+7 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "dto/accounting.rs"
Cohesion: 0.12
Nodes (21): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksView, EntryView, LedgerLineView, LedgerParams (+13 more)

### Community 73 - "handlers/quotes.rs"
Cohesion: 0.13
Nodes (17): CancelQuote, ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled (+9 more)

### Community 74 - "sale_return_service.rs"
Cohesion: 0.12
Nodes (20): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturnResponse, SaleReturn (+12 more)

### Community 75 - "handlers/purchase_orders.rs"
Cohesion: 0.07
Nodes (38): ClosePurchaseOrder, CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived (+30 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.14
Nodes (6): api(), api_v1(), finish(), router(), router_with_static(), static_headers()

### Community 78 - "stock_negative.rs"
Cohesion: 0.38
Nodes (17): add_bottles(), add_stock_covers_negative_balance_by_unpacking(), balance(), ctx(), entry_at_zero_with_inexact_cump_leaves_no_residue(), entry_landing_at_zero_at_other_cost(), entry_staying_negative_at_higher_cost(), info() (+9 more)

### Community 79 - "cash_repo.rs"
Cohesion: 0.31
Nodes (11): balance(), close(), find(), insert_movement(), insert_session(), list(), lock(), lock_open_for() (+3 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "user_repo.rs"
Cohesion: 0.17
Nodes (16): User, admin_exists(), delete(), depot_ids(), depot_ids_for(), depot_ids_tx(), find_by_id(), find_by_username() (+8 more)

### Community 83 - "sync.test.ts"
Cohesion: 0.53
Nodes (7): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, OutboxItem, RejectedItem, StoredSnapshot

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (29): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+21 more)

### Community 86 - "AppError"
Cohesion: 0.06
Nodes (29): AppError, AccountPending, BadRequest, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden, Database (+21 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.25
Nodes (10): CustomerFilter, find(), insert(), ledger(), list(), lock(), NewCustomer, NewEntry (+2 more)

### Community 88 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 89 - "static_files.rs"
Cohesion: 0.28
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (18): 1. Serveur — instantané, 2. Serveur — envoi, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche ») (+10 more)

### Community 91 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (12): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+4 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "AuditLogView"
Cohesion: 0.25
Nodes (3): AuditLogView, AuditFilter, list()

### Community 95 - "import/mod.rs"
Cohesion: 0.14
Nodes (11): ImportListParams, columns(), example(), file_hash(), KEY_MAX, KEY_MIN, list(), MAX_FILE_BYTES (+3 more)

### Community 96 - "common.rs"
Cohesion: 0.14
Nodes (13): DEFAULT_LIMIT, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse(), patch() (+5 more)

### Community 97 - "sale_return_service.rs"
Cohesion: 0.06
Nodes (30): Claim, claim(), New, Replay, store_response(), list(), token(), operate() (+22 more)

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
Cohesion: 0.35
Nodes (13): cancel_returns_stock_at_original_cost(), cancel_wholesale_keeps_packaging_and_scope(), history_filters_and_names(), idempotent_sale_and_access(), mixed_sale_prices_each_line_by_its_packaging(), open_cash(), payment_and_stock_failures_leave_nothing(), retail_sale_with_unpack_and_change() (+5 more)

### Community 103 - "Commissions vendeurs — conception"
Cohesion: 0.12
Nodes (15): Anti-objectifs, Approches, Commissions vendeurs — conception, Conception, Configuration, Données (migration `0020_seller_commissions.sql`), Frontend, Intention (+7 more)

### Community 104 - "seed_scan.py"
Cohesion: 0.13
Nodes (11): call(), har_entry(), har_only(), ident(), key(), main(), sale(), param_value() (+3 more)

### Community 105 - "Layout.tsx"
Cohesion: 0.09
Nodes (33): Task 3: Devise côté client (store, saisie, ticket, billetage), useCloseCashSession(), useCurrencySync(), useMe(), useSessionUpdated(), CashMovement, CashMovementType, BrandMark() (+25 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "auth_service.rs"
Cohesion: 0.20
Nodes (10): BootstrapAdmin, LoginRequest, LoginResponse, MeResponse, ChangePassword, login(), me(), bootstrap_admin() (+2 more)

### Community 108 - "invoice_service.rs"
Cohesion: 0.12
Nodes (17): InvoiceListParams, InvoiceResponse, IssueInvoice, get(), issue(), list(), pdf(), doc_party() (+9 more)

### Community 109 - "accounting_opening.rs"
Cohesion: 0.31
Nodes (11): an_entries(), an_entry_balanced(), an_entry_in_import_month(), CSV, dec(), depot(), full_import(), import() (+3 more)

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "Review Focus"
Cohesion: 0.15
Nodes (12): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 3: Endpoint `sync/push` (ventes hors ligne) (+4 more)

### Community 113 - "Fichiers"
Cohesion: 0.15
Nodes (13): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 1 : Plan de comptes et affectations, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock (+5 more)

### Community 114 - "Commandes fournisseurs — conception"
Cohesion: 0.13
Nodes (14): Anti-objectifs, API (Admin/Superuser + accès dépôt, comme les achats), Approches, Commandes fournisseurs — conception, Conception, Données (migration `0019_purchase_orders.sql`), Frontend (`features/purchases/`, `ManagerOnly`), Intention (+6 more)

### Community 115 - "tests/openapi.rs"
Cohesion: 0.21
Nodes (9): document(), collect_refs(), declared_routes(), documented_routes(), METHODS, openapi_covers_every_route(), openapi_file_is_up_to_date(), openapi_path_params_are_named() (+1 more)

### Community 116 - "settings_service.rs"
Cohesion: 0.22
Nodes (14): Currency, MarginSettings, SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin() (+6 more)

### Community 117 - "dto/transfer.rs"
Cohesion: 0.26
Nodes (7): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse

### Community 118 - "jwt.rs"
Cohesion: 0.19
Nodes (6): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET

### Community 119 - "import/stock.rs"
Cohesion: 0.21
Nodes (9): COLUMNS, EXAMPLE, Line, PACKAGING, QUANTITY, read_line(), REASON, SKU (+1 more)

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "device.ts"
Cohesion: 0.25
Nodes (13): remove(), save(), Device, DeviceState, getDevice(), isValidCashierLabel(), nextOfflineRef(), read() (+5 more)

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "api.ts"
Cohesion: 0.11
Nodes (25): Erreurs fréquentes, useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice(), AuthShell() (+17 more)

### Community 124 - "DashboardPage.tsx"
Cohesion: 0.14
Nodes (28): useSalesReport(), addDays(), change(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset (+20 more)

### Community 126 - "password.rs"
Cohesion: 0.17
Nodes (11): DUMMY_HASH, hash(), hash_sync(), hash_then_verify(), MAX_PASSWORD_LEN, MIN_PASSWORD_LEN, policy_rejects_short_password(), unknown_user_never_verifies() (+3 more)

### Community 127 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 128 - "useOffline.ts"
Cohesion: 0.20
Nodes (17): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, ApplySummary, BATCH_SIZE, exclusive(), nextDelay(), PushOutcome (+9 more)

### Community 129 - "models/sale.rs"
Cohesion: 0.25
Nodes (11): SaleResponse, PriceType, Mixed, Retail, Wholesale, Sale, SaleContainer, SaleLine (+3 more)

### Community 130 - "File Structure"
Cohesion: 0.17
Nodes (11): File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products`, Task 4: Types `customers` et `suppliers` (+3 more)

### Community 131 - "Trésorerie — conception"
Cohesion: 0.17
Nodes (11): Anti-objectifs, API (sous `/api/v1`), Approches, Hors périmètre (v1), Intention, Laissé au constructeur, Mise en service, Objectifs (+3 more)

### Community 132 - "pg-common.ps1"
Cohesion: 0.24
Nodes (3): Find-PgTool(), Get-DatabaseUrl(), Set-UrlDatabase()

### Community 133 - "MovementType"
Cohesion: 0.17
Nodes (11): MovementType, Adjustment, Inventory, Opening, Receipt, Sale, SaleCancel, SaleReturn (+3 more)

### Community 134 - "outbox.ts"
Cohesion: 0.17
Nodes (23): Task 10: Poste de caisse, garde-fous et indicateur, Task 9: Caisse sur l'instantané et encaissement hors ligne, openOfflineDb(), resetOfflineDb(), applyResults(), clearUserData(), countPending(), countPendingElsewhere() (+15 more)

### Community 135 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 136 - "devDependencies"
Cohesion: 0.06
Nodes (48): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-router@^8.5.3 (+40 more)

### Community 137 - "Review Focus"
Cohesion: 0.18
Nodes (10): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 3: Versements, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans (+2 more)

### Community 138 - "handlers/stock.rs"
Cohesion: 0.17
Nodes (14): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, MovementListParams, SoldView, StockListParams, StockView (+6 more)

### Community 139 - "depot_repo.rs"
Cohesion: 0.36
Nodes (6): find(), find_for_update(), insert(), list(), NewDepot, update()

### Community 140 - "models/purchase.rs"
Cohesion: 0.53
Nodes (5): Purchase, PurchaseLine, PurchaseSummary, Supplier, SupplierLedgerEntry

### Community 141 - "tests/purchase_orders.rs"
Cohesion: 0.44
Nodes (9): create_order(), order(), order_close_and_cancel(), order_create_list_get(), order_partial_receipts(), receive(), Setup, setup() (+1 more)

### Community 142 - "Review Focus"
Cohesion: 0.20
Nodes (9): Global Constraints, Review Focus, Task 1: Schéma, comptes, ajustements, journal, Task 2: Caisse ↔ coffre, Task 3: Transferts, Task 4: Dépenses et catégories, Task 6: Frontend — écrans, Task 7: Documentation (+1 more)

### Community 143 - "Design — synchronisation différentielle `GET /sync/pull`"
Cohesion: 0.17
Nodes (11): 1. Constat (vérifié dans le code), 2. Pièges à traiter avant tout code, 3. Périmètre, 4. Contrat, 5. Décisions à valider, 6. Ordre de construction (inchangé dans la chronologie), 7. Révisions à l'implémentation (étape 2), Côté frontend (plus tard, après validation backend) (+3 more)

### Community 144 - "tests/containers.rs"
Cohesion: 0.14
Nodes (13): Role, Admin, Staff, Superuser, containers_composition_and_balances(), dec(), get(), op() (+5 more)

### Community 145 - "audit.ts"
Cohesion: 0.27
Nodes (11): ACTION_LABEL, actionLabel(), CATEGORIES, Change, changes(), display(), ENTITY_LABEL, entityLabel() (+3 more)

### Community 146 - "handlers/commissions.rs"
Cohesion: 0.35
Nodes (6): MonthParams, list(), pay(), rates(), set_rate(), statement()

### Community 147 - "PasswordResetRequestView"
Cohesion: 0.28
Nodes (7): PasswordResetRequestView, list_reset_requests(), close(), insert_open(), list_open(), resolve_for_user(), list_reset_requests()

### Community 150 - "Alerte de marge minimale — conception"
Cohesion: 0.18
Nodes (10): Alerte de marge minimale — conception, Anti-objectifs, Approches, Décision de méthode de coût, Intention, Non-objectifs (v1), Objectifs, Questions ouvertes (+2 more)

### Community 151 - "report_service.rs"
Cohesion: 0.06
Nodes (68): ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesExportParams, SalesGroupBy, Day (+60 more)

### Community 153 - "tests/treasury.rs"
Cohesion: 0.42
Nodes (13): accounts(), bal(), code(), depot(), entry(), opening_admin_only(), opening_entry_sets_balance(), opening_refused_after_movement() (+5 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "handlers/transfers.rs"
Cohesion: 0.19
Nodes (5): create(), list(), create(), get(), list()

### Community 156 - "config/mod.rs"
Cohesion: 0.26
Nodes (6): Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.13
Nodes (14): CreditNoteListParams, CreditNoteResponse, get(), list(), pdf(), document(), get(), issue_for_return() (+6 more)

### Community 159 - "Devise de l'installation — conception courte"
Cohesion: 0.29
Nodes (6): Approches, Choix faits sans l'utilisateur (à vérifier), Devise de l'installation — conception courte, Hors périmètre, Intention, Règles

### Community 160 - ".oxlintrc.json"
Cohesion: 0.33
Nodes (5): plugins, rules, react/only-export-components, react/rules-of-hooks, $schema

### Community 161 - "restore.sh"
Cohesion: 0.70
Nodes (4): fail(), restore.sh script, sql(), url_for()

### Community 162 - "tests/customers.rs"
Cohesion: 0.39
Nodes (7): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id()

### Community 163 - "backup.sh"
Cohesion: 1.00
Nodes (3): fail(), log(), backup.sh script

### Community 165 - "Review Focus"
Cohesion: 0.29
Nodes (6): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale, Task 4: Écran « Devise » de l'Administration, documentation

### Community 169 - "Movement"
Cohesion: 0.44
Nodes (5): ActivityMovement, BalanceRow, Movement, SoldRow, StockItemRow

### Community 182 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 184 - "tests/purchases.rs"
Cohesion: 0.42
Nodes (6): dec(), pay(), purchase(), purchase_receipt_debt_and_payments(), setup(), supplier_crud_and_rights()

### Community 185 - "Ctx"
Cohesion: 0.07
Nodes (30): category(), cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity() (+22 more)

### Community 186 - "main.tsx"
Cohesion: 0.17
Nodes (10): react-dom@^19.3.1, App(), AppUpdate(), installSnapshotPurge(), purge(), purgeSnapshots(), queryClient, root (+2 more)

### Community 187 - "R"
Cohesion: 0.12
Nodes (38): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+30 more)

### Community 189 - "models/catalog.rs"
Cohesion: 0.28
Nodes (4): Category, Packaging, Product, Depot

### Community 190 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, lint, preview, test

### Community 191 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 200 - "src/openapi.rs"
Cohesion: 0.22
Nodes (3): API_PREFIX, ApiDoc, BearerAuth

### Community 201 - "tests/expenses.rs"
Cohesion: 0.54
Nodes (4): category(), expense(), expenses_flow(), safe_balance()

### Community 204 - "offline_schema.rs"
Cohesion: 0.52
Nodes (3): negative_stock_is_storable(), price_change_writes_history(), product()

## Knowledge Gaps
- **176 isolated node(s):** `Incoming`, `Outgoing`, `Mixed`, `Retail`, `Wholesale` (+171 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 992 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `treasury_service.rs` to `sale_return_service.rs`, `container_service.rs`, `AuthUser`, `treasury_repo.rs`, `sale_repo.rs`, `AppQuery`, `TreasuryPage.tsx`?**
  _High betweenness centrality (0.417) - this node is a cross-community bridge._
- **What connects `Incoming`, `Outgoing`, `Mixed` to the rest of the system?**
  _176 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.03935328517371861 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `TreasuryPage.tsx` to `treasury_service.rs`, `ErrorBox`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`?**
  _High betweenness centrality (0.417) - this node is a cross-community bridge._
- **Should `frontend/CLAUDE.md` be split into smaller, more focused modules?**
  _Cohesion score 0.07928913192071087 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `treasury_service.rs` to `purchase_service.rs`, `commission_service.rs`, `sync_service.rs`, `handlers/stock.rs`, `AppJson`, `export_service.rs`, `AppResult`, `handlers/sales.rs`, `handlers/commissions.rs`, `PasswordResetRequestView`, `handlers/treasury.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `handlers/transfers.rs`, `cash_service.rs`, `AppQuery`, `credit_note_service.rs`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `AuthUser`, `sale_service.rs`, `inventory_service.rs`, `AppQuery`, `products.rs`, `parties.rs`, `common.rs`, `accounting_service.rs`, `sale_repo.rs`, `account_service.rs`, `import/containers.rs`, `user_service.rs`, `quote_service.rs`, `report_export_service.rs`, `import_repo.rs`, `sync_service.rs`, `handlers/quotes.rs`, `handlers/purchase_orders.rs`, `AppError`, `import/mod.rs`, `common.rs`, `sale_return_service.rs`, `auth_service.rs`, `invoice_service.rs`, `settings_service.rs`, `jwt.rs`, `import/stock.rs`, `password.rs`?**
  _High betweenness centrality (0.241) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.027838598686268378 - nodes in this community are weakly interconnected._