# Graph Report - GStock27  (2026-12-17)

## Corpus Check
- 509 files · ~311,324 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5430 nodes · 19225 edges · 208 communities (185 shown, 23 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 674 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `02564743`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- frontend/CLAUDE.md
- queries.ts
- sync_snapshot.rs
- AdminPage.tsx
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
- AuthUser
- DashboardPage.tsx
- unpack.rs
- handlers/treasury.rs
- purchase_order_repo.rs
- purchase_order_service.rs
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
- CustomerPage.tsx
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
- template.rs
- credit_note_service.rs
- products.rs
- parties.rs
- app
- common.rs
- accounting_service.rs
- accounting_close.rs
- Chart
- serialize
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- handlers/purchases.rs
- purchase_repo.rs
- quote_repo.rs
- expense_repo.rs
- import/containers.rs
- account_service.rs
- quote_service.rs
- invoice_repo.rs
- serialize
- import_repo.rs
- sync_service.rs
- GStock27
- Journal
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
- intoparams
- import/mod.rs
- common.rs
- purchase_order_service.rs
- sync_repo.rs
- imports_products.rs
- Reprise des données : import du catalogue et des soldes d'ouverture
- compilerOptions
- tests/sales.rs
- Commissions vendeurs — conception
- seed_scan.py
- frontend/CLAUDE.md
- imports_parties.rs
- auth_service.rs
- invoice_service.rs
- dto/purchase.rs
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
- users.rs
- models/customer.rs
- draw_row
- accounts.rs
- useOffline.ts
- PriceType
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
- NewTransferPage.tsx
- dto/sync_pull.rs
- handlers/sync.rs
- models/inventory.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- serialize
- tests/treasury.rs
- PaymentMethod
- password.rs
- Table
- Routage économe en tokens
- sale_return_service.rs
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- config/mod.rs
- backup.sh
- Nettoyage des caches de compilation
- Review Focus
- tsconfig.json
- user_service.rs
- .claude/CLAUDE.md
- exploitation/SKILL.md
- gstock27-backend
- PurchaseOrder
- Cell
- RowKind
- tests/purchases.rs
- Ctx
- main.tsx
- R
- services/margin.rs
- models/catalog.rs
- scripts
- Disposition UI/UX — GStock27
- password_reset_repo.rs
- Review Focus
- CLAUDE.md
- dependencies
- imports_schema.rs
- currency.rs
- src/openapi.rs
- tests/expenses.rs
- Role
- health.rs
- offline_schema.rs
- package.json
- vite.config.ts
- test-setup.ts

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
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts
- `Composants et état` --references--> `useMediaQuery()`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/useMediaQuery.ts
- `Composants à réutiliser plutôt que recoder` --references--> `Chips()`  [INFERRED]
  .claude/skills/bonnes-pratiques/tailwind.md → frontend/src/pages/SalesPage.tsx

## Import Cycles
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`

## Communities (208 total, 23 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (131): Montants, Task 9: Caisse sur l'instantané et encaissement hors ligne, ConvertQuoteInput, CreateQuoteInput, useCompositions(), useConvertQuote(), useCreateQuote(), useCreateSale() (+123 more)

### Community 1 - "frontend/CLAUDE.md"
Cohesion: 0.07
Nodes (65): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+57 more)

### Community 2 - "queries.ts"
Cohesion: 0.02
Nodes (149): 0. Commandes, Erreurs fréquentes, Task 1: Schéma, création, liste, détail, Task 4: Frontend — logique et requêtes, Task 1: Migration et types `opening`, API (Admin/Superuser + accès dépôt, comme les achats), AuditFilter, BalanceFilter (+141 more)

### Community 3 - "sync_snapshot.rs"
Cohesion: 0.44
Nodes (6): has_key(), shop(), snapshot_304_when_unchanged(), snapshot_includes_currency(), snapshot_lists_catalog_stock_customers(), snapshot_requires_depot_access()

### Community 4 - "AdminPage.tsx"
Cohesion: 0.09
Nodes (41): useAllDepots(), useCommissionRates(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useSaveUser(), useSetCommissionRate(), AdminUser (+33 more)

### Community 5 - "vitest"
Cohesion: 0.05
Nodes (58): Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useCashMovement(), useCloseCashSession(), useImportApply(), useImportCheck() (+50 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.12
Nodes (24): check_key(), conflict_key(), create(), create_inner(), d(), get(), get_supplier(), ledger() (+16 more)

### Community 7 - "commission_service.rs"
Cohesion: 0.05
Nodes (53): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, MonthParams, PayCommission, SetCommissionRate, list() (+45 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.16
Nodes (23): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+15 more)

### Community 9 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 10 - "accounting_treasury.rs"
Cohesion: 0.10
Nodes (45): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+37 more)

### Community 11 - "ErrorBox"
Cohesion: 0.06
Nodes (149): 1. Règle d'or : palette inchangée, downloadCreditNote(), downloadInvoice(), PurchaseOrderFilter, useAllContainers(), useCancelQuote(), useCancelSale(), useCashSession() (+141 more)

### Community 12 - "ErrorBox"
Cohesion: 0.05
Nodes (72): useAddPackaging(), useCatalog(), useCatalogUpdated(), useCategories(), useComposition(), useCreateProduct(), useMarginSettings(), useProduct() (+64 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (40): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+32 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (22): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, FONT_SIZE, glyph_units(), INK (+14 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.09
Nodes (36): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType, Adjustment, CustomerOut, CustomerReturn (+28 more)

### Community 16 - "AppResult"
Cohesion: 0.10
Nodes (32): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, AppResult, create(), get() (+24 more)

### Community 17 - "AuthUser"
Cohesion: 0.10
Nodes (14): CancelSale, cancel(), create(), get(), list(), create(), get(), list() (+6 more)

### Community 18 - "DashboardPage.tsx"
Cohesion: 0.14
Nodes (28): useSalesReport(), addDays(), change(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset (+20 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 21 - "purchase_order_repo.rs"
Cohesion: 0.20
Nodes (14): add_received(), find(), insert_line(), insert_order(), lines(), list(), lock(), Locked (+6 more)

### Community 22 - "purchase_order_service.rs"
Cohesion: 0.18
Nodes (16): create(), Finish, Cancel, Close, get(), load(), lock_for_receipt(), MANAGERS (+8 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.10
Nodes (36): ExportFormatParam, Pdf, Xlsx, StockExportParams, balance(), col(), csv_amount(), csv_escapes_semicolon() (+28 more)

### Community 24 - "TreasuryPage.tsx"
Cohesion: 0.09
Nodes (47): Fichiers modèles, Task 5: Frontend — types, requêtes, logique, invalidateTreasury(), useCancelExpense(), useCreateExpense(), useExpenseCategories(), useExpenses(), useExpenseSummary() (+39 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.17
Nodes (10): Cursor, decode(), DEFAULT_LIMIT, encode(), is_full(), MAX_LIMIT, OVERLAP_SECS, Pos (+2 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.11
Nodes (50): auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account(), delete_mapping() (+42 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.11
Nodes (34): CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams, SessionResponse (+26 more)

### Community 29 - "AppQuery"
Cohesion: 0.10
Nodes (38): AccountView, BalanceExportParams, CreateAccount, LedgerExportParams, MappingView, SetMapping, AppQuery, balance() (+30 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.08
Nodes (23): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+15 more)

### Community 31 - "Notifications.tsx"
Cohesion: 0.18
Nodes (18): useStockActivity(), ActivityMovement, StockMovementType, ACTIVITY_ICON, ActivityRow(), Notice, NotificationBell(), toneCls (+10 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (30): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+22 more)

### Community 33 - "CustomerPage.tsx"
Cohesion: 0.12
Nodes (27): Task 6: Type `containers`, useCustomer(), useCustomerLedger(), useCustomerPayment(), useSaveCustomer(), Customer, LedgerEntry, KpiCard() (+19 more)

### Community 34 - "with"
Cohesion: 0.05
Nodes (43): defaults, env, name, runs-on, services, steps, concurrency, cancel-in-progress (+35 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.12
Nodes (30): PackagingInfo, activity(), add_stock(), adjust(), Delta, ensure_active_depot(), factor(), list() (+22 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.07
Nodes (54): BalanceParams, BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksParams, ChecksView, EntryView (+46 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.15
Nodes (22): ActivityMovement, BalanceRow, Movement, SoldRow, StockItemRow, add_balance(), balances_for(), balances_tx() (+14 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.24
Nodes (34): bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage(), op() (+26 more)

### Community 39 - "container_service.rs"
Cohesion: 0.07
Nodes (49): BalancesResponse, CompositionIn, ContainerListParams, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse (+41 more)

### Community 40 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 41 - "AuthUser"
Cohesion: 0.10
Nodes (31): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+23 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.11
Nodes (23): CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS, get() (+15 more)

### Community 43 - "PurchaseFields.tsx"
Cohesion: 0.05
Nodes (82): Task 5: Frontend — écrans, AdjustmentInput, NonCreditMethod, StockSort, useCreatePurchase(), useCreatePurchaseOrder(), useCreateSaleReturn(), usePayCommission() (+74 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.09
Nodes (36): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+28 more)

### Community 45 - "id_of"
Cohesion: 0.07
Nodes (40): sell(), actions(), audit_log_rights_and_filters(), cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility() (+32 more)

### Community 46 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 47 - "template.rs"
Cohesion: 0.21
Nodes (4): XLSX_CONTENT_TYPE, csv(), csv_field(), xlsx_err()

### Community 48 - "credit_note_service.rs"
Cohesion: 0.13
Nodes (15): CreditNoteListParams, CreditNoteResponse, get(), list(), pdf(), document(), get(), issue_for_return() (+7 more)

### Community 49 - "products.rs"
Cohesion: 0.11
Nodes (22): ProductKind, Product, Service, BARCODE_MAX, category_id(), Cells, Cells<'a>, check_group() (+14 more)

### Community 50 - "parties.rs"
Cohesion: 0.13
Nodes (28): ADDRESS, ADDRESS_MAX, BALANCE, CODE, CODE_MAX, columns(), CREDIT_LIMIT, CUSTOMER_COLUMNS (+20 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.12
Nodes (18): ListParams, CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update() (+10 more)

### Community 53 - "accounting_service.rs"
Cohesion: 0.27
Nodes (20): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+12 more)

### Community 54 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 55 - "Chart"
Cohesion: 0.38
Nodes (4): category_default(), Chart, DepotInfo, TreasuryInfo

### Community 56 - "serialize"
Cohesion: 0.13
Nodes (16): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleResponse, SaleStatusParam, Cancelled (+8 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (24): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+16 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.10
Nodes (26): AuditEntry, AuditFilter, insert(), list(), set_rate(), optional_text(), finish(), accessible() (+18 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.18
Nodes (20): applicable_prices(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category(), insert_packaging(), insert_product() (+12 more)

### Community 60 - "handlers/purchases.rs"
Cohesion: 0.27
Nodes (12): CreateSupplier, UpdateSupplier, create(), create_supplier(), created_or_replayed(), get(), get_supplier(), ledger() (+4 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "expense_repo.rs"
Cohesion: 0.20
Nodes (15): CategoryTotal, ExpenseCategory, ExpenseView, cancel(), categories(), category(), current_month(), find() (+7 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.14
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "account_service.rs"
Cohesion: 0.18
Nodes (17): PasswordResetRequestCreate, RegisterRequest, RegisterResponse, dismiss_reset_request(), list_reset_requests(), register(), reject_registration(), request_password_reset() (+9 more)

### Community 66 - "quote_service.rs"
Cohesion: 0.17
Nodes (14): cancel(), convert(), create(), get(), list(), load(), lock_for_sale(), MANAGERS (+6 more)

### Community 67 - "invoice_repo.rs"
Cohesion: 0.18
Nodes (10): Invoice, InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines() (+2 more)

### Community 69 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 70 - "sync_service.rs"
Cohesion: 0.24
Nodes (10): applied(), apply(), audit_rejection(), etag(), group_links(), MAX_OPERATIONS, push(), rejected() (+2 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "Journal"
Cohesion: 0.22
Nodes (7): Journal, Ac, An, Bq, Ca, Od, Ve

### Community 73 - "handlers/quotes.rs"
Cohesion: 0.13
Nodes (17): CancelQuote, ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled (+9 more)

### Community 74 - "sale_return_service.rs"
Cohesion: 0.12
Nodes (19): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturn, SaleReturnLine (+11 more)

### Community 75 - "handlers/purchase_orders.rs"
Cohesion: 0.13
Nodes (21): ClosePurchaseOrder, CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived (+13 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.13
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
Cohesion: 0.20
Nodes (19): admin_exists(), delete(), depot_ids(), depot_ids_for(), depot_ids_tx(), find_by_id(), find_by_username(), find_for_update() (+11 more)

### Community 83 - "sync.test.ts"
Cohesion: 0.26
Nodes (11): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, resetOfflineDb(), applyAll(), json(), OutboxItem (+3 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (29): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+21 more)

### Community 86 - "AppError"
Cohesion: 0.06
Nodes (32): AppError, AccountPending, BadRequest, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden, Database (+24 more)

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

### Community 94 - "intoparams"
Cohesion: 0.15
Nodes (5): AuditListParams, list(), AuditLogView, list(), token()

### Community 95 - "import/mod.rs"
Cohesion: 0.18
Nodes (10): columns(), example(), file_hash(), ImportCtx, KEY_MAX, KEY_MIN, MAX_FILE_BYTES, process() (+2 more)

### Community 96 - "common.rs"
Cohesion: 0.08
Nodes (24): DEFAULT_LIMIT, double_option(), MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse() (+16 more)

### Community 97 - "purchase_order_service.rs"
Cohesion: 0.20
Nodes (9): create(), get(), list(), load(), MAX_LINE_QTY, MAX_LINES, not_found(), overflow() (+1 more)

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

### Community 105 - "frontend/CLAUDE.md"
Cohesion: 0.08
Nodes (44): Task 3: Devise côté client (store, saisie, ticket, billetage), useAuditLogs(), useCurrencySync(), useDashboard(), useImports(), useMe(), useResetRequests(), useUsers() (+36 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "auth_service.rs"
Cohesion: 0.20
Nodes (11): BootstrapAdmin, LoginRequest, LoginResponse, MeResponse, ChangePassword, change_password(), login(), me() (+3 more)

### Community 108 - "invoice_service.rs"
Cohesion: 0.13
Nodes (15): InvoiceResponse, get(), issue(), list(), pdf(), doc_party(), document(), get() (+7 more)

### Community 109 - "dto/purchase.rs"
Cohesion: 0.28
Nodes (7): CreatePurchase, CreatePurchaseLine, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment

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
Cohesion: 0.14
Nodes (13): Anti-objectifs, Approches, Commandes fournisseurs — conception, Conception, Données (migration `0019_purchase_orders.sql`), Frontend (`features/purchases/`, `ManagerOnly`), Intention, Laissé au développeur (+5 more)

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
Cohesion: 0.18
Nodes (6): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET

### Community 119 - "import/stock.rs"
Cohesion: 0.23
Nodes (10): COLUMNS, EXAMPLE, Line, PACKAGING, process(), QUANTITY, read_line(), REASON (+2 more)

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "device.ts"
Cohesion: 0.24
Nodes (14): Task 10: Poste de caisse, garde-fous et indicateur, remove(), save(), Device, DeviceState, getDevice(), isValidCashierLabel(), nextOfflineRef() (+6 more)

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "api.ts"
Cohesion: 0.14
Nodes (23): useChangePassword(), useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice(), AuthShell() (+15 more)

### Community 124 - "users.rs"
Cohesion: 0.25
Nodes (10): CreateUser, PasswordResetRequestView, ResetPassword, UpdateUser, UserResponse, create(), get(), list() (+2 more)

### Community 126 - "draw_row"
Cohesion: 0.42
Nodes (14): doc_header(), draw_header(), draw_notes(), draw_row(), first_body_top(), fit(), footer(), hline() (+6 more)

### Community 127 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 128 - "useOffline.ts"
Cohesion: 0.16
Nodes (20): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, applyResults(), ApplySummary, listRejected(), dismiss(), BATCH_SIZE (+12 more)

### Community 129 - "PriceType"
Cohesion: 0.33
Nodes (4): PriceType, Mixed, Retail, Wholesale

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
Cohesion: 0.26
Nodes (14): openOfflineDb(), clearUserData(), countPending(), countPendingElsewhere(), countPendingForUser(), dismissRejected(), enqueueSale(), listRejectedForDepot() (+6 more)

### Community 135 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 136 - "devDependencies"
Cohesion: 0.13
Nodes (15): devDependencies, jsdom@^31.0.1, oxlint@^1.94.0, @testing-library/react@^16.3.3, @types/node@^26.6.6, @types/react@^19.3.0, @types/react-dom@^19.3.0, typescript@~7.0.2 (+7 more)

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
Cohesion: 0.23
Nodes (9): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty(), dec(), inventory_lifecycle() (+1 more)

### Community 145 - "NewTransferPage.tsx"
Cohesion: 0.17
Nodes (16): CreateTransferInput, useCreateTransfer(), useDepots(), useStock(), Depot, useDepotLabel(), MAX_LINE_QTY, MAX_LINES (+8 more)

### Community 146 - "dto/sync_pull.rs"
Cohesion: 0.53
Nodes (8): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage

### Community 147 - "handlers/sync.rs"
Cohesion: 0.33
Nodes (6): SyncPullParams, SyncPush, SyncPushResponse, pull(), push(), snapshot()

### Community 150 - "Alerte de marge minimale — conception"
Cohesion: 0.18
Nodes (10): Alerte de marge minimale — conception, Anti-objectifs, Approches, Décision de méthode de coût, Intention, Non-objectifs (v1), Objectifs, Questions ouvertes (+2 more)

### Community 151 - "report_service.rs"
Cohesion: 0.07
Nodes (57): ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesExportParams, SalesGroupBy, Day (+49 more)

### Community 153 - "tests/treasury.rs"
Cohesion: 0.42
Nodes (13): accounts(), bal(), code(), depot(), entry(), opening_admin_only(), opening_entry_sets_balance(), opening_refused_after_movement() (+5 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "password.rs"
Cohesion: 0.18
Nodes (10): DUMMY_HASH, hash(), hash_sync(), hash_then_verify(), MAX_PASSWORD_LEN, MIN_PASSWORD_LEN, policy_rejects_short_password(), unknown_user_never_verifies() (+2 more)

### Community 156 - "Table"
Cohesion: 0.23
Nodes (13): col_widths(), Column, column_header(), columns_fit_between_margins(), DocHeader, money_column(), numeric_column(), page_size() (+5 more)

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "sale_return_service.rs"
Cohesion: 0.11
Nodes (18): SaleReturnResponse, create(), list(), Claim, claim(), New, Replay, store_response() (+10 more)

### Community 159 - "Devise de l'installation — conception courte"
Cohesion: 0.29
Nodes (6): Approches, Choix faits sans l'utilisateur (à vérifier), Devise de l'installation — conception courte, Hors périmètre, Intention, Règles

### Community 160 - ".oxlintrc.json"
Cohesion: 0.33
Nodes (5): plugins, rules, react/only-export-components, react/rules-of-hooks, $schema

### Community 161 - "restore.sh"
Cohesion: 0.70
Nodes (4): fail(), restore.sh script, sql(), url_for()

### Community 162 - "config/mod.rs"
Cohesion: 0.26
Nodes (6): Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 163 - "backup.sh"
Cohesion: 1.00
Nodes (3): fail(), log(), backup.sh script

### Community 165 - "Review Focus"
Cohesion: 0.29
Nodes (6): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale, Task 4: Écran « Devise » de l'Administration, documentation

### Community 169 - "user_service.rs"
Cohesion: 0.29
Nodes (9): validate_policy(), audit(), change_password(), create(), effective_depots(), FULL_NAME_MAX, get(), list() (+1 more)

### Community 181 - "PurchaseOrder"
Cohesion: 0.53
Nodes (3): OrderReceipt, PurchaseOrder, PurchaseOrderLine

### Community 182 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 183 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

### Community 184 - "tests/purchases.rs"
Cohesion: 0.42
Nodes (6): dec(), pay(), purchase(), purchase_receipt_debt_and_payments(), setup(), supplier_crud_and_rights()

### Community 185 - "Ctx"
Cohesion: 0.08
Nodes (28): commission_shop(), last_month_activity(), month_first(), move_sale(), rate_at(), sell_beer(), cash(), commission_cancel_next_month() (+20 more)

### Community 186 - "main.tsx"
Cohesion: 0.21
Nodes (8): App(), AppUpdate(), installSnapshotPurge(), purge(), purgeSnapshots(), queryClient, root, isAuthenticated()

### Community 187 - "R"
Cohesion: 0.09
Nodes (44): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+36 more)

### Community 188 - "services/margin.rs"
Cohesion: 0.30
Nodes (15): d(), effective_threshold(), exactly_at_threshold_is_not_below(), HUNDRED, is_below_threshold(), is_loss(), is_valid_threshold(), just_under_threshold_is_below() (+7 more)

### Community 189 - "models/catalog.rs"
Cohesion: 0.64
Nodes (3): Category, Packaging, Product

### Community 190 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, lint, preview, test

### Community 191 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 192 - "password_reset_repo.rs"
Cohesion: 0.50
Nodes (4): close(), insert_open(), list_open(), resolve_for_user()

### Community 193 - "Review Focus"
Cohesion: 0.29
Nodes (6): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 197 - "dependencies"
Cohesion: 0.12
Nodes (17): dependencies, clsx@^2.1.1, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-dom@^19.3.1, react-router@^8.5.3 (+9 more)

### Community 198 - "imports_schema.rs"
Cohesion: 0.57
Nodes (4): fixtures(), Fx, opening_container_party_rules(), opening_types_accepted()

### Community 199 - "currency.rs"
Cohesion: 0.54
Nodes (5): admin_sets_currency_and_it_is_audited(), get_currency_defaults_to_fcfa(), gnf(), put_currency_rejects_bad_denominations(), put_currency_requires_admin()

### Community 200 - "src/openapi.rs"
Cohesion: 0.22
Nodes (3): API_PREFIX, ApiDoc, BearerAuth

### Community 201 - "tests/expenses.rs"
Cohesion: 0.54
Nodes (4): category(), expense(), expenses_flow(), safe_balance()

### Community 202 - "Role"
Cohesion: 0.23
Nodes (5): Role, Admin, Staff, Superuser, User

### Community 204 - "offline_schema.rs"
Cohesion: 0.52
Nodes (3): negative_stock_is_storable(), price_change_writes_history(), product()

### Community 205 - "package.json"
Cohesion: 0.22
Nodes (8): @fontsource-variable/manrope@^5.3.2, vite@^8.4.0, name, private, type, version, @fontsource-variable/manrope, vite

### Community 206 - "vite.config.ts"
Cohesion: 0.29
Nodes (6): @tailwindcss/vite@^4.3.5, vite-plugin-pwa@^2.0.0, @vitejs/plugin-react@^6.3.0, @tailwindcss/vite, vite-plugin-pwa, @vitejs/plugin-react

### Community 207 - "test-setup.ts"
Cohesion: 0.40
Nodes (4): fake-indexeddb@^6.2.9, @testing-library/jest-dom@^8.0.0, fake-indexeddb, @testing-library/jest-dom

## Knowledge Gaps
- **176 isolated node(s):** `Incoming`, `Outgoing`, `Mixed`, `Retail`, `Wholesale` (+171 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 990 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `AuthUser` to `AppJson`, `AppResult`, `AuthUser`, `TreasuryPage.tsx`, `treasury_repo.rs`, `sale_repo.rs`, `treasury_service.rs`, `AppQuery`, `sale_return_service.rs`?**
  _High betweenness centrality (0.424) - this node is a cross-community bridge._
- **What connects `Incoming`, `Outgoing`, `Mixed` to the rest of the system?**
  _176 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.03813700086372999 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `TreasuryPage.tsx` to `AuthUser`, `ErrorBox`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`?**
  _High betweenness centrality (0.424) - this node is a cross-community bridge._
- **Should `frontend/CLAUDE.md` be split into smaller, more focused modules?**
  _Cohesion score 0.07407407407407407 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `purchase_service.rs`, `commission_service.rs`, `handlers/stock.rs`, `AppJson`, `export_service.rs`, `AuthUser`, `handlers/sync.rs`, `handlers/treasury.rs`, `purchase_order_service.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `password.rs`, `cash_service.rs`, `AppQuery`, `import/mod.rs`, `sale_return_service.rs`, `Table`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `AuthUser`, `user_service.rs`, `sale_service.rs`, `inventory_service.rs`, `template.rs`, `credit_note_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `accounting_service.rs`, `sale_repo.rs`, `treasury_service.rs`, `handlers/purchases.rs`, `import/containers.rs`, `account_service.rs`, `quote_service.rs`, `import_repo.rs`, `sync_service.rs`, `handlers/quotes.rs`, `health.rs`, `handlers/purchase_orders.rs`, `user_repo.rs`, `AppError`, `intoparams`, `import/mod.rs`, `common.rs`, `purchase_order_service.rs`, `auth_service.rs`, `invoice_service.rs`, `settings_service.rs`, `jwt.rs`, `import/stock.rs`, `users.rs`?**
  _High betweenness centrality (0.245) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.022484276729559747 - nodes in this community are weakly interconnected._