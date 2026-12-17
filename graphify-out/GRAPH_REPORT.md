# Graph Report - GStock27  (2026-12-17)

## Corpus Check
- 509 files · ~310,684 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5426 nodes · 19204 edges · 207 communities (182 shown, 25 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 672 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9f3581b3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- ErrorBox
- queries.ts
- json
- CommissionsPage.tsx
- handlers/customers.rs
- purchase_service.rs
- commission_service.rs
- sync_service.rs
- AccountRole
- accounting_treasury.rs
- ErrorBox
- AdminPage.tsx
- AppJson
- export_service.rs
- handlers/purchases.rs
- AppResult
- handlers/sales.rs
- DashboardPage.tsx
- unpack.rs
- handlers/treasury.rs
- purchase_order_repo.rs
- purchase_order_service.rs
- accounting_export_service.rs
- ProductPage.tsx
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
- money.ts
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
- serialize
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- handlers/purchases.rs
- purchase_repo.rs
- quote_repo.rs
- expense_repo.rs
- import/containers.rs
- handlers/containers.rs
- quote_service.rs
- invoice_repo.rs
- handlers/invoices.rs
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
- audit_repo.rs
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
- AuditPage.tsx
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
- account_service.rs
- models/customer.rs
- draw_row
- accounts.rs
- sync.ts
- PriceType
- File Structure
- Trésorerie — conception
- pg-common.ps1
- MovementType
- accounting_settings.rs
- api.rs
- package.json
- Review Focus
- handlers/stock.rs
- depot_repo.rs
- models/purchase.rs
- tests/purchase_orders.rs
- Review Focus
- Design — synchronisation différentielle `GET /sync/pull`
- tests/containers.rs
- dto/container.rs
- dto/sync_pull.rs
- handlers/sync.rs
- models/inventory.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- serialize
- tests/treasury.rs
- PaymentMethod
- ContainerMovementType
- Table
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
- ContainerMovement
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
- models/credit_note.rs
- models/catalog.rs
- scripts
- OfflineStatus.test.tsx
- handlers/transfers.rs
- Review Focus
- CLAUDE.md
- models/invoice.rs
- frontend/CLAUDE.md
- currency.rs
- src/openapi.rs
- tests/expenses.rs
- Role
- health.rs
- models/depot.rs
- SyncStatus
- styled_width_mm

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
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts
- `Composants et état` --references--> `useMediaQuery()`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/useMediaQuery.ts
- `Frontend (`features/purchases/`, `ManagerOnly`)` --references--> `useCashOut()`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/features/cash/useCashOut.ts

## Import Cycles
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`

## Communities (207 total, 25 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (111): Task 3: Endpoint `sync/push` (ventes hors ligne), Task 9: Caisse sur l'instantané et encaissement hors ligne, 2. Serveur — envoi, ConvertQuoteInput, CreateQuoteInput, useCompositions(), useConvertQuote(), useCreateQuote() (+103 more)

### Community 1 - "ErrorBox"
Cohesion: 0.04
Nodes (151): Fichiers modèles, Task 5: Frontend — types, requêtes, logique, Task 8 : Écrans Comptabilité, downloadJournal(), downloadLedger(), invalidateAccounting(), invalidateTreasury(), journalQuery() (+143 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (123): 0. Commandes, Task 4: Frontend — logique et requêtes, Task 1: Migration et types `opening`, AuditFilter, BalanceFilter, balanceQuery(), browserTz, cashKeys (+115 more)

### Community 3 - "json"
Cohesion: 0.09
Nodes (21): actions(), audit_log_rights_and_filters(), exports_mention_currency(), sales_and_stock_exports(), fixtures(), Fx, opening_container_party_rules(), opening_types_accepted() (+13 more)

### Community 4 - "CommissionsPage.tsx"
Cohesion: 0.17
Nodes (23): useCommissionRates(), useCommissions(), useCommissionStatement(), usePayCommission(), useSetCommissionRate(), CommissionRow, CommissionStatement, currentMonth() (+15 more)

### Community 5 - "handlers/customers.rs"
Cohesion: 0.19
Nodes (11): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, create(), get(), ledger() (+3 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.13
Nodes (22): check_key(), conflict_key(), create(), create_inner(), d(), get(), get_supplier(), ledger() (+14 more)

### Community 7 - "commission_service.rs"
Cohesion: 0.05
Nodes (53): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, MonthParams, PayCommission, SetCommissionRate, list() (+45 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.20
Nodes (19): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+11 more)

### Community 9 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 10 - "accounting_treasury.rs"
Cohesion: 0.12
Nodes (40): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+32 more)

### Community 11 - "ErrorBox"
Cohesion: 0.04
Nodes (151): 1. Règle d'or : palette inchangée, downloadCreditNote(), downloadInvoice(), nextOffset(), PurchaseOrderFilter, useAllContainers(), useCancelInventory(), useCashSessionById() (+143 more)

### Community 12 - "AdminPage.tsx"
Cohesion: 0.11
Nodes (33): useAllDepots(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useSaveUser(), AdminUser, DepotDetail, PasswordResetRequest (+25 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (38): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+30 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (21): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, DocHeader, FONT_SIZE, INK (+13 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.18
Nodes (22): ContainerBalance, add_composition(), add_customer(), add_empty(), add_supplier(), clear_composition(), composition_for(), customer_balances() (+14 more)

### Community 16 - "AppResult"
Cohesion: 0.06
Nodes (54): required_text(), SaleReturnResponse, AppResult, create(), list(), insert(), ensure_party_code_editable(), create_category() (+46 more)

### Community 17 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 18 - "DashboardPage.tsx"
Cohesion: 0.15
Nodes (20): useDashboard(), useSalesReport(), Dashboard, DashboardPage, KpiCard(), change(), api, chartNumber() (+12 more)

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
Nodes (18): create(), Finish, finish(), Cancel, Close, get(), list(), load() (+10 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.10
Nodes (39): BalanceExportParams, LedgerExportParams, ExportFormatParam, Pdf, Xlsx, balance(), col(), csv_amount() (+31 more)

### Community 24 - "ProductPage.tsx"
Cohesion: 0.12
Nodes (33): ProductInput, useAddPackaging(), useCatalogUpdated(), useComposition(), useProduct(), useSetComposition(), useUpdatePackaging(), useUpdateProduct() (+25 more)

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
Cohesion: 0.09
Nodes (42): AccountView, CreateAccount, MappingView, SetMapping, StockExportParams, AppQuery, balance(), checks() (+34 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.08
Nodes (23): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+15 more)

### Community 31 - "auth.ts"
Cohesion: 0.09
Nodes (38): Task 3: Devise côté client (store, saisie, ticket, billetage), useCurrencySync(), useMe(), useResetRequests(), useStockActivity(), useUsers(), ActivityMovement, StockMovement (+30 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (30): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+22 more)

### Community 33 - "CloseForm.tsx"
Cohesion: 0.16
Nodes (16): useCloseCashSession(), useSessionUpdated(), CashMovement, CashMovementType, Stepper(), CloseForm(), DifferenceBadge(), LABEL (+8 more)

### Community 34 - "with"
Cohesion: 0.05
Nodes (43): defaults, env, name, runs-on, services, steps, concurrency, cancel-in-progress (+35 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.13
Nodes (30): PackagingInfo, activity(), add_stock(), adjust(), Delta, ensure_active_depot(), factor(), list() (+22 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.08
Nodes (53): BalanceParams, BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksParams, ChecksView, EntryView (+45 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.15
Nodes (22): ActivityMovement, BalanceRow, Movement, SoldRow, StockItemRow, add_balance(), balances_for(), balances_tx() (+14 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.24
Nodes (34): bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage(), op() (+26 more)

### Community 39 - "container_service.rs"
Cohesion: 0.11
Nodes (28): BalancesResponse, apply_deltas(), ApplyCtx, balances(), ContainerDelta, customer_balances(), deltas_for(), depot_balances() (+20 more)

### Community 40 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 41 - "AuthUser"
Cohesion: 0.11
Nodes (31): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+23 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.13
Nodes (21): CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS, line_total() (+13 more)

### Community 43 - "money.ts"
Cohesion: 0.03
Nodes (129): Montants, Erreurs fréquentes, Task 5: Frontend — écrans, Task 6: Type `containers`, AdjustmentInput, CreatePurchaseInput, CreatePurchaseOrderInput, NonCreditMethod (+121 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.09
Nodes (35): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+27 more)

### Community 45 - "id_of"
Cohesion: 0.12
Nodes (26): sell(), cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup(), biere() (+18 more)

### Community 46 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 47 - "template.rs"
Cohesion: 0.21
Nodes (4): XLSX_CONTENT_TYPE, csv(), csv_field(), xlsx_err()

### Community 48 - "audit_service.rs"
Cohesion: 0.15
Nodes (5): AuditListParams, list(), AuditLogView, list(), token()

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
Cohesion: 0.13
Nodes (16): ListParams, CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update() (+8 more)

### Community 53 - "accounting_service.rs"
Cohesion: 0.29
Nodes (18): DraftEntry, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range(), opening_entries() (+10 more)

### Community 54 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 55 - "Chart"
Cohesion: 0.31
Nodes (6): AccountRef, category_default(), Chart, DepotInfo, TreasuryInfo, method_account()

### Community 56 - "serialize"
Cohesion: 0.13
Nodes (17): LoginResponse, MeResponse, CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleResponse (+9 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (24): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+16 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.15
Nodes (18): accessible(), claim(), DEFAULT_LIMIT, Entry, key_of(), list_accounts(), MANAGERS, manual_entry() (+10 more)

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

### Community 65 - "handlers/containers.rs"
Cohesion: 0.28
Nodes (11): ContainerListParams, create(), customer_balances(), depot_balances(), get_composition(), list(), movements(), operate() (+3 more)

### Community 66 - "quote_service.rs"
Cohesion: 0.16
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

### Community 82 - "audit_repo.rs"
Cohesion: 0.05
Nodes (53): BootstrapAdmin, LoginRequest, ChangePassword, change_password(), login(), me(), SessionUser, User (+45 more)

### Community 83 - "outbox.ts"
Cohesion: 0.13
Nodes (31): Task 10: Poste de caisse, garde-fous et indicateur, Task 8: Moteur de synchronisation et connectivité, OfflineSale, SyncError, SyncSnapshot, OfflineSchema, openOfflineDb(), resetOfflineDb() (+23 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.08
Nodes (22): Agents et sous-agents, API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal), Borrowing (emprunt) et lifetimes, Couches (sens unique), Erreurs, Handler, Migrations, Montants et nombres (+14 more)

### Community 86 - "AppError"
Cohesion: 0.07
Nodes (30): AppError, AccountPending, BadRequest, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden, Database (+22 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.25
Nodes (10): CustomerFilter, find(), insert(), ledger(), list(), lock(), NewCustomer, NewEntry (+2 more)

### Community 88 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 89 - "static_files.rs"
Cohesion: 0.19
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (17): 1. Serveur — instantané, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche »), Approches considérées (+9 more)

### Community 91 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (12): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+4 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.26
Nodes (9): CreditNoteLine, CreditNoteFilter, find(), insert(), insert_line(), lines(), list(), NewCreditNote (+1 more)

### Community 94 - "period.ts"
Cohesion: 0.23
Nodes (13): addDays(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset, PRESETS, PREVIOUS_TEXT (+5 more)

### Community 95 - "import/mod.rs"
Cohesion: 0.18
Nodes (10): columns(), example(), file_hash(), ImportCtx, KEY_MAX, KEY_MIN, MAX_FILE_BYTES, process() (+2 more)

### Community 96 - "common.rs"
Cohesion: 0.08
Nodes (24): DEFAULT_LIMIT, double_option(), MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse() (+16 more)

### Community 97 - "purchase_order_service.rs"
Cohesion: 0.14
Nodes (14): Claim, claim(), New, Replay, store_response(), create(), get(), list() (+6 more)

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

### Community 107 - "AuditPage.tsx"
Cohesion: 0.09
Nodes (33): CreateTransferInput, useAuditLogs(), useCreateTransfer(), useDepots(), useStock(), AuditLog, Depot, ACTION_LABEL (+25 more)

### Community 108 - "invoice_service.rs"
Cohesion: 0.22
Nodes (11): InvoiceResponse, doc_party(), document(), get(), list(), load(), money_row(), not_found() (+3 more)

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
Cohesion: 0.18
Nodes (10): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 4: Prix hors ligne (historique 36 h) (+2 more)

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
Cohesion: 0.23
Nodes (10): COLUMNS, EXAMPLE, Line, PACKAGING, process(), QUANTITY, read_line(), REASON (+2 more)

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
Cohesion: 0.16
Nodes (21): useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice(), AuthShell(), RequireAuth() (+13 more)

### Community 124 - "account_service.rs"
Cohesion: 0.10
Nodes (30): CreateUser, PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse, ResetPassword, UpdateUser, UserResponse (+22 more)

### Community 126 - "draw_row"
Cohesion: 0.42
Nodes (13): doc_header(), draw_notes(), draw_row(), first_body_top(), fit(), footer(), hline(), rect() (+5 more)

### Community 127 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 128 - "sync.ts"
Cohesion: 0.20
Nodes (16): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, ApplySummary, pendingFor(), BATCH_SIZE, exclusive(), nextDelay() (+8 more)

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

### Community 134 - "accounting_settings.rs"
Cohesion: 0.33
Nodes (10): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+2 more)

### Community 135 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 136 - "package.json"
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
Cohesion: 0.47
Nodes (6): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty()

### Community 145 - "dto/container.rs"
Cohesion: 0.33
Nodes (8): CompositionIn, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse, SetComposition, UpdateContainer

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
Cohesion: 0.06
Nodes (68): ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesExportParams, SalesGroupBy, Day (+60 more)

### Community 153 - "tests/treasury.rs"
Cohesion: 0.42
Nodes (13): accounts(), bal(), code(), depot(), entry(), opening_admin_only(), opening_entry_sets_balance(), opening_refused_after_movement() (+5 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "ContainerMovementType"
Cohesion: 0.17
Nodes (10): ContainerMovementType, Adjustment, CustomerOut, CustomerReturn, DepositRefund, Exchange, Opening, SaleCancel (+2 more)

### Community 156 - "Table"
Cohesion: 0.32
Nodes (12): col_widths(), Column, column_header(), columns_fit_between_margins(), draw_header(), money_column(), numeric_column(), page_size() (+4 more)

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.12
Nodes (13): CreditNoteListParams, CreditNoteResponse, get(), list(), pdf(), document(), get(), issue_for_return() (+5 more)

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

### Community 169 - "ContainerMovement"
Cohesion: 0.47
Nodes (4): CompositionItem, Container, ContainerMovement, ContainerMovementView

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
Cohesion: 0.12
Nodes (14): dec(), inventory_lifecycle(), line(), dec(), pay(), purchase(), purchase_receipt_debt_and_payments(), setup() (+6 more)

### Community 185 - "Ctx"
Cohesion: 0.10
Nodes (22): cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity(), month_first() (+14 more)

### Community 186 - "main.tsx"
Cohesion: 0.17
Nodes (10): react-dom@^19.3.1, App(), AppUpdate(), installSnapshotPurge(), purge(), purgeSnapshots(), queryClient, root (+2 more)

### Community 187 - "R"
Cohesion: 0.12
Nodes (34): R, admin_lockout_guards(), change_own_password(), depot_crud_as_admin(), depot_validation_errors(), staff_is_scoped_to_its_depots(), user_crud_and_login(), admin_sets_global_margin_and_it_is_audited() (+26 more)

### Community 189 - "models/catalog.rs"
Cohesion: 0.64
Nodes (3): Category, Packaging, Product

### Community 190 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, lint, preview, test

### Community 191 - "OfflineStatus.test.tsx"
Cohesion: 0.21
Nodes (12): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27, logoutBlockReason() (+4 more)

### Community 192 - "handlers/transfers.rs"
Cohesion: 0.35
Nodes (3): create(), get(), list()

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 198 - "frontend/CLAUDE.md"
Cohesion: 0.05
Nodes (54): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Task 9: Écran « Reprise des données » (+46 more)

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
Cohesion: 0.29
Nodes (4): Role, Admin, Staff, Superuser

### Community 205 - "SyncStatus"
Cohesion: 0.50
Nodes (4): SyncStatus, Applied, AppliedWithShortage, Rejected

### Community 206 - "styled_width_mm"
Cohesion: 0.50
Nodes (4): glyph_units(), long_text_is_truncated(), styled_width_mm(), text_width_mm()

## Knowledge Gaps
- **176 isolated node(s):** `Incoming`, `Outgoing`, `Mixed`, `Retail`, `Wholesale` (+171 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 990 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **25 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `AppResult` to `purchase_order_service.rs`, `ErrorBox`, `AuthUser`, `treasury_repo.rs`, `sale_repo.rs`, `treasury_service.rs`, `AppQuery`?**
  _High betweenness centrality (0.459) - this node is a cross-community bridge._
- **What connects `Incoming`, `Outgoing`, `Mixed` to the rest of the system?**
  _176 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.042866461653154414 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `ErrorBox` to `AppResult`, `ErrorBox`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`?**
  _High betweenness centrality (0.458) - this node is a cross-community bridge._
- **Should `ErrorBox` be split into smaller, more focused modules?**
  _Cohesion score 0.03984924623115578 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `handlers/customers.rs`, `purchase_service.rs`, `commission_service.rs`, `handlers/stock.rs`, `AppJson`, `export_service.rs`, `handlers/sales.rs`, `handlers/sync.rs`, `handlers/treasury.rs`, `purchase_order_service.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `cash_service.rs`, `AppQuery`, `import/mod.rs`, `credit_note_service.rs`, `Table`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `AuthUser`, `sale_service.rs`, `inventory_service.rs`, `template.rs`, `audit_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `accounting_service.rs`, `sale_repo.rs`, `treasury_service.rs`, `handlers/purchases.rs`, `handlers/transfers.rs`, `handlers/containers.rs`, `import/containers.rs`, `quote_service.rs`, `handlers/invoices.rs`, `import_repo.rs`, `sync_service.rs`, `handlers/quotes.rs`, `health.rs`, `handlers/purchase_orders.rs`, `audit_repo.rs`, `AppError`, `import/mod.rs`, `common.rs`, `purchase_order_service.rs`, `invoice_service.rs`, `settings_service.rs`, `jwt.rs`, `import/stock.rs`, `account_service.rs`?**
  _High betweenness centrality (0.225) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.02712859659424545 - nodes in this community are weakly interconnected._