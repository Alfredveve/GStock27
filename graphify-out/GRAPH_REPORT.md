# Graph Report - GStock27  (2026-12-17)

## Corpus Check
- 509 files · ~311,024 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5433 nodes · 19220 edges · 200 communities (178 shown, 22 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 672 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `004406f7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- ErrorBox
- queries.ts
- json
- user_service.rs
- TreasuryPage.tsx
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
- AppQuery
- unpack.rs
- handlers/treasury.rs
- audit.ts
- sale_return_service.rs
- accounting_export_service.rs
- StockPage.tsx
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- AppQuery
- import/mod.rs
- auth.ts
- sheet.rs
- CloseForm.tsx
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- container_service.rs
- tests/transfers.rs
- AuthUser
- sale_service.rs
- Button
- inventory_service.rs
- id_of
- models/accounting.rs
- template.rs
- audit_service.rs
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
- dto/treasury.rs
- purchase_repo.rs
- quote_repo.rs
- expense_repo.rs
- import/containers.rs
- dto/quote.rs
- quote_service.rs
- invoice_repo.rs
- handlers/invoices.rs
- import_repo.rs
- auth_service.rs
- GStock27
- dto/accounting.rs
- handlers/quotes.rs
- sale_return_service.rs
- handlers/purchase_orders.rs
- imports_containers.rs
- routes/mod.rs
- stock_negative.rs
- dependencies
- sync_pull_repo.rs
- MovementType
- user_repo.rs
- outbox.ts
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
- period.ts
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
- accounting_opening.rs
- imports_parties.rs
- DashboardPage.tsx
- invoice_service.rs
- SaleDetailPage.tsx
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
- Conception
- Comptabilité — conception
- api.ts
- account_service.rs
- models/customer.rs
- handlers/cash.rs
- accounts.rs
- sync.ts
- PriceType
- File Structure
- Trésorerie — conception
- pg-common.ps1
- MovementType
- password.rs
- api.rs
- devDependencies
- Review Focus
- handlers/stock.rs
- depot_repo.rs
- models/purchase.rs
- models/sale.rs
- Review Focus
- Design — synchronisation différentielle `GET /sync/pull`
- tests/containers.rs
- sync.test.ts
- dto/sync_pull.rs
- handlers/sync.rs
- models/inventory.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- serialize
- tests/treasury.rs
- PaymentMethod
- Movement
- package.json
- Routage économe en tokens
- credit_note_service.rs
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- config/mod.rs
- backup.sh
- Nettoyage des caches de compilation
- Review Focus
- tsconfig.json
- db.ts
- .claude/CLAUDE.md
- exploitation/SKILL.md
- gstock27-backend
- vite.config.ts
- Cell
- RowKind
- tests/purchases.rs
- Ctx
- privacy.test.ts
- R
- password_reset_repo.rs
- models/catalog.rs
- scripts
- Disposition UI/UX — GStock27
- handlers/transfers.rs
- Review Focus
- CLAUDE.md
- models/invoice.rs
- test-setup.ts
- src/openapi.rs

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 527 edges
2. `AppState` - 378 edges
3. `R` - 355 edges
4. `AuthUser` - 345 edges
5. `ErrorBox()` - 187 edges
6. `errorMessage()` - 187 edges
7. `Button()` - 182 edges
8. `formatMoney()` - 154 edges
9. `Ctx` - 148 edges
10. `useAuth` - 127 edges

## Surprising Connections (you probably didn't know these)
- `Task 6: Lecture « à régulariser » et traçabilité des ventes` --references--> `SaleResponse`  [INFERRED]
  docs/superpowers/plans/2026-12-11-offline-pos.md → frontend/src/api/types.ts
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts
- `Task 1: Migration et types `opening`` --references--> `ContainerMovementType`  [INFERRED]
  docs/superpowers/plans/2026-12-12-data-import.md → frontend/src/api/types.ts
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts

## Import Cycles
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`

## Communities (200 total, 22 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (130): Montants, Task 9: Caisse sur l'instantané et encaissement hors ligne, Task 4: Écran « Devise » de l'Administration, documentation, ConvertQuoteInput, CreateQuoteInput, useCompositions(), useConvertQuote(), useCreateQuote() (+122 more)

### Community 1 - "ErrorBox"
Cohesion: 0.07
Nodes (64): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+56 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (126): 0. Commandes, Erreurs fréquentes, Task 4: Frontend — logique et requêtes, Task 1 : Plan de comptes et affectations, Task 9: Écran « Reprise des données », AuditFilter, BalanceFilter, browserTz (+118 more)

### Community 3 - "json"
Cohesion: 0.08
Nodes (24): actions(), audit_log_rights_and_filters(), admin_sets_currency_and_it_is_audited(), get_currency_defaults_to_fcfa(), gnf(), put_currency_rejects_bad_denominations(), put_currency_requires_admin(), category() (+16 more)

### Community 4 - "user_service.rs"
Cohesion: 0.16
Nodes (20): ListParams, CreateUser, ResetPassword, UpdateUser, UserResponse, create(), get(), list() (+12 more)

### Community 5 - "TreasuryPage.tsx"
Cohesion: 0.09
Nodes (48): Fichiers modèles, Task 5: Frontend — types, requêtes, logique, invalidateTreasury(), useCancelExpense(), useCreateExpense(), useExpenseCategories(), useExpenses(), useExpenseSummary() (+40 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.07
Nodes (43): CreatePurchase, CreatePurchaseLine, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment (+35 more)

### Community 7 - "commission_service.rs"
Cohesion: 0.06
Nodes (47): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, PayCommission, SetCommissionRate, CommissionPayout, CommissionRate (+39 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.10
Nodes (35): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+27 more)

### Community 9 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 10 - "accounting_treasury.rs"
Cohesion: 0.12
Nodes (40): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+32 more)

### Community 11 - "ErrorBox"
Cohesion: 0.04
Nodes (161): downloadCreditNote(), nextOffset(), PurchaseOrderFilter, QuoteFilterStatus, SalesFilter, useAllContainers(), useAuditLogs(), useCancelInventory() (+153 more)

### Community 12 - "ErrorBox"
Cohesion: 0.04
Nodes (122): 1. Règle d'or : palette inchangée, ProductInput, useAddPackaging(), useAllDepots(), useCancelSale(), useCashMovement(), useCashSession(), useCatalogUpdated() (+114 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (40): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+32 more)

### Community 14 - "export_service.rs"
Cohesion: 0.07
Nodes (51): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, col_widths(), Column, column_header() (+43 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.09
Nodes (36): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType, Adjustment, CustomerOut, CustomerReturn (+28 more)

### Community 16 - "AppResult"
Cohesion: 0.09
Nodes (41): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, AppResult, change_password(), create() (+33 more)

### Community 17 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 18 - "AppQuery"
Cohesion: 0.13
Nodes (15): MonthParams, AppQuery, list(), pay(), rates(), set_rate(), statement(), get() (+7 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 21 - "audit.ts"
Cohesion: 0.29
Nodes (10): ACTION_LABEL, CATEGORIES, Change, changes(), display(), ENTITY_LABEL, entityLabel(), entityLink() (+2 more)

### Community 22 - "sale_return_service.rs"
Cohesion: 0.09
Nodes (19): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturnResponse, create() (+11 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.10
Nodes (38): BalanceExportParams, LedgerExportParams, ExportFormatParam, Pdf, Xlsx, StockExportParams, balance(), col() (+30 more)

### Community 24 - "StockPage.tsx"
Cohesion: 0.08
Nodes (41): AdjustmentInput, invalidateStock(), useProduct(), useProducts(), useSetThreshold(), useStockAdjust(), useStockItem(), useStockList() (+33 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.19
Nodes (10): Cursor, decode(), DEFAULT_LIMIT, encode(), is_full(), MAX_LIMIT, OVERLAP_SECS, Pos (+2 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.11
Nodes (50): auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account(), delete_mapping() (+42 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.10
Nodes (39): CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams, SessionResponse (+31 more)

### Community 29 - "AppQuery"
Cohesion: 0.11
Nodes (38): AccountView, CreateAccount, JournalParams, JournalView, MappingView, PeriodView, SetMapping, balance() (+30 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.08
Nodes (23): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+15 more)

### Community 31 - "auth.ts"
Cohesion: 0.05
Nodes (69): Task 3: Devise côté client (store, saisie, ticket, billetage), useCurrencySync(), useMe(), useResetRequests(), useStockActivity(), useUsers(), ActivityMovement, Me (+61 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (30): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+22 more)

### Community 33 - "CloseForm.tsx"
Cohesion: 0.17
Nodes (15): useCloseCashSession(), useSessionUpdated(), CashMovement, CashMovementType, Stepper(), CloseForm(), DifferenceBadge(), LABEL (+7 more)

### Community 34 - "with"
Cohesion: 0.05
Nodes (43): defaults, env, name, runs-on, services, steps, concurrency, cancel-in-progress (+35 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.12
Nodes (30): PackagingInfo, activity(), add_stock(), adjust(), Delta, ensure_active_depot(), factor(), list() (+22 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.12
Nodes (27): BalanceParams, ChecksParams, DraftLine, any_open(), balance(), check_balanced(), checks(), CLOSE_GRACE_MINUTES (+19 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.21
Nodes (17): add_balance(), balances_for(), balances_tx(), depot_is_active(), insert_movement(), item_tx(), ItemFilter, last_avg_cost() (+9 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.24
Nodes (34): bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage(), op() (+26 more)

### Community 39 - "container_service.rs"
Cohesion: 0.06
Nodes (52): BalancesResponse, CompositionIn, ContainerListParams, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse (+44 more)

### Community 40 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 41 - "AuthUser"
Cohesion: 0.09
Nodes (32): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+24 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.12
Nodes (24): cancel(), CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+16 more)

### Community 43 - "Button"
Cohesion: 0.06
Nodes (61): Task 6: Type `containers`, CreatePurchaseInput, CreatePurchaseOrderInput, NonCreditMethod, ReceivePurchaseOrderInput, useCreatePurchase(), useCreatePurchaseOrder(), useReceivePurchaseOrder() (+53 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.09
Nodes (35): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+27 more)

### Community 45 - "id_of"
Cohesion: 0.10
Nodes (34): cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup(), biere(), create_product_with_packagings() (+26 more)

### Community 46 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 47 - "template.rs"
Cohesion: 0.21
Nodes (4): XLSX_CONTENT_TYPE, csv(), csv_field(), xlsx_err()

### Community 48 - "audit_service.rs"
Cohesion: 0.19
Nodes (4): list(), AuditLogView, list(), token()

### Community 49 - "products.rs"
Cohesion: 0.11
Nodes (22): ProductKind, Product, Service, BARCODE_MAX, category_id(), Cells, Cells<'a>, check_group() (+14 more)

### Community 50 - "parties.rs"
Cohesion: 0.13
Nodes (27): ADDRESS, ADDRESS_MAX, BALANCE, CODE, CODE_MAX, columns(), CREDIT_LIMIT, CUSTOMER_COLUMNS (+19 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.14
Nodes (17): CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update(), DepotKind (+9 more)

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
Cohesion: 0.10
Nodes (25): AuditEntry, AuditFilter, insert(), list(), set_rate(), cancel(), accessible(), claim() (+17 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.18
Nodes (20): applicable_prices(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category(), insert_packaging(), insert_product() (+12 more)

### Community 60 - "dto/treasury.rs"
Cohesion: 0.18
Nodes (11): double_option(), CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening, ManualEntry (+3 more)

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
Cohesion: 0.13
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "dto/quote.rs"
Cohesion: 0.19
Nodes (9): CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled, Converted, Expired (+1 more)

### Community 66 - "quote_service.rs"
Cohesion: 0.17
Nodes (14): cancel(), convert(), create(), get(), list(), load(), lock_for_sale(), MANAGERS (+6 more)

### Community 67 - "invoice_repo.rs"
Cohesion: 0.27
Nodes (9): InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines(), list() (+1 more)

### Community 68 - "handlers/invoices.rs"
Cohesion: 0.23
Nodes (6): InvoiceListParams, IssueInvoice, get(), issue(), list(), pdf()

### Community 69 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 70 - "auth_service.rs"
Cohesion: 0.20
Nodes (10): BootstrapAdmin, LoginRequest, LoginResponse, MeResponse, ChangePassword, login(), me(), bootstrap_admin() (+2 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "dto/accounting.rs"
Cohesion: 0.11
Nodes (25): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksView, EntryView, JournalExportFormat, Csv (+17 more)

### Community 73 - "handlers/quotes.rs"
Cohesion: 0.31
Nodes (8): CancelQuote, ConvertQuote, cancel(), convert(), create(), created(), get(), list()

### Community 74 - "sale_return_service.rs"
Cohesion: 0.22
Nodes (13): SaleReturn, SaleReturnLine, find(), has_returns(), insert(), insert_line(), lines(), list_for_sale() (+5 more)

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

### Community 79 - "dependencies"
Cohesion: 0.12
Nodes (16): dependencies, clsx@^2.1.1, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-dom@^19.3.1, react-router@^8.5.3 (+8 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "user_repo.rs"
Cohesion: 0.17
Nodes (16): User, admin_exists(), delete(), depot_ids(), depot_ids_for(), depot_ids_tx(), find_by_id(), find_by_username() (+8 more)

### Community 83 - "outbox.ts"
Cohesion: 0.27
Nodes (13): Task 10: Poste de caisse, garde-fous et indicateur, openOfflineDb(), clearUserData(), countPending(), countPendingElsewhere(), countPendingForUser(), dismissRejected(), enqueueSale() (+5 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (29): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+21 more)

### Community 86 - "AppError"
Cohesion: 0.06
Nodes (30): AppError, AccountPending, BadRequest, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden, Database (+22 more)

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
Cohesion: 0.18
Nodes (10): Anti-objectifs (échec même si « ça marche »), Approches considérées, Caisse hors ligne — conception, Choix proposés par Claude (à vérifier), Décidé avec l'utilisateur, Hors périmètre, Intention, Laissé au développeur (+2 more)

### Community 91 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (12): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+4 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "period.ts"
Cohesion: 0.23
Nodes (13): addDays(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset, PRESETS, PREVIOUS_TEXT (+5 more)

### Community 95 - "import/mod.rs"
Cohesion: 0.15
Nodes (10): columns(), example(), file_hash(), ImportCtx, KEY_MAX, KEY_MIN, MAX_FILE_BYTES, process() (+2 more)

### Community 96 - "common.rs"
Cohesion: 0.14
Nodes (13): DEFAULT_LIMIT, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse(), patch() (+5 more)

### Community 97 - "purchase_order_service.rs"
Cohesion: 0.08
Nodes (33): Claim, claim(), New, Replay, store_response(), run(), create(), Finish (+25 more)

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

### Community 105 - "accounting_opening.rs"
Cohesion: 0.31
Nodes (11): an_entries(), an_entry_balanced(), an_entry_in_import_month(), CSV, dec(), depot(), full_import(), import() (+3 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "DashboardPage.tsx"
Cohesion: 0.09
Nodes (34): CreateTransferInput, useCreateTransfer(), useDashboard(), useDepots(), useSalesReport(), useStock(), Dashboard, Depot (+26 more)

### Community 108 - "invoice_service.rs"
Cohesion: 0.22
Nodes (11): InvoiceResponse, doc_party(), document(), get(), list(), load(), money_row(), not_found() (+3 more)

### Community 109 - "SaleDetailPage.tsx"
Cohesion: 0.07
Nodes (51): Task 5: Frontend — écrans, CreateSaleReturnInput, downloadInvoice(), useContainerOperation(), useContainers(), useCreateSaleReturn(), useCustomers(), useIssueInvoice() (+43 more)

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "Review Focus"
Cohesion: 0.17
Nodes (11): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 4: Prix hors ligne (historique 36 h) (+3 more)

### Community 113 - "Fichiers"
Cohesion: 0.17
Nodes (11): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock, Task 5 : Périodes et clôture (+3 more)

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
Cohesion: 0.16
Nodes (8): AuditListParams, CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse

### Community 118 - "jwt.rs"
Cohesion: 0.18
Nodes (6): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET

### Community 119 - "import/stock.rs"
Cohesion: 0.23
Nodes (10): COLUMNS, EXAMPLE, Line, PACKAGING, process(), QUANTITY, read_line(), REASON (+2 more)

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "Conception"
Cohesion: 0.20
Nodes (10): Task 3: Endpoint `sync/push` (ventes hors ligne), 1. Serveur — instantané, 2. Serveur — envoi, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation (+2 more)

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "api.ts"
Cohesion: 0.09
Nodes (30): useLogin(), useRegister(), useRequestPasswordReset(), App(), AppUpdate(), AuthField(), AuthHeading(), AuthNotice() (+22 more)

### Community 124 - "account_service.rs"
Cohesion: 0.20
Nodes (16): PasswordResetRequestCreate, RegisterRequest, RegisterResponse, dismiss_reset_request(), register(), reject_registration(), request_password_reset(), lock_and_count_pending() (+8 more)

### Community 126 - "handlers/cash.rs"
Cohesion: 0.41
Nodes (6): add_movement(), close(), current(), get(), list(), open()

### Community 127 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 128 - "sync.ts"
Cohesion: 0.23
Nodes (12): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, applyResults(), ApplySummary, BATCH_SIZE, exclusive(), PushOutcome (+4 more)

### Community 129 - "PriceType"
Cohesion: 0.33
Nodes (4): PriceType, Mixed, Retail, Wholesale

### Community 130 - "File Structure"
Cohesion: 0.15
Nodes (12): File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 1: Migration et types `opening`, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products` (+4 more)

### Community 131 - "Trésorerie — conception"
Cohesion: 0.17
Nodes (11): Anti-objectifs, API (sous `/api/v1`), Approches, Hors périmètre (v1), Intention, Laissé au constructeur, Mise en service, Objectifs (+3 more)

### Community 132 - "pg-common.ps1"
Cohesion: 0.24
Nodes (3): Find-PgTool(), Get-DatabaseUrl(), Set-UrlDatabase()

### Community 133 - "MovementType"
Cohesion: 0.17
Nodes (11): MovementType, Adjustment, Inventory, Opening, Receipt, Sale, SaleCancel, SaleReturn (+3 more)

### Community 134 - "password.rs"
Cohesion: 0.17
Nodes (11): DUMMY_HASH, hash(), hash_sync(), hash_then_verify(), MAX_PASSWORD_LEN, MIN_PASSWORD_LEN, policy_rejects_short_password(), unknown_user_never_verifies() (+3 more)

### Community 135 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 136 - "devDependencies"
Cohesion: 0.13
Nodes (15): devDependencies, jsdom@^31.0.1, oxlint@^1.94.0, @testing-library/react@^16.3.3, @types/node@^26.6.6, @types/react@^19.3.0, @types/react-dom@^19.3.0, vite@^8.4.0 (+7 more)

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

### Community 141 - "models/sale.rs"
Cohesion: 0.48
Nodes (7): SaleResponse, Sale, SaleContainer, SaleLine, SaleNames, SalePayment, SaleSummary

### Community 142 - "Review Focus"
Cohesion: 0.20
Nodes (9): Global Constraints, Review Focus, Task 1: Schéma, comptes, ajustements, journal, Task 2: Caisse ↔ coffre, Task 3: Transferts, Task 4: Dépenses et catégories, Task 6: Frontend — écrans, Task 7: Documentation (+1 more)

### Community 143 - "Design — synchronisation différentielle `GET /sync/pull`"
Cohesion: 0.17
Nodes (11): 1. Constat (vérifié dans le code), 2. Pièges à traiter avant tout code, 3. Périmètre, 4. Contrat, 5. Décisions à valider, 6. Ordre de construction (inchangé dans la chronologie), 7. Révisions à l'implémentation (étape 2), Côté frontend (plus tard, après validation backend) (+3 more)

### Community 144 - "tests/containers.rs"
Cohesion: 0.14
Nodes (13): Role, Admin, Staff, Superuser, containers_composition_and_balances(), dec(), get(), op() (+5 more)

### Community 145 - "sync.test.ts"
Cohesion: 0.24
Nodes (9): resetOfflineDb(), loadSnapshot(), saveSnapshot(), snapshotKey(), nextDelay(), refreshSnapshot(), applyAll(), json() (+1 more)

### Community 146 - "dto/sync_pull.rs"
Cohesion: 0.53
Nodes (8): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage

### Community 147 - "handlers/sync.rs"
Cohesion: 0.40
Nodes (4): SyncPullParams, pull(), push(), snapshot()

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

### Community 155 - "Movement"
Cohesion: 0.44
Nodes (5): ActivityMovement, BalanceRow, Movement, SoldRow, StockItemRow

### Community 156 - "package.json"
Cohesion: 0.22
Nodes (8): @fontsource-variable/manrope@^5.3.2, typescript@~7.0.2, name, private, type, version, @fontsource-variable/manrope, typescript

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.17
Nodes (11): CreditNoteListParams, CreditNoteResponse, document(), get(), issue_for_return(), list(), not_found(), pdf() (+3 more)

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
Cohesion: 0.33
Nodes (5): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale

### Community 169 - "db.ts"
Cohesion: 0.53
Nodes (7): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, OutboxItem, RejectedItem, StoredSnapshot

### Community 181 - "vite.config.ts"
Cohesion: 0.29
Nodes (6): @tailwindcss/vite@^4.3.5, vite-plugin-pwa@^2.0.0, @vitejs/plugin-react@^6.3.0, @tailwindcss/vite, vite-plugin-pwa, @vitejs/plugin-react

### Community 182 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 183 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

### Community 184 - "tests/purchases.rs"
Cohesion: 0.16
Nodes (11): dec(), pay(), purchase(), purchase_receipt_debt_and_payments(), setup(), supplier_crud_and_rights(), quote(), quote_prices_are_guaranteed_until_conversion() (+3 more)

### Community 185 - "Ctx"
Cohesion: 0.08
Nodes (29): category(), cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity() (+21 more)

### Community 186 - "privacy.test.ts"
Cohesion: 0.43
Nodes (5): installSnapshotPurge(), purge(), purgeSnapshots(), me, snap()

### Community 187 - "R"
Cohesion: 0.09
Nodes (44): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+36 more)

### Community 188 - "password_reset_repo.rs"
Cohesion: 0.28
Nodes (7): PasswordResetRequestView, list_reset_requests(), close(), insert_open(), list_open(), resolve_for_user(), list_reset_requests()

### Community 189 - "models/catalog.rs"
Cohesion: 0.30
Nodes (4): Category, Packaging, Product, Depot

### Community 190 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, lint, preview, test

### Community 191 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 192 - "handlers/transfers.rs"
Cohesion: 0.35
Nodes (3): create(), get(), list()

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 198 - "test-setup.ts"
Cohesion: 0.40
Nodes (4): fake-indexeddb@^6.2.9, @testing-library/jest-dom@^8.0.0, fake-indexeddb, @testing-library/jest-dom

### Community 200 - "src/openapi.rs"
Cohesion: 0.22
Nodes (3): API_PREFIX, ApiDoc, BearerAuth

## Knowledge Gaps
- **176 isolated node(s):** `Incoming`, `Outgoing`, `Mixed`, `Retail`, `Wholesale` (+171 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 992 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `AuthUser` to `purchase_order_service.rs`, `TreasuryPage.tsx`, `container_service.rs`, `AppJson`, `AppResult`, `treasury_repo.rs`, `sale_repo.rs`, `treasury_service.rs`, `AppQuery`?**
  _High betweenness centrality (0.413) - this node is a cross-community bridge._
- **What connects `Incoming`, `Outgoing`, `Mixed` to the rest of the system?**
  _176 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.037539033951232474 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `TreasuryPage.tsx` to `AuthUser`, `ErrorBox`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`?**
  _High betweenness centrality (0.411) - this node is a cross-community bridge._
- **Should `ErrorBox` be split into smaller, more focused modules?**
  _Cohesion score 0.07287687334704672 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `user_service.rs`, `purchase_service.rs`, `commission_service.rs`, `password.rs`, `sync_service.rs`, `handlers/stock.rs`, `AppJson`, `export_service.rs`, `handlers/sales.rs`, `AppQuery`, `handlers/sync.rs`, `handlers/treasury.rs`, `sale_return_service.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `cash_service.rs`, `AppQuery`, `import/mod.rs`, `credit_note_service.rs`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `AuthUser`, `sale_service.rs`, `inventory_service.rs`, `template.rs`, `audit_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `accounting_service.rs`, `sale_repo.rs`, `treasury_service.rs`, `password_reset_repo.rs`, `handlers/transfers.rs`, `import/containers.rs`, `quote_service.rs`, `handlers/invoices.rs`, `import_repo.rs`, `auth_service.rs`, `handlers/quotes.rs`, `handlers/purchase_orders.rs`, `AppError`, `import/mod.rs`, `common.rs`, `purchase_order_service.rs`, `invoice_service.rs`, `settings_service.rs`, `jwt.rs`, `import/stock.rs`, `account_service.rs`, `handlers/cash.rs`?**
  _High betweenness centrality (0.216) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.02917933130699088 - nodes in this community are weakly interconnected._