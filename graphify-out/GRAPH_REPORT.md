# Graph Report - GStock27  (2026-12-26)

## Corpus Check
- 544 files · ~330,370 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5726 nodes · 20277 edges · 216 communities (193 shown, 23 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 698 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ef7b7caf`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- money.ts
- LedgerTab.tsx
- queries.ts
- id_of
- handlers/stock.rs
- ImportPanel.tsx
- purchase_service.rs
- accounting_service.rs
- sync_service.rs
- AccountRole
- Ctx
- notification_service.rs
- audit.ts
- AppJson
- export_service.rs
- handlers/purchases.rs
- AppResult
- Ctx
- ErrorBox
- unpack.rs
- handlers/treasury.rs
- dto/quote.rs
- expense_repo.rs
- accounting_export_service.rs
- dto/accounting.rs
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- AuthUser
- import/mod.rs
- config/mod.rs
- sheet.rs
- purchase_order_repo.rs
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- container_service.rs
- tests/containers.rs
- Sheet
- sale_service.rs
- Button
- inventory_service.rs
- accounting_close.rs
- purchase_order_service.rs
- money.ts
- package.json
- products.rs
- parties.rs
- app
- common.rs
- handlers/containers.rs
- dateTime
- Button
- dto/sale.rs
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- user_service.rs
- purchase_repo.rs
- quote_repo.rs
- TreasuryPage.tsx
- import/containers.rs
- extract.rs
- quote_service.rs
- serialize
- handlers/customers.rs
- template.rs
- ContainerMovement
- GStock27
- inventory_repo.rs
- services/margin.rs
- sale_return_repo.rs
- ReplenishmentPanel.tsx
- imports_containers.rs
- routes/mod.rs
- import_repo.rs
- device.ts
- sync_pull_repo.rs
- MovementType
- handlers/purchases.rs
- commission_service.rs
- compilerOptions
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- AppError
- customer_repo.rs
- NewTransferPage.tsx
- invoice_repo.rs
- Caisse hors ligne — conception
- accounting_opening.rs
- CashMovementType
- credit_note_repo.rs
- handlers/sales.rs
- static_files.rs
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
- sync.ts
- ImportKind
- imports_stock.rs
- tests/stock.rs
- import/stock.rs
- app
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- tests/purchases.rs
- api.rs
- handlers/sync.rs
- container_flows.rs
- dto/transfer.rs
- Comptabilité — conception
- src/openapi.rs
- useAuth
- models/customer.rs
- Review Focus
- dependencies
- models/accounting.rs
- run
- File Structure
- Trésorerie — conception
- pg-common.ps1
- Design — synchronisation différentielle `GET /sync/pull`
- outbox.ts
- handlers/purchase_orders.rs
- Review Focus
- dto/treasury.rs
- depot_repo.rs
- models/purchase.rs
- id_of
- Review Focus
- postgres
- tests/purchase_orders.rs
- receivable_service.rs
- main.tsx
- handlers/commissions.rs
- AppState
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- models/transfer.rs
- tests/treasury.rs
- PaymentMethod
- DashboardPage.tsx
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
- models/invoice.rs
- .claude/CLAUDE.md
- exploitation/SKILL.md
- gstock27-backend
- models/catalog.rs
- notification_repo.rs
- backend
- frontend-audit
- sync_snapshot.rs
- on
- R
- receivable_repo.rs
- dto/purchase_order.rs
- Fichiers
- dto/purchase.rs
- dto/sync_pull.rs
- Review Focus
- intoparams
- CLAUDE.md
- models/sale.rs
- handlers/invoices.rs
- Chart
- Disposition UI/UX — GStock27
- AuditLogView
- PurchaseOrder
- db.ts
- OrderStatusParam
- tests/transfers.rs
- dto/container.rs
- models/inventory.rs
- ContainerMovement
- currency.rs
- tests/expenses.rs
- Role
- SyncResult
- scripts
- paymentTerm.ts
- RowKind

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 555 edges
2. `AppState` - 402 edges
3. `R` - 395 edges
4. `AuthUser` - 367 edges
5. `errorMessage()` - 193 edges
6. `ErrorBox()` - 193 edges
7. `Button()` - 192 edges
8. `Ctx` - 169 edges
9. `formatMoney()` - 157 edges
10. `id_of()` - 148 edges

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
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`

## Communities (216 total, 23 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.04
Nodes (110): ConvertQuoteInput, CreateQuoteInput, useCompositions(), useConvertQuote(), useCreateQuote(), useCreateSale(), useCustomers(), CompositionItem (+102 more)

### Community 1 - "LedgerTab.tsx"
Cohesion: 0.07
Nodes (64): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+56 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (120): 0. Commandes, Task 4: Frontend — logique et requêtes, Task 1 : Plan de comptes et affectations, Task 1: Migration et types `opening`, Task 6: Type `containers`, AuditFilter, BalanceFilter, browserTz (+112 more)

### Community 3 - "id_of"
Cohesion: 0.05
Nodes (32): dec(), setup(), stock_reconciliation_balanced_after_partial_removal(), actions(), audit_log_rights_and_filters(), fixtures(), Fx, opening_container_party_rules() (+24 more)

### Community 4 - "handlers/stock.rs"
Cohesion: 0.14
Nodes (23): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, DepotTotalView, MovementListParams, ProductTotalView, ReplenishmentPackaging (+15 more)

### Community 5 - "ImportPanel.tsx"
Cohesion: 0.08
Nodes (41): Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useCashSessionById(), useImportApply(), useImportCheck(), useImports() (+33 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.11
Nodes (24): check_key(), conflict_key(), create(), create_inner(), create_supplier(), d(), get(), get_supplier() (+16 more)

### Community 7 - "accounting_service.rs"
Cohesion: 0.27
Nodes (21): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+13 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.11
Nodes (33): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+25 more)

### Community 9 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 10 - "Ctx"
Cohesion: 0.12
Nodes (41): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+33 more)

### Community 11 - "notification_service.rs"
Cohesion: 0.14
Nodes (13): NotificationListParams, NotificationPage, ReadAllResult, list(), read(), read_all(), list(), token() (+5 more)

### Community 12 - "audit.ts"
Cohesion: 0.29
Nodes (9): ACTION_LABEL, actionLabel(), CATEGORIES, Change, changes(), display(), ENTITY_LABEL, entityLink() (+1 more)

### Community 13 - "AppJson"
Cohesion: 0.08
Nodes (44): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+36 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (60): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, Cell, Empty, Int (+52 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.18
Nodes (22): ContainerBalance, add_composition(), add_customer(), add_empty(), add_supplier(), clear_composition(), composition_for(), customer_balances() (+14 more)

### Community 16 - "AppResult"
Cohesion: 0.06
Nodes (44): SaleReturnResponse, AppResult, create(), list(), audit_code(), audit_credit(), charge_sale(), check_credit() (+36 more)

### Community 17 - "Ctx"
Cohesion: 0.08
Nodes (23): cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity(), month_first() (+15 more)

### Community 18 - "ErrorBox"
Cohesion: 0.06
Nodes (100): 1. Règle d'or : palette inchangée, invalidateTreasury(), useAllContainers(), useCancelExpense(), useCancelInventory(), useCancelQuote(), useClosePurchaseOrder(), useCommissions() (+92 more)

### Community 19 - "unpack.rs"
Cohesion: 0.10
Nodes (33): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET, Bal, bal() (+25 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.29
Nodes (8): CreateBankAccount, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer(), update_account()

### Community 21 - "dto/quote.rs"
Cohesion: 0.13
Nodes (17): CancelQuote, ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled (+9 more)

### Community 22 - "expense_repo.rs"
Cohesion: 0.12
Nodes (22): CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SummaryParams, CategoryTotal (+14 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.13
Nodes (27): BalanceExportParams, JournalExportFormat, Csv, Xlsx, LedgerExportParams, ExportFormatParam, Pdf, Xlsx (+19 more)

### Community 24 - "dto/accounting.rs"
Cohesion: 0.12
Nodes (23): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksView, EntryView, LedgerLineView, LedgerParams (+15 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.19
Nodes (10): Cursor, decode(), DEFAULT_LIMIT, encode(), is_full(), MAX_LIMIT, OVERLAP_SECS, Pos (+2 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.10
Nodes (53): auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account(), delete_mapping() (+45 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.07
Nodes (51): CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams, SessionResponse (+43 more)

### Community 29 - "AuthUser"
Cohesion: 0.08
Nodes (40): AccountView, CreateAccount, JournalExportParams, JournalParams, JournalView, MappingView, SetMapping, AppQuery (+32 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.09
Nodes (23): DataImportView, ImportListParams, ImportMode, Apply, Check, ImportParams, ImportReport, ImportSummary (+15 more)

### Community 31 - "config/mod.rs"
Cohesion: 0.24
Nodes (7): BootstrapAdmin, Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (30): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+22 more)

### Community 33 - "purchase_order_repo.rs"
Cohesion: 0.20
Nodes (14): add_received(), find(), insert_line(), insert_order(), lines(), list(), lock(), Locked (+6 more)

### Community 34 - "with"
Cohesion: 0.23
Nodes (13): steps, steps, steps, steps, run, uses, with, cache (+5 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.10
Nodes (35): PackagingInfo, activity(), add_stock(), adjust(), DEFAULT_HORIZON_DAYS, Delta, ensure_active_depot(), factor() (+27 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.12
Nodes (33): BalanceParams, ChecksParams, DraftLine, is_valid_number(), any_open(), balance(), check_balanced(), checks() (+25 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.08
Nodes (57): ActivityMovement, BalanceRow, Movement, MovementType, Adjustment, Inventory, Opening, Receipt (+49 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.25
Nodes (35): walk_in(), bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage() (+27 more)

### Community 39 - "container_service.rs"
Cohesion: 0.11
Nodes (28): BalancesResponse, apply_deltas(), ApplyCtx, balances(), ContainerDelta, customer_balances(), deltas_for(), depot_balances() (+20 more)

### Community 40 - "tests/containers.rs"
Cohesion: 0.47
Nodes (6): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty()

### Community 41 - "Sheet"
Cohesion: 0.06
Nodes (51): useAllDepots(), useChangePassword(), useCommissionRates(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useSaveDepot(), useSaveUser() (+43 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.12
Nodes (25): cancel(), CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+17 more)

### Community 43 - "Button"
Cohesion: 0.05
Nodes (92): Erreurs fréquentes, downloadInvoice(), NonCreditMethod, useCancelSale(), useCashMovement(), useCashSession(), useContainerOperation(), useContainers() (+84 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.13
Nodes (25): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+17 more)

### Community 45 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 46 - "purchase_order_service.rs"
Cohesion: 0.17
Nodes (18): CreatePurchase, CreatePurchaseLine, Finish, finish(), Cancel, Close, get(), list() (+10 more)

### Community 47 - "money.ts"
Cohesion: 0.04
Nodes (100): Montants, AdjustmentInput, CreatePurchaseOrderInput, PurchaseOrderFilter, ReceivePurchaseOrderInput, StockSort, useCloseCashSession(), useSessionUpdated() (+92 more)

### Community 48 - "package.json"
Cohesion: 0.09
Nodes (31): @tailwindcss/vite@^4.3.5, devDependencies, fake-indexeddb@^6.2.9, jsdom@^31.0.1, oxlint@^1.94.0, @testing-library/jest-dom@^8.0.0, @testing-library/react@^16.3.3, @types/node@^26.6.6 (+23 more)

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
Cohesion: 0.13
Nodes (18): ListParams, CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update() (+10 more)

### Community 53 - "handlers/containers.rs"
Cohesion: 0.28
Nodes (11): ContainerListParams, create(), customer_balances(), depot_balances(), get_composition(), list(), movements(), operate() (+3 more)

### Community 54 - "dateTime"
Cohesion: 0.10
Nodes (45): Task 5: Frontend — écrans, downloadCreditNote(), nextOffset(), SalesFilter, useAuditLogs(), useCreditNotes(), useInvoices(), usePurchases() (+37 more)

### Community 55 - "Button"
Cohesion: 0.06
Nodes (61): useAddPackaging(), useCatalog(), useCatalogUpdated(), useCategories(), useComposition(), useCreateProduct(), useDepotStockByProduct(), useMarginSettings() (+53 more)

### Community 56 - "dto/sale.rs"
Cohesion: 0.22
Nodes (9): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleStatusParam, Cancelled, Completed (+1 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (22): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+14 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.05
Nodes (52): AuditEntry, insert(), Claim, claim(), New, Replay, store_response(), next_number() (+44 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.17
Nodes (22): applicable_prices(), count_products_in_category(), delete_category(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category() (+14 more)

### Community 60 - "user_service.rs"
Cohesion: 0.05
Nodes (69): LoginRequest, ChangePassword, CreateUser, PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse, ResetPassword (+61 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "TreasuryPage.tsx"
Cohesion: 0.09
Nodes (42): Fichiers modèles, Task 5: Frontend — types, requêtes, logique, useExpenseCategories(), useExpenses(), useExpenseSummary(), useSaveBankAccount(), useSaveExpenseCategory(), useTreasuryAccounts() (+34 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.13
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 66 - "quote_service.rs"
Cohesion: 0.16
Nodes (14): cancel(), convert(), create(), get(), list(), load(), lock_for_sale(), MANAGERS (+6 more)

### Community 67 - "serialize"
Cohesion: 0.11
Nodes (9): LoginResponse, MeResponse, CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn (+1 more)

### Community 68 - "handlers/customers.rs"
Cohesion: 0.17
Nodes (11): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, create(), get(), ledger() (+3 more)

### Community 69 - "template.rs"
Cohesion: 0.18
Nodes (9): TemplateFormat, Csv, Xlsx, XLSX_CONTENT_TYPE, csv(), csv_field(), template(), xlsx() (+1 more)

### Community 70 - "ContainerMovement"
Cohesion: 0.17
Nodes (10): ContainerMovementType, Adjustment, CustomerOut, CustomerReturn, DepositRefund, Exchange, Opening, SaleCancel (+2 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "inventory_repo.rs"
Cohesion: 0.29
Nodes (11): current_balance(), find(), insert(), lines(), list(), lock(), mark_cancelled(), mark_validated() (+3 more)

### Community 73 - "services/margin.rs"
Cohesion: 0.30
Nodes (15): d(), effective_threshold(), exactly_at_threshold_is_not_below(), HUNDRED, is_below_threshold(), is_loss(), is_valid_threshold(), just_under_threshold_is_below() (+7 more)

### Community 74 - "sale_return_repo.rs"
Cohesion: 0.22
Nodes (13): SaleReturn, SaleReturnLine, find(), has_returns(), insert(), insert_line(), lines(), list_for_sale() (+5 more)

### Community 75 - "ReplenishmentPanel.tsx"
Cohesion: 0.33
Nodes (10): useReplenishment(), ReplenishmentItem, ReplenishmentPackaging, expandUnits(), ReplenishmentLine, replenishmentLine(), roundedOrder(), Body() (+2 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.14
Nodes (6): api(), api_v1(), finish(), router(), router_with_static(), static_headers()

### Community 78 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 79 - "device.ts"
Cohesion: 0.25
Nodes (13): remove(), save(), Device, DeviceState, getDevice(), isValidCashierLabel(), nextOfflineRef(), read() (+5 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "handlers/purchases.rs"
Cohesion: 0.27
Nodes (12): CreateSupplier, UpdateSupplier, create(), create_supplier(), created_or_replayed(), get(), get_supplier(), ledger() (+4 more)

### Community 83 - "commission_service.rs"
Cohesion: 0.06
Nodes (46): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, PayCommission, SetCommissionRate, CommissionPayout, CommissionRate (+38 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.06
Nodes (30): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Agents et sous-agents (+22 more)

### Community 86 - "AppError"
Cohesion: 0.05
Nodes (35): AppError, AccountPending, BadRequest, BelowThreshold, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden (+27 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.22
Nodes (12): CustomerFilter, find(), find_by_phone(), insert(), ledger(), list(), lock(), lock_phone() (+4 more)

### Community 88 - "NewTransferPage.tsx"
Cohesion: 0.18
Nodes (16): CreateTransferInput, useCreateTransfer(), useDepots(), useProducts(), useStock(), useDepotLabel(), MAX_LINE_QTY, MAX_LINES (+8 more)

### Community 89 - "invoice_repo.rs"
Cohesion: 0.27
Nodes (9): InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines(), list() (+1 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (18): 1. Serveur — instantané, 2. Serveur — envoi, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche ») (+10 more)

### Community 91 - "accounting_opening.rs"
Cohesion: 0.31
Nodes (11): an_entries(), an_entry_balanced(), an_entry_in_import_month(), CSV, dec(), depot(), full_import(), import() (+3 more)

### Community 92 - "CashMovementType"
Cohesion: 0.16
Nodes (12): CashMovement, CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat (+4 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 95 - "static_files.rs"
Cohesion: 0.28
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 96 - "common.rs"
Cohesion: 0.14
Nodes (13): DEFAULT_LIMIT, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse(), patch() (+5 more)

### Community 97 - "period.ts"
Cohesion: 0.23
Nodes (12): addDays(), chartRange(), iso(), PERIOD_TEXT, Preset, PRESETS, PREVIOUS_TEXT, previousRange() (+4 more)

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
Cohesion: 0.24
Nodes (13): StockExportParams, ExportFormat, Pdf, Xlsx, col(), depot_label(), ExportFile, file() (+5 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "invoice_service.rs"
Cohesion: 0.16
Nodes (14): InvoiceListParams, InvoiceResponse, IssueInvoice, doc_party(), document(), get(), issue(), list() (+6 more)

### Community 108 - "sync.ts"
Cohesion: 0.16
Nodes (15): resetOfflineDb(), applyResults(), pendingFor(), BATCH_SIZE, exclusive(), nextDelay(), pushPending(), refreshSnapshot() (+7 more)

### Community 109 - "ImportKind"
Cohesion: 0.20
Nodes (7): ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers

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
Cohesion: 0.21
Nodes (9): document(), collect_refs(), declared_routes(), documented_routes(), METHODS, openapi_covers_every_route(), openapi_file_is_up_to_date(), openapi_path_params_are_named() (+1 more)

### Community 116 - "settings_service.rs"
Cohesion: 0.20
Nodes (14): Currency, MarginSettings, SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin() (+6 more)

### Community 117 - "tests/purchases.rs"
Cohesion: 0.20
Nodes (13): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id(), dec() (+5 more)

### Community 118 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 119 - "handlers/sync.rs"
Cohesion: 0.29
Nodes (6): SyncPullParams, pull(), push(), snapshot(), etag(), snapshot()

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "dto/transfer.rs"
Cohesion: 0.26
Nodes (7): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "src/openapi.rs"
Cohesion: 0.22
Nodes (3): API_PREFIX, ApiDoc, BearerAuth

### Community 124 - "useAuth"
Cohesion: 0.04
Nodes (113): Task 3: Devise côté client (store, saisie, ticket, billetage), useCurrencySync(), useDashboard(), useInventories(), useLogin(), useMarkAllNotificationsRead(), useMarkNotificationRead(), useMe() (+105 more)

### Community 126 - "Review Focus"
Cohesion: 0.15
Nodes (12): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 3: Endpoint `sync/push` (ventes hors ligne) (+4 more)

### Community 127 - "dependencies"
Cohesion: 0.11
Nodes (18): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-dom@^19.3.1 (+10 more)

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
Cohesion: 0.24
Nodes (16): Task 10: Poste de caisse, garde-fous et indicateur, Task 9: Caisse sur l'instantané et encaissement hors ligne, openOfflineDb(), clearUserData(), countPending(), countPendingElsewhere(), countPendingForUser(), dismissRejected() (+8 more)

### Community 136 - "handlers/purchase_orders.rs"
Cohesion: 0.38
Nodes (8): ClosePurchaseOrder, cancel(), close(), create(), created_or_replayed(), get(), list(), receive()

### Community 137 - "Review Focus"
Cohesion: 0.17
Nodes (11): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 3: Versements, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans (+3 more)

### Community 138 - "dto/treasury.rs"
Cohesion: 0.18
Nodes (11): double_option(), CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening, ManualEntry (+3 more)

### Community 139 - "depot_repo.rs"
Cohesion: 0.36
Nodes (6): find(), find_for_update(), insert(), list(), NewDepot, update()

### Community 140 - "models/purchase.rs"
Cohesion: 0.53
Nodes (5): Purchase, PurchaseLine, PurchaseSummary, Supplier, SupplierLedgerEntry

### Community 141 - "id_of"
Cohesion: 0.09
Nodes (33): cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup(), biere(), create_product_with_packagings() (+25 more)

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
Cohesion: 0.08
Nodes (23): OverdueParams, PaymentTermRequest, PaymentTermView, get_payment_term(), overdue(), put_payment_term(), create(), get() (+15 more)

### Community 146 - "main.tsx"
Cohesion: 0.18
Nodes (9): App(), AppUpdate(), installSnapshotPurge(), purge(), purgeSnapshots(), me, snap(), queryClient (+1 more)

### Community 147 - "handlers/commissions.rs"
Cohesion: 0.35
Nodes (6): MonthParams, list(), pay(), rates(), set_rate(), statement()

### Community 148 - "AppState"
Cohesion: 0.13
Nodes (25): CancelExpense, SaveCategory, add_movement(), close(), current(), get(), list(), open() (+17 more)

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

### Community 155 - "DashboardPage.tsx"
Cohesion: 0.21
Nodes (17): useSalesReport(), Dashboard, change(), daysOf(), chartNumber(), DashboardPage(), Delta(), METHOD_LABEL (+9 more)

### Community 156 - "ci.yml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.15
Nodes (13): CreditNoteResponse, get(), list(), pdf(), document(), get(), issue_for_return(), list() (+5 more)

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
Cohesion: 0.29
Nodes (6): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale, Task 4: Écran « Devise » de l'Administration, documentation

### Community 181 - "models/catalog.rs"
Cohesion: 0.64
Nodes (3): Category, Packaging, Product

### Community 182 - "notification_repo.rs"
Cohesion: 0.28
Nodes (7): NotificationRow, insert_for_depot(), insert_for_managers_once(), list(), mark_all_read(), mark_read(), unread_count()

### Community 183 - "backend"
Cohesion: 0.33
Nodes (6): env, name, runs-on, CARGO_TERM_COLOR, DATABASE_URL, backend

### Community 184 - "frontend-audit"
Cohesion: 0.50
Nodes (4): defaults, name, runs-on, frontend-audit

### Community 185 - "sync_snapshot.rs"
Cohesion: 0.44
Nodes (6): has_key(), shop(), snapshot_304_when_unchanged(), snapshot_includes_currency(), snapshot_lists_catalog_stock_customers(), snapshot_requires_depot_access()

### Community 186 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 187 - "R"
Cohesion: 0.08
Nodes (52): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+44 more)

### Community 188 - "receivable_repo.rs"
Cohesion: 0.27
Nodes (6): LedgerDayRow, OverdueCustomer, current_term(), ledger_rows(), set_term(), today()

### Community 189 - "dto/purchase_order.rs"
Cohesion: 0.29
Nodes (6): CreatePurchaseOrder, CreatePurchaseOrderLine, PurchaseOrderListParams, PurchaseOrderResponse, ReceiveLine, ReceivePurchaseOrder

### Community 190 - "Fichiers"
Cohesion: 0.17
Nodes (11): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock, Task 5 : Périodes et clôture (+3 more)

### Community 191 - "dto/purchase.rs"
Cohesion: 0.29
Nodes (5): PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment

### Community 192 - "dto/sync_pull.rs"
Cohesion: 0.53
Nodes (8): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 196 - "models/sale.rs"
Cohesion: 0.25
Nodes (11): SaleResponse, PriceType, Mixed, Retail, Wholesale, Sale, SaleContainer, SaleLine (+3 more)

### Community 197 - "handlers/invoices.rs"
Cohesion: 0.39
Nodes (4): get(), issue(), list(), pdf()

### Community 198 - "Chart"
Cohesion: 0.38
Nodes (4): category_default(), Chart, DepotInfo, TreasuryInfo

### Community 199 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 200 - "AuditLogView"
Cohesion: 0.25
Nodes (3): AuditLogView, AuditFilter, list()

### Community 201 - "PurchaseOrder"
Cohesion: 0.53
Nodes (3): OrderReceipt, PurchaseOrder, PurchaseOrderLine

### Community 202 - "db.ts"
Cohesion: 0.53
Nodes (7): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, OutboxItem, RejectedItem, StoredSnapshot

### Community 203 - "OrderStatusParam"
Cohesion: 0.25
Nodes (7): OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived, Pending, Received

### Community 204 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 205 - "dto/container.rs"
Cohesion: 0.33
Nodes (8): CompositionIn, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse, SetComposition, UpdateContainer

### Community 207 - "ContainerMovement"
Cohesion: 0.47
Nodes (4): CompositionItem, Container, ContainerMovement, ContainerMovementView

### Community 208 - "currency.rs"
Cohesion: 0.54
Nodes (5): admin_sets_currency_and_it_is_audited(), get_currency_defaults_to_fcfa(), gnf(), put_currency_rejects_bad_denominations(), put_currency_requires_admin()

### Community 209 - "tests/expenses.rs"
Cohesion: 0.54
Nodes (4): category(), expense(), expenses_flow(), safe_balance()

### Community 211 - "Role"
Cohesion: 0.29
Nodes (4): Role, Admin, Staff, Superuser

### Community 212 - "SyncResult"
Cohesion: 0.33
Nodes (6): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, ApplySummary, PushOutcome, OfflineStatus

### Community 213 - "scripts"
Cohesion: 0.33
Nodes (6): scripts, build, dev, lint, preview, test

### Community 214 - "paymentTerm.ts"
Cohesion: 0.50
Nodes (3): TermCheck, termPayload(), submit()

### Community 215 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

## Knowledge Gaps
- **180 isolated node(s):** `Sale`, `Applied`, `AppliedWithShortage`, `Rejected`, `BadRequest` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1032 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `treasury_service.rs` to `AppJson`, `AppResult`, `AppState`, `expense_repo.rs`, `cash_service.rs`, `AuthUser`, `TreasuryPage.tsx`?**
  _High betweenness centrality (0.397) - this node is a cross-community bridge._
- **What connects `Sale`, `Applied`, `AppliedWithShortage` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.04118404118404118 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `TreasuryPage.tsx` to `Button`, `ErrorBox`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`, `dateTime`, `treasury_service.rs`?**
  _High betweenness centrality (0.397) - this node is a cross-community bridge._
- **Should `LedgerTab.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.0734567901234568 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `handlers/stock.rs`, `purchase_service.rs`, `accounting_service.rs`, `handlers/purchase_orders.rs`, `sync_service.rs`, `notification_service.rs`, `AppJson`, `export_service.rs`, `receivable_service.rs`, `handlers/commissions.rs`, `AppState`, `dto/quote.rs`, `handlers/treasury.rs`, `accounting_export_service.rs`, `unpack.rs`, `report_service.rs`, `sync_pull_service.rs`, `cash_service.rs`, `AuthUser`, `import/mod.rs`, `credit_note_service.rs`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `sale_service.rs`, `inventory_service.rs`, `purchase_order_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `handlers/containers.rs`, `treasury_service.rs`, `user_service.rs`, `import/containers.rs`, `quote_service.rs`, `handlers/customers.rs`, `handlers/invoices.rs`, `template.rs`, `import_repo.rs`, `handlers/purchases.rs`, `commission_service.rs`, `AppError`, `handlers/sales.rs`, `common.rs`, `report_export_service.rs`, `invoice_service.rs`, `import/stock.rs`, `settings_service.rs`, `handlers/sync.rs`?**
  _High betweenness centrality (0.201) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.027374031007751938 - nodes in this community are weakly interconnected._