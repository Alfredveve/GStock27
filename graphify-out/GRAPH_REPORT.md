# Graph Report - GStock27  (2026-12-30)

## Corpus Check
- 555 files · ~336,498 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5788 nodes · 20847 edges · 207 communities (188 shown, 19 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 712 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d658ef37`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- LedgerTab.tsx
- queries.ts
- json
- quote_service.rs
- vitest
- purchase_service.rs
- accounting_service.rs
- sync_service.rs
- lib/api.ts
- Ctx
- report_repo.rs
- money.ts
- AppJson
- export_service.rs
- handlers/purchases.rs
- customer_service.rs
- Ctx
- errorMessage
- unpack.rs
- AppState
- dto/quote.rs
- AccountRole
- accounting_export_service.rs
- dto/accounting.rs
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- accounting_chart.rs
- import/mod.rs
- stock.ts
- sheet.rs
- handlers/purchase_orders.rs
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- AuthUser
- tests/containers.rs
- handlers/audit.rs
- sale_service.rs
- react
- inventory_service.rs
- accounting_close.rs
- tests/purchases.rs
- sync.ts
- package.json
- products.rs
- parties.rs
- app
- common.rs
- user_service.rs
- handlers/treasury.rs
- Button
- dto/sale.rs
- sale_repo.rs
- required_text
- catalog_repo.rs
- dto/report.rs
- purchase_repo.rs
- quote_repo.rs
- AdminPage.tsx
- import/containers.rs
- extract.rs
- accounts.rs
- models/accounting.rs
- audit.ts
- AppQuery
- account_service.rs
- GStock27
- dto/quote.rs
- dependencies
- dto/treasury.rs
- handlers/sales.rs
- imports_containers.rs
- routes/mod.rs
- import_repo.rs
- device.ts
- sync_pull_repo.rs
- MovementType
- notification_service.rs
- commission_service.rs
- compilerOptions
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- AppError
- customer_repo.rs
- period.ts
- invoice_repo.rs
- Caisse hors ligne — conception
- models/sale.rs
- CashMovementType
- credit_note_repo.rs
- serialize
- outbox.test.ts
- common.rs
- sale_return_repo.rs
- handlers/reports.rs
- imports_products.rs
- Reprise des données : import du catalogue et des soldes d'ouverture
- compilerOptions
- tests/sales.rs
- Commissions vendeurs — conception
- seed_scan.py
- report_export_service.rs
- imports_parties.rs
- commission_repo.rs
- receivable_repo.rs
- dto/sale_return.rs
- imports_stock.rs
- tests/stock.rs
- tests/sale_returns.rs
- app
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- 2. Feuille de route vers l'achèvement
- jwt.rs
- outbox.ts
- container_flows.rs
- dto/transfer.rs
- Comptabilité — conception
- treasury_repo.rs
- accounting_stock_check.rs
- models/customer.rs
- Review Focus
- path
- inventory_repo.rs
- run
- File Structure
- Trésorerie — conception
- pg-common.ps1
- Design — synchronisation différentielle `GET /sync/pull`
- sync.test.ts
- sale_return_service.rs
- import/mod.rs
- Review Focus
- imports_schema.rs
- depot_repo.rs
- models/purchase.rs
- tests/purchase_orders.rs
- Review Focus
- postgres
- stock_depots.rs
- receivable_service.rs
- Table
- notification_repo.rs
- draw_row
- Alerte de marge minimale — conception
- report_service.rs
- models/transfer.rs
- id_of
- PaymentMethod
- template.rs
- ci.yml
- Routage économe en tokens
- Notifications.test.tsx
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- stock_totals.rs
- backup.sh
- Nettoyage des caches de compilation
- Review Focus
- tsconfig.json
- api.rs
- .claude/CLAUDE.md
- helpers/api.ts
- gstock27-backend
- models/catalog.rs
- backend
- frontend-audit
- main.tsx
- on
- R
- static_files.rs
- walkIn.ts
- Fichiers
- CustomerPage.tsx
- Cell
- config/mod.rs
- models/quote.rs
- src/openapi.rs
- invoice_service.rs
- Disposition UI/UX — GStock27
- Review Focus
- CLAUDE.md
- vite.config.ts
- PriceType
- tests/transfers.rs
- tests/cash.rs
- models/inventory.rs
- sync_snapshot.rs
- scripts
- RowKind

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 559 edges
2. `AppState` - 406 edges
3. `R` - 404 edges
4. `AuthUser` - 371 edges
5. `ErrorBox()` - 202 edges
6. `errorMessage()` - 202 edges
7. `Button()` - 197 edges
8. `Ctx` - 172 edges
9. `formatMoney()` - 164 edges
10. `id_of()` - 152 edges

## Surprising Connections (you probably didn't know these)
- `Task 6: Lecture « à régulariser » et traçabilité des ventes` --references--> `SaleResponse`  [INFERRED]
  docs/superpowers/plans/2026-12-11-offline-pos.md → frontend/src/api/types.ts
- `2. Serveur — envoi` --references--> `CreateSale`  [INFERRED]
  docs/superpowers/specs/2026-12-11-offline-pos-design.md → frontend/src/api/types.ts
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts
- `Frontend (`features/purchases/`, `ManagerOnly`)` --references--> `useCashOut()`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/features/cash/useCashOut.ts

## Import Cycles
- 1-file cycle: `backend/src/repositories/catalog_repo.rs -> backend/src/repositories/catalog_repo.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`

## Communities (207 total, 19 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (122): Task 9: Caisse sur l'instantané et encaissement hors ligne, ConvertQuoteInput, CreateQuoteInput, useCancelQuote(), useCompositions(), useConvertQuote(), useCreateQuote(), useCreateSale() (+114 more)

### Community 1 - "LedgerTab.tsx"
Cohesion: 0.08
Nodes (62): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+54 more)

### Community 2 - "queries.ts"
Cohesion: 0.02
Nodes (142): 0. Commandes, Task 4: Frontend — logique et requêtes, Task 1 : Plan de comptes et affectations, Task 1: Migration et types `opening`, AuditFilter, BalanceFilter, browserTz, cashKeys (+134 more)

### Community 3 - "json"
Cohesion: 0.06
Nodes (30): actions(), audit_log_rights_and_filters(), category(), expense(), expenses_flow(), safe_balance(), dec(), inventory_lifecycle() (+22 more)

### Community 4 - "quote_service.rs"
Cohesion: 0.07
Nodes (30): Claim, claim(), New, Replay, store_response(), pay(), pay(), cancel() (+22 more)

### Community 5 - "vitest"
Cohesion: 0.04
Nodes (93): Task 3: Devise côté client (store, saisie, ticket, billetage), Task 4: Écran « Devise » de l'Administration, documentation, Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useCurrencySync(), useImportApply() (+85 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.06
Nodes (61): CreatePurchase, CreatePurchaseLine, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment (+53 more)

### Community 7 - "accounting_service.rs"
Cohesion: 0.18
Nodes (25): DraftEntry, AccountRef, category_default(), Chart, DepotInfo, TreasuryInfo, COUNTER, draft() (+17 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.06
Nodes (56): default_price_type(), OfflineSale, OfflineSaleLine, SyncPullParams, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer (+48 more)

### Community 9 - "lib/api.ts"
Cohesion: 0.10
Nodes (31): Erreurs fréquentes, useChangePassword(), useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice() (+23 more)

### Community 10 - "Ctx"
Cohesion: 0.09
Nodes (52): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+44 more)

### Community 11 - "report_repo.rs"
Cohesion: 0.20
Nodes (25): CountAmount, MethodTotal, ReportRow, ReturnTotals, StockTotals, TodoCounts, TopProduct, customer_containers_value() (+17 more)

### Community 12 - "money.ts"
Cohesion: 0.03
Nodes (180): Montants, Task 5: Frontend — écrans, Task 6: Type `containers`, CreatePurchaseInput, CreatePurchaseOrderInput, CreateTransferInput, downloadCreditNote(), downloadInvoice() (+172 more)

### Community 13 - "AppJson"
Cohesion: 0.14
Nodes (23): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+15 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (23): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, FONT_SIZE, glyph_units(), INK (+15 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.09
Nodes (36): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType, Adjustment, CustomerOut, CustomerReturn (+28 more)

### Community 16 - "customer_service.rs"
Cohesion: 0.09
Nodes (29): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, create(), get(), ledger() (+21 more)

### Community 17 - "Ctx"
Cohesion: 0.08
Nodes (24): cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity(), month_first() (+16 more)

### Community 18 - "errorMessage"
Cohesion: 0.05
Nodes (190): Fichiers modèles, 1. Règle d'or : palette inchangée, nextOffset(), useAllContainers(), useAuditLogs(), useCashSessionById(), useCatalog(), useClosePurchaseOrder() (+182 more)

### Community 19 - "unpack.rs"
Cohesion: 0.08
Nodes (52): d(), effective_threshold(), exactly_at_threshold_is_not_below(), HUNDRED, is_below_threshold(), is_loss(), is_valid_threshold(), just_under_threshold_is_below() (+44 more)

### Community 20 - "AppState"
Cohesion: 0.09
Nodes (32): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+24 more)

### Community 21 - "dto/quote.rs"
Cohesion: 0.34
Nodes (8): CancelQuote, ConvertQuote, cancel(), convert(), create(), created(), get(), list()

### Community 22 - "AccountRole"
Cohesion: 0.06
Nodes (28): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+20 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.15
Nodes (26): BalanceExportParams, JournalExportFormat, Csv, Xlsx, JournalExportParams, LedgerExportParams, balance(), col() (+18 more)

### Community 24 - "dto/accounting.rs"
Cohesion: 0.20
Nodes (16): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksView, EntryView, LedgerLineView, LedgerParams (+8 more)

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
Cohesion: 0.08
Nodes (48): CashMovementParams, CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams (+40 more)

### Community 29 - "accounting_chart.rs"
Cohesion: 0.24
Nodes (9): MappingView, SetMapping, audit(), delete_account(), LABEL_MAX, list_accounts(), lock_chart(), set_mapping() (+1 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.08
Nodes (23): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+15 more)

### Community 31 - "stock.ts"
Cohesion: 0.10
Nodes (29): AdjustmentInput, StockSort, useReplenishment(), ReplenishmentItem, ReplenishmentPackaging, StockBalance, AdjustForm(), add() (+21 more)

### Community 32 - "sheet.rs"
Cohesion: 0.09
Nodes (40): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+32 more)

### Community 33 - "handlers/purchase_orders.rs"
Cohesion: 0.07
Nodes (38): ClosePurchaseOrder, CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived (+30 more)

### Community 34 - "with"
Cohesion: 0.23
Nodes (13): steps, steps, steps, steps, run, uses, with, cache (+5 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.06
Nodes (64): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, DepotStockTotalView, DepotTotalView, MovementListParams, ProductTotalView (+56 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.13
Nodes (31): DraftLine, is_valid_number(), any_open(), balance(), check_balanced(), checks(), close(), CLOSE_GRACE_MINUTES (+23 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.07
Nodes (58): ActivityMovement, BalanceRow, MovementType, Adjustment, Inventory, Opening, Receipt, Sale (+50 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.25
Nodes (35): walk_in(), bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage() (+27 more)

### Community 39 - "AuthUser"
Cohesion: 0.07
Nodes (53): BalancesResponse, CompositionIn, ContainerListParams, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse (+45 more)

### Community 40 - "tests/containers.rs"
Cohesion: 0.47
Nodes (6): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty()

### Community 41 - "handlers/audit.rs"
Cohesion: 0.15
Nodes (5): AuditListParams, list(), AuditLogView, AuditFilter, list()

### Community 42 - "sale_service.rs"
Cohesion: 0.12
Nodes (25): cancel(), CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+17 more)

### Community 43 - "react"
Cohesion: 0.10
Nodes (38): Task 5: Frontend — types, requêtes, logique, invalidateTreasury(), useCancelExpense(), useCreateExpense(), useExpenseCategories(), useSaveBankAccount(), useSaveExpenseCategory(), useTreasuryAccounts() (+30 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.13
Nodes (25): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+17 more)

### Community 45 - "accounting_close.rs"
Cohesion: 0.20
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 46 - "tests/purchases.rs"
Cohesion: 0.20
Nodes (13): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id(), dec() (+5 more)

### Community 47 - "sync.ts"
Cohesion: 0.22
Nodes (13): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, applyResults(), ApplySummary, pendingFor(), BATCH_SIZE, exclusive() (+5 more)

### Community 48 - "package.json"
Cohesion: 0.10
Nodes (26): devDependencies, fake-indexeddb@^6.2.9, jsdom@^31.0.1, oxlint@^1.94.0, @playwright/test@^1.66.1, @testing-library/jest-dom@^8.0.0, @testing-library/react@^16.3.3, @types/node@^26.6.6 (+18 more)

### Community 49 - "products.rs"
Cohesion: 0.11
Nodes (22): ProductKind, Product, Service, BARCODE_MAX, category_id(), Cells, Cells<'a>, COLUMNS (+14 more)

### Community 50 - "parties.rs"
Cohesion: 0.13
Nodes (27): ADDRESS, ADDRESS_MAX, BALANCE, CODE, CODE_MAX, columns(), CREDIT_LIMIT, CUSTOMER_COLUMNS (+19 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.14
Nodes (17): CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update(), DepotKind (+9 more)

### Community 53 - "user_service.rs"
Cohesion: 0.06
Nodes (52): LoginRequest, LoginResponse, MeResponse, ChangePassword, CreateUser, PasswordResetRequestView, ResetPassword, UpdateUser (+44 more)

### Community 54 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 55 - "Button"
Cohesion: 0.07
Nodes (52): useAddPackaging(), useCatalogUpdated(), useCategories(), useComposition(), useCreateProduct(), useMarginSettings(), usePaymentTerm(), useProduct() (+44 more)

### Community 56 - "dto/sale.rs"
Cohesion: 0.22
Nodes (9): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleStatusParam, Cancelled, Completed (+1 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (22): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+14 more)

### Community 58 - "required_text"
Cohesion: 0.06
Nodes (66): required_text(), AppResult, change_password(), AuditEntry, insert(), create_account(), bootstrap_admin(), add_packaging() (+58 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.17
Nodes (22): applicable_prices(), count_products_in_category(), delete_category(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category() (+14 more)

### Community 60 - "dto/report.rs"
Cohesion: 0.22
Nodes (15): ContainersSummary, CountValue, Dashboard, Period, PeriodParams, SalesGroupBy, Day, Product (+7 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "AdminPage.tsx"
Cohesion: 0.09
Nodes (40): useAllDepots(), useCommissionRates(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useSaveDepot(), useSaveUser(), useSetCommissionRate() (+32 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.14
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 66 - "accounts.rs"
Cohesion: 0.47
Nodes (7): find_user(), login(), password_reset_request_dismissed(), password_reset_request_flow(), register(), registration_pending_then_approved(), registration_rejected_deletes_account()

### Community 67 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 68 - "audit.ts"
Cohesion: 0.18
Nodes (16): ACTION_LABEL, actionLabel(), CATEGORIES, Change, changes(), display(), ENTITY_LABEL, entityLabel() (+8 more)

### Community 69 - "AppQuery"
Cohesion: 0.18
Nodes (22): AccountView, BalanceParams, ChecksParams, CreateAccount, JournalParams, JournalView, AppQuery, balance() (+14 more)

### Community 70 - "account_service.rs"
Cohesion: 0.11
Nodes (22): PasswordResetRequestCreate, RegisterRequest, RegisterResponse, dismiss_reset_request(), list_reset_requests(), register(), reject_registration(), request_password_reset() (+14 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "dto/quote.rs"
Cohesion: 0.19
Nodes (9): CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled, Converted, Expired (+1 more)

### Community 73 - "dependencies"
Cohesion: 0.12
Nodes (16): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-router@^8.5.3 (+8 more)

### Community 74 - "dto/treasury.rs"
Cohesion: 0.18
Nodes (11): double_option(), CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening, ManualEntry (+3 more)

### Community 75 - "handlers/sales.rs"
Cohesion: 0.32
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.13
Nodes (6): api(), api_v1(), finish(), router(), router_with_static(), static_headers()

### Community 78 - "import_repo.rs"
Cohesion: 0.20
Nodes (20): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+12 more)

### Community 79 - "device.ts"
Cohesion: 0.25
Nodes (14): CashierDeviceForm(), remove(), save(), Device, DeviceState, getDevice(), isValidCashierLabel(), nextOfflineRef() (+6 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "notification_service.rs"
Cohesion: 0.13
Nodes (12): NotificationListParams, ReadAllResult, list(), read(), read_all(), list(), token(), KIND_LOW_STOCK (+4 more)

### Community 83 - "commission_service.rs"
Cohesion: 0.08
Nodes (31): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, MonthParams, PayCommission, SetCommissionRate, list() (+23 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (29): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+21 more)

### Community 86 - "AppError"
Cohesion: 0.06
Nodes (36): AppError, AccountPending, BadRequest, BelowThreshold, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden (+28 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.22
Nodes (12): CustomerFilter, find(), find_by_phone(), insert(), ledger(), list(), lock(), lock_phone() (+4 more)

### Community 88 - "period.ts"
Cohesion: 0.23
Nodes (13): addDays(), chartRange(), daysOf(), iso(), PERIOD_TEXT, Preset, PRESETS, PREVIOUS_TEXT (+5 more)

### Community 89 - "invoice_repo.rs"
Cohesion: 0.18
Nodes (10): Invoice, InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines() (+2 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (18): 1. Serveur — instantané, 2. Serveur — envoi, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche ») (+10 more)

### Community 91 - "models/sale.rs"
Cohesion: 0.48
Nodes (7): SaleResponse, Sale, SaleContainer, SaleLine, SaleNames, SalePayment, SaleSummary

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (13): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+5 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "serialize"
Cohesion: 0.09
Nodes (8): CreditNoteListParams, InvoiceListParams, IssueInvoice, NotificationPage, Currency, MarginSettings, Depot, NotificationRow

### Community 95 - "outbox.test.ts"
Cohesion: 0.24
Nodes (11): Task 10: Poste de caisse, garde-fous et indicateur, openOfflineDb(), clearUserData(), countPending(), countPendingElsewhere(), countPendingForUser(), dismissRejected(), listRejected() (+3 more)

### Community 96 - "common.rs"
Cohesion: 0.14
Nodes (13): DEFAULT_LIMIT, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse(), patch() (+5 more)

### Community 97 - "sale_return_repo.rs"
Cohesion: 0.22
Nodes (13): SaleReturn, SaleReturnLine, find(), has_returns(), insert(), insert_line(), lines(), list_for_sale() (+5 more)

### Community 98 - "handlers/reports.rs"
Cohesion: 0.38
Nodes (5): attachment(), dashboard(), export_sales(), export_stock(), sales()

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
Cohesion: 0.20
Nodes (16): ExportFormatParam, Pdf, Xlsx, SalesExportParams, StockExportParams, ExportFormat, Pdf, Xlsx (+8 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "commission_repo.rs"
Cohesion: 0.28
Nodes (13): current_rates(), events(), insert_payout(), local_today(), lock_seller(), month_bounds(), NewPayout, payouts_for_period() (+5 more)

### Community 108 - "receivable_repo.rs"
Cohesion: 0.27
Nodes (6): LedgerDayRow, OverdueCustomer, current_term(), ledger_rows(), set_term(), today()

### Community 109 - "dto/sale_return.rs"
Cohesion: 0.24
Nodes (6): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "tests/sale_returns.rs"
Cohesion: 0.47
Nodes (6): cash(), credit_refund_with_exact_remainders(), partial_returns_restock_refund_and_block_cancel(), ret(), shop(), stock()

### Community 113 - "app"
Cohesion: 0.15
Nodes (12): app, applicationId, env, excludePaths, host, hawk, spider, ajax (+4 more)

### Community 114 - "Commandes fournisseurs — conception"
Cohesion: 0.13
Nodes (14): Anti-objectifs, API (Admin/Superuser + accès dépôt, comme les achats), Approches, Commandes fournisseurs — conception, Conception, Données (migration `0019_purchase_orders.sql`), Frontend (`features/purchases/`, `ManagerOnly`), Intention (+6 more)

### Community 115 - "tests/openapi.rs"
Cohesion: 0.21
Nodes (7): collect_refs(), declared_routes(), documented_routes(), METHODS, openapi_covers_every_route(), openapi_path_params_are_named(), openapi_refs_are_defined()

### Community 116 - "settings_service.rs"
Cohesion: 0.15
Nodes (19): SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin(), currency(), fetch() (+11 more)

### Community 117 - "2. Feuille de route vers l'achèvement"
Cohesion: 0.20
Nodes (9): 1. Rapport de contrôles, 2. Feuille de route vers l'achèvement, Avancement du projet GStock27 et feuille de route, Critères de fin, Phase 0 : stabiliser l'existant, Phase 1 : validation fonctionnelle, Phase 2 : finance et conformité, Phase 3 : exploitation (+1 more)

### Community 118 - "jwt.rs"
Cohesion: 0.19
Nodes (6): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET

### Community 119 - "outbox.ts"
Cohesion: 0.56
Nodes (7): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, OutboxItem, RejectedItem, StoredSnapshot

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "dto/transfer.rs"
Cohesion: 0.26
Nodes (7): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 124 - "accounting_stock_check.rs"
Cohesion: 0.46
Nodes (3): dec(), setup(), stock_reconciliation_balanced_after_partial_removal()

### Community 126 - "Review Focus"
Cohesion: 0.15
Nodes (12): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 3: Endpoint `sync/push` (ventes hors ligne) (+4 more)

### Community 127 - "path"
Cohesion: 0.35
Nodes (3): create(), get(), list()

### Community 128 - "inventory_repo.rs"
Cohesion: 0.29
Nodes (11): current_balance(), find(), insert(), lines(), list(), lock(), mark_cancelled(), mark_validated() (+3 more)

### Community 129 - "run"
Cohesion: 0.18
Nodes (11): defaults, name, runs-on, defaults, run, defaults, name, runs-on (+3 more)

### Community 130 - "File Structure"
Cohesion: 0.15
Nodes (12): File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products`, Task 4: Types `customers` et `suppliers` (+4 more)

### Community 131 - "Trésorerie — conception"
Cohesion: 0.17
Nodes (11): Anti-objectifs, API (sous `/api/v1`), Approches, Hors périmètre (v1), Intention, Laissé au constructeur, Mise en service, Objectifs (+3 more)

### Community 132 - "pg-common.ps1"
Cohesion: 0.24
Nodes (3): Find-PgTool(), Get-DatabaseUrl(), Set-UrlDatabase()

### Community 133 - "Design — synchronisation différentielle `GET /sync/pull`"
Cohesion: 0.17
Nodes (11): 1. Constat (vérifié dans le code), 2. Pièges à traiter avant tout code, 3. Périmètre, 4. Contrat, 5. Décisions à valider, 6. Ordre de construction (inchangé dans la chronologie), 7. Révisions à l'implémentation (étape 2), Côté frontend (plus tard, après validation backend) (+3 more)

### Community 134 - "sync.test.ts"
Cohesion: 0.18
Nodes (14): resetOfflineDb(), enqueueSale(), loadSnapshot(), saveSnapshot(), snapshotKey(), installSnapshotPurge(), purge(), purgeSnapshots() (+6 more)

### Community 135 - "sale_return_service.rs"
Cohesion: 0.07
Nodes (27): CreditNoteResponse, SaleReturnResponse, get(), list(), pdf(), create(), list(), document() (+19 more)

### Community 136 - "import/mod.rs"
Cohesion: 0.17
Nodes (11): columns(), example(), file_hash(), ImportCtx, KEY_MAX, KEY_MIN, MAX_FILE_BYTES, process() (+3 more)

### Community 137 - "Review Focus"
Cohesion: 0.18
Nodes (10): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 3: Versements, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans (+2 more)

### Community 138 - "imports_schema.rs"
Cohesion: 0.57
Nodes (4): fixtures(), Fx, opening_container_party_rules(), opening_types_accepted()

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

### Community 143 - "postgres"
Cohesion: 0.22
Nodes (9): services, POSTGRES_DB, POSTGRES_PASSWORD, POSTGRES_USER, env, image, options, ports (+1 more)

### Community 144 - "stock_depots.rs"
Cohesion: 0.49
Nodes (6): admin_sees_value_of_each_depot(), by_code(), depot_summaries(), inactive_depot_is_excluded(), setup(), superuser_sees_only_assigned_depots()

### Community 145 - "receivable_service.rs"
Cohesion: 0.13
Nodes (20): OverdueParams, PaymentTermRequest, PaymentTermView, get_payment_term(), overdue(), put_payment_term(), credit_without_debt_is_dropped(), d() (+12 more)

### Community 147 - "Table"
Cohesion: 0.21
Nodes (14): col_widths(), Column, column_header(), columns_fit_between_margins(), DocHeader, money_column(), numeric_column(), page_size() (+6 more)

### Community 148 - "notification_repo.rs"
Cohesion: 0.44
Nodes (6): insert_for_depot(), insert_for_managers_once(), list(), mark_all_read(), mark_read(), unread_count()

### Community 149 - "draw_row"
Cohesion: 0.42
Nodes (14): doc_header(), draw_header(), draw_notes(), draw_row(), first_body_top(), fit(), footer(), hline() (+6 more)

### Community 150 - "Alerte de marge minimale — conception"
Cohesion: 0.18
Nodes (10): Alerte de marge minimale — conception, Anti-objectifs, Approches, Décision de méthode de coût, Intention, Non-objectifs (v1), Objectifs, Questions ouvertes (+2 more)

### Community 151 - "report_service.rs"
Cohesion: 0.13
Nodes (16): SalesTotals, cash_is_net_of_change_and_margin_exact(), check_period(), count_value(), dashboard(), is_known_timezone(), MAX_DAYS, period_bounds() (+8 more)

### Community 153 - "id_of"
Cohesion: 0.11
Nodes (34): biere(), create_product_with_packagings(), delete_category_only_when_unused(), packaging_rules(), price_by_unit_rule(), price_validation_is_strict(), services_and_permissions(), id_of() (+26 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "template.rs"
Cohesion: 0.21
Nodes (4): XLSX_CONTENT_TYPE, csv(), csv_field(), xlsx_err()

### Community 156 - "ci.yml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "Notifications.test.tsx"
Cohesion: 0.28
Nodes (8): alert(), data, markAllRead, markRead, movement(), operations(), relance(), show()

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

### Community 169 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 171 - "helpers/api.ts"
Cohesion: 0.27
Nodes (9): Exploitation GStock27, api(), json(), Seed, seedSale(), tokenFor(), ADMIN, API_URL (+1 more)

### Community 181 - "models/catalog.rs"
Cohesion: 0.64
Nodes (3): Category, Packaging, Product

### Community 183 - "backend"
Cohesion: 0.33
Nodes (6): env, name, runs-on, CARGO_TERM_COLOR, DATABASE_URL, backend

### Community 184 - "frontend-audit"
Cohesion: 0.50
Nodes (4): defaults, name, runs-on, frontend-audit

### Community 185 - "main.tsx"
Cohesion: 0.22
Nodes (6): react-dom@^19.3.1, App(), AppUpdate(), queryClient, root, react-dom

### Community 186 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 187 - "R"
Cohesion: 0.08
Nodes (50): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+42 more)

### Community 188 - "static_files.rs"
Cohesion: 0.28
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 189 - "walkIn.ts"
Cohesion: 0.67
Nodes (4): WalkIn, walkInDigits(), walkInError(), walkInPayload()

### Community 190 - "Fichiers"
Cohesion: 0.17
Nodes (11): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock, Task 5 : Périodes et clôture (+3 more)

### Community 192 - "CustomerPage.tsx"
Cohesion: 0.16
Nodes (17): useCustomerPayment(), useSaveCustomer(), Customer, CustomerForm, customerForm(), customerPayload(), PaymentCheck, Result (+9 more)

### Community 193 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 194 - "config/mod.rs"
Cohesion: 0.24
Nodes (7): BootstrapAdmin, Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 196 - "src/openapi.rs"
Cohesion: 0.21
Nodes (4): API_PREFIX, ApiDoc, BearerAuth, document()

### Community 197 - "invoice_service.rs"
Cohesion: 0.14
Nodes (17): InvoiceResponse, get(), issue(), list(), pdf(), doc_party(), document(), get() (+9 more)

### Community 199 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 200 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 201 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 202 - "vite.config.ts"
Cohesion: 0.25
Nodes (6): @tailwindcss/vite@^4.3.5, vite-plugin-pwa@^2.0.0, @vitejs/plugin-react@^6.3.0, @tailwindcss/vite, vite-plugin-pwa, @vitejs/plugin-react

### Community 203 - "PriceType"
Cohesion: 0.33
Nodes (4): PriceType, Mixed, Retail, Wholesale

### Community 204 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 205 - "tests/cash.rs"
Cohesion: 0.45
Nodes (6): cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup()

### Community 207 - "sync_snapshot.rs"
Cohesion: 0.44
Nodes (6): has_key(), shop(), snapshot_304_when_unchanged(), snapshot_includes_currency(), snapshot_lists_catalog_stock_customers(), snapshot_requires_depot_access()

### Community 213 - "scripts"
Cohesion: 0.29
Nodes (7): scripts, build, dev, lint, preview, test, test:e2e

### Community 215 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

## Knowledge Gaps
- **180 isolated node(s):** `gstock27-backend`, `Csv`, `Xlsx`, `CashIn`, `CashOut` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1023 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `required_text` to `quote_service.rs`, `purchase_service.rs`, `AuthUser`, `account_service.rs`, `errorMessage`, `AppState`, `treasury_repo.rs`?**
  _High betweenness centrality (0.369) - this node is a cross-community bridge._
- **What connects `gstock27-backend`, `Csv`, `Xlsx` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.038109326570865035 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `errorMessage` to `required_text`, `react`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`?**
  _High betweenness centrality (0.367) - this node is a cross-community bridge._
- **Should `LedgerTab.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.07792207792207792 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `required_text` to `quote_service.rs`, `purchase_service.rs`, `sale_return_service.rs`, `sync_service.rs`, `accounting_service.rs`, `import/mod.rs`, `AppJson`, `export_service.rs`, `customer_service.rs`, `receivable_service.rs`, `Table`, `AppState`, `dto/quote.rs`, `unpack.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `template.rs`, `cash_service.rs`, `accounting_chart.rs`, `import/mod.rs`, `sheet.rs`, `handlers/purchase_orders.rs`, `stock_service.rs`, `accounting_close_service.rs`, `AuthUser`, `handlers/audit.rs`, `sale_service.rs`, `inventory_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `user_service.rs`, `handlers/treasury.rs`, `import/containers.rs`, `AppQuery`, `account_service.rs`, `invoice_service.rs`, `handlers/sales.rs`, `import_repo.rs`, `notification_service.rs`, `commission_service.rs`, `AppError`, `common.rs`, `handlers/reports.rs`, `report_export_service.rs`, `settings_service.rs`, `jwt.rs`, `path`?**
  _High betweenness centrality (0.229) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.02451901565995526 - nodes in this community are weakly interconnected._