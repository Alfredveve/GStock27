# Graph Report - GStock27  (2026-12-31)

## Corpus Check
- 566 files · ~347,473 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5861 nodes · 20947 edges · 224 communities (200 shown, 24 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 744 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `408855d4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- totals.ts
- LedgerTab.tsx
- queries.ts
- json
- quote_service.rs
- Notifications.tsx
- AppError
- accounting_service.rs
- sync_service.rs
- lib/api.ts
- Ctx
- report_service.rs
- ui.tsx
- AppJson
- export_service.rs
- handlers/purchases.rs
- customer_service.rs
- Ctx
- dateTime
- unpack.rs
- AppState
- frontend/CLAUDE.md
- AccountRole
- handlers/stock.rs
- dto/accounting.rs
- transfer_repo.rs
- sync_pull_service.rs
- accounting_repo.rs
- cash_service.rs
- Chart
- imports.rs
- ErrorBox
- sheet.rs
- purchase_order_repo.rs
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
- compareDecimal
- vitest
- products.rs
- parties.rs
- app
- common.rs
- user_service.rs
- handlers/treasury.rs
- Button
- dto/sale.rs
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- posData.ts
- purchase_repo.rs
- quote_repo.rs
- AdminPage.tsx
- import/containers.rs
- extract.rs
- accounts.rs
- models/accounting.rs
- ImportPanel.tsx
- AuthUser
- QuoteDetailPage.tsx
- GStock27
- handlers/commissions.rs
- CommissionsPage.tsx
- user_repo.rs
- purchase_order_service.rs
- imports_containers.rs
- routes/mod.rs
- import_repo.rs
- device.ts
- sync_pull_repo.rs
- MovementType
- notification_service.rs
- commission_service.rs
- compilerOptions
- React 19 · TypeScript · TanStack Query · Zustand · React Router 8
- errors/mod.rs
- customer_repo.rs
- Card
- invoice_repo.rs
- Caisse hors ligne — conception
- models/sale.rs
- CashMovementType
- credit_note_repo.rs
- toschema
- handlers/purchases.rs
- common.rs
- sale_return_repo.rs
- stock_negative.rs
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
- dto/purchase_order.rs
- imports_stock.rs
- tests/stock.rs
- sync_repo.rs
- app
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- 2. Feuille de route vers l'achèvement
- jwt.rs
- auth_service.rs
- container_flows.rs
- handlers/transfers.rs
- Comptabilité — conception
- treasury_repo.rs
- cash_repo.rs
- models/customer.rs
- Review Focus
- handlers/purchase_orders.rs
- inventory_repo.rs
- run
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- Trésorerie — conception
- pg-common.ps1
- Design — synchronisation différentielle `GET /sync/pull`
- useOffline.ts
- sale_return_service.rs
- import/mod.rs
- Review Focus
- dto/purchase.rs
- depot_repo.rs
- models/purchase.rs
- tests/purchase_orders.rs
- Review Focus
- postgres
- stock_depots.rs
- receivable_service.rs
- Bonnes pratiques — API Rust, React, Tailwind (GStock27)
- Table
- notification_repo.rs
- draw_row
- Alerte de marge minimale — conception
- import/stock.rs
- serialize
- id_of
- PaymentMethod
- template.rs
- ci.yml
- Routage économe en tokens
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- Devise de l'installation — conception courte
- .oxlintrc.json
- restore.sh
- stock_totals.rs
- backup.sh
- Nettoyage des caches de compilation
- intoparams
- tsconfig.json
- api.rs
- .claude/CLAUDE.md
- helpers/api.ts
- gstock27-backend
- models/catalog.rs
- MovementType
- backend
- frontend-audit
- User
- on
- R
- static_files.rs
- CheckoutDialog.tsx
- Fichiers
- ImportKind
- formatMoney
- Cell
- config/mod.rs
- models/quote.rs
- src/openapi.rs
- invoice_service.rs
- Layout.tsx
- Review Focus
- CLAUDE.md
- handlers/sync.rs
- PriceType
- tests/transfers.rs
- tests/cash.rs
- models/inventory.rs
- sync_snapshot.rs
- Movement
- quotes.ts
- PurchaseSummary
- models/commission.rs
- PurchaseOrder
- Routage économe en tokens
- models/credit_note.rs
- RowKind
- currency.rs
- tests/expenses.rs
- AGENTS.md
- React 19 · TypeScript · TanStack Query · Zustand · React Router 8
- models/invoice.rs
- Tailwind CSS v4
- Nettoyage des caches de compilation

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 559 edges
2. `AppState` - 406 edges
3. `R` - 404 edges
4. `AuthUser` - 371 edges
5. `ErrorBox()` - 203 edges
6. `errorMessage()` - 202 edges
7. `Button()` - 198 edges
8. `Ctx` - 172 edges
9. `formatMoney()` - 167 edges
10. `id_of()` - 152 edges

## Surprising Connections (you probably didn't know these)
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .agents/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts
- `Composants et état` --references--> `useMediaQuery()`  [INFERRED]
  .agents/skills/bonnes-pratiques/react.md → frontend/src/lib/useMediaQuery.ts
- `Composants à réutiliser plutôt que recoder` --references--> `Chips()`  [INFERRED]
  .agents/skills/bonnes-pratiques/tailwind.md → frontend/src/pages/SalesPage.tsx
- `5. Tableaux & listes` --references--> `formatMoney()`  [INFERRED]
  .agents/skills/ui-layout/SKILL.md → frontend/src/lib/money.ts
- `2. Serveur — envoi` --references--> `CreateSale`  [INFERRED]
  docs/superpowers/specs/2026-12-11-offline-pos-design.md → frontend/src/api/types.ts

## Import Cycles
- 1-file cycle: `backend/src/repositories/catalog_repo.rs -> backend/src/repositories/catalog_repo.rs`
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`

## Communities (224 total, 24 thin omitted)

### Community 0 - "totals.ts"
Cohesion: 0.10
Nodes (38): UnitPriceType, Stepper(), useCartRepricing(), CartLine, CartQuote, CatalogPrices, newKey(), PRICE_TYPE_LABEL (+30 more)

### Community 1 - "LedgerTab.tsx"
Cohesion: 0.08
Nodes (62): Task 8 : Écrans Comptabilité, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter, journalQuery() (+54 more)

### Community 2 - "queries.ts"
Cohesion: 0.03
Nodes (115): Task 4: Frontend — logique et requêtes, Task 1 : Plan de comptes et affectations, AuditFilter, BalanceFilter, browserTz, cashKeys, CatalogFilter, catalogKeys (+107 more)

### Community 3 - "json"
Cohesion: 0.05
Nodes (30): dec(), setup(), stock_reconciliation_balanced_after_partial_removal(), actions(), audit_log_rights_and_filters(), fixtures(), Fx, opening_container_party_rules() (+22 more)

### Community 4 - "quote_service.rs"
Cohesion: 0.08
Nodes (31): CancelQuote, ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled (+23 more)

### Community 5 - "Notifications.tsx"
Cohesion: 0.10
Nodes (32): useMarkAllNotificationsRead(), useMarkNotificationRead(), useNotifications(), useStockActivity(), ActivityMovement, AppNotification, StockMovement, StockMovementType (+24 more)

### Community 6 - "AppError"
Cohesion: 0.03
Nodes (70): AppError, AccountPending, BadRequest, BelowThreshold, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden (+62 more)

### Community 7 - "accounting_service.rs"
Cohesion: 0.27
Nodes (21): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+13 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.11
Nodes (33): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+25 more)

### Community 9 - "lib/api.ts"
Cohesion: 0.09
Nodes (34): useCancelExpense(), useChangePassword(), useExpense(), useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading() (+26 more)

### Community 10 - "Ctx"
Cohesion: 0.09
Nodes (52): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+44 more)

### Community 11 - "report_service.rs"
Cohesion: 0.07
Nodes (52): ContainersSummary, CountValue, Dashboard, Period, SalesGroupBy, Day, Product, Seller (+44 more)

### Community 12 - "ui.tsx"
Cohesion: 0.06
Nodes (67): Task 5: Frontend — écrans, downloadCreditNote(), downloadInvoice(), NonCreditMethod, useCancelSale(), useCashSession(), useContainerOperation(), useCreatePurchase() (+59 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (44): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+36 more)

### Community 14 - "export_service.rs"
Cohesion: 0.06
Nodes (21): amounts_note_names_currency(), BODY, BODY_SMALL, BOLD, BRAND, FONT_SIZE, glyph_units(), INK (+13 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.09
Nodes (36): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType, Adjustment, CustomerOut, CustomerReturn (+28 more)

### Community 16 - "customer_service.rs"
Cohesion: 0.09
Nodes (37): CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer, AppResult, create(), get() (+29 more)

### Community 17 - "Ctx"
Cohesion: 0.07
Nodes (27): cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity(), month_first() (+19 more)

### Community 18 - "dateTime"
Cohesion: 0.06
Nodes (75): PurchaseOrderFilter, useAuditLogs(), useClosePurchaseOrder(), useCreditNotes(), useInvoices(), usePurchaseOrder(), usePurchaseOrders(), usePurchases() (+67 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "AppState"
Cohesion: 0.09
Nodes (32): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+24 more)

### Community 21 - "frontend/CLAUDE.md"
Cohesion: 0.06
Nodes (58): Task 1: Migration et types `opening`, ContainerOperationInput, CreatePurchaseInput, CreatePurchaseOrderInput, ReceivePurchaseOrderInput, Container, ContainerMovementType, CURRENCY_PRESETS (+50 more)

### Community 22 - "AccountRole"
Cohesion: 0.08
Nodes (21): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+13 more)

### Community 23 - "handlers/stock.rs"
Cohesion: 0.14
Nodes (25): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, DepotStockTotalView, DepotTotalView, MovementListParams, ProductTotalView (+17 more)

### Community 24 - "dto/accounting.rs"
Cohesion: 0.10
Nodes (26): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksView, EntryView, JournalExportFormat, Csv (+18 more)

### Community 25 - "transfer_repo.rs"
Cohesion: 0.26
Nodes (9): find(), insert(), insert_line(), lines(), list(), NewLine, NewTransfer, set_total_value() (+1 more)

### Community 26 - "sync_pull_service.rs"
Cohesion: 0.15
Nodes (17): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage (+9 more)

### Community 27 - "accounting_repo.rs"
Cohesion: 0.10
Nodes (53): OfflineShortageView, auxiliary_frozen(), cash_surpluses(), category_exists(), closed_periods(), commission_payouts_in_period(), customer_payments_in_period(), delete_account() (+45 more)

### Community 28 - "cash_service.rs"
Cohesion: 0.10
Nodes (37): CashMovementParams, CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams (+29 more)

### Community 29 - "Chart"
Cohesion: 0.37
Nodes (4): category_default(), Chart, DepotInfo, TreasuryInfo

### Community 30 - "imports.rs"
Cohesion: 0.20
Nodes (7): ImportListParams, TemplateParams, kind_of(), list(), run(), template(), list()

### Community 31 - "ErrorBox"
Cohesion: 0.05
Nodes (92): 1. Règle d'or : palette inchangée, 1. Règle d'or : palette inchangée, AdjustmentInput, invalidateStock(), StockSort, useAllContainers(), useCashSessionById(), useContainerMovements() (+84 more)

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
Nodes (34): PackagingInfo, activity(), add_stock(), adjust(), DEFAULT_HORIZON_DAYS, Delta, factor(), list() (+26 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.13
Nodes (31): ChecksParams, DraftLine, is_valid_number(), any_open(), balance(), check_balanced(), checks(), close() (+23 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.17
Nodes (25): add_balance(), balances_for(), balances_tx(), depot_is_active(), depot_summaries(), depot_totals(), DepotSummaryRow, DepotTotalRow (+17 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.25
Nodes (35): walk_in(), bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage() (+27 more)

### Community 39 - "AuthUser"
Cohesion: 0.08
Nodes (51): BalancesResponse, CompositionIn, ContainerListParams, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse (+43 more)

### Community 40 - "tests/containers.rs"
Cohesion: 0.47
Nodes (6): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty()

### Community 41 - "handlers/audit.rs"
Cohesion: 0.25
Nodes (3): AuditLogView, AuditFilter, list()

### Community 42 - "sale_service.rs"
Cohesion: 0.09
Nodes (30): CancelSale, cancel(), create(), get(), list(), cancel(), CANCELLERS, create() (+22 more)

### Community 43 - "react"
Cohesion: 0.09
Nodes (48): Fichiers modèles, Fichiers modèles, Task 5: Frontend — types, requêtes, logique, invalidateTreasury(), useCreateExpense(), useExpenseCategories(), useExpenses(), useExpenseSummary() (+40 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.13
Nodes (26): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+18 more)

### Community 45 - "accounting_close.rs"
Cohesion: 0.20
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 46 - "tests/purchases.rs"
Cohesion: 0.20
Nodes (13): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id(), dec() (+5 more)

### Community 47 - "compareDecimal"
Cohesion: 0.10
Nodes (29): Montants, Montants, Task 6: Type `containers`, Customer, SaleResponse, checkPayment(), CustomerForm, customerForm() (+21 more)

### Community 48 - "vitest"
Cohesion: 0.03
Nodes (76): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-dom@^19.3.1 (+68 more)

### Community 49 - "products.rs"
Cohesion: 0.10
Nodes (27): ProductKind, Product, Service, ImportCtx, process(), BARCODE_MAX, category_id(), Cells (+19 more)

### Community 50 - "parties.rs"
Cohesion: 0.14
Nodes (26): ADDRESS, ADDRESS_MAX, BALANCE, CODE, CODE_MAX, CREDIT_LIMIT, CUSTOMER_COLUMNS, CUSTOMER_EXAMPLE (+18 more)

### Community 51 - "app"
Cohesion: 0.05
Nodes (38): app, applicationId, authentication, env, excludePaths, host, openApiConf, testPath (+30 more)

### Community 52 - "common.rs"
Cohesion: 0.13
Nodes (18): ListParams, CreateDepot, DepotResponse, UpdateDepot, create(), get(), list(), update() (+10 more)

### Community 53 - "user_service.rs"
Cohesion: 0.06
Nodes (53): ChangePassword, CreateUser, PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse, ResetPassword, UpdateUser (+45 more)

### Community 54 - "handlers/treasury.rs"
Cohesion: 0.12
Nodes (19): double_option(), CreateBankAccount, CreateTransfer, EntryKind, Adjustment, BankIn, BankOut, Opening (+11 more)

### Community 55 - "Button"
Cohesion: 0.08
Nodes (56): useAddPackaging(), useCatalog(), useCatalogUpdated(), useCategories(), useComposition(), useCreateProduct(), useDepotStockByProduct(), useMarginSettings() (+48 more)

### Community 56 - "dto/sale.rs"
Cohesion: 0.22
Nodes (9): CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleStatusParam, Cancelled, Completed (+1 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (22): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+14 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.14
Nodes (20): optional_text(), accessible(), claim(), create_bank(), DEFAULT_LIMIT, Entry, key_of(), list_accounts() (+12 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.17
Nodes (22): applicable_prices(), count_products_in_category(), delete_category(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category() (+14 more)

### Community 60 - "posData.ts"
Cohesion: 0.13
Nodes (31): Task 9: Caisse sur l'instantané et encaissement hors ligne, useCompositions(), useCustomers(), useStock(), CompositionItem, local(), PosQuery, usePosCompositions() (+23 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.12
Nodes (27): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+19 more)

### Community 63 - "AdminPage.tsx"
Cohesion: 0.08
Nodes (45): nextOffset(), useAllDepots(), useCommissionRates(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useResetRequests(), useSaveDepot() (+37 more)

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

### Community 68 - "ImportPanel.tsx"
Cohesion: 0.14
Nodes (25): Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useImportApply(), useImportCheck(), useImports(), ImportKind (+17 more)

### Community 69 - "AuthUser"
Cohesion: 0.06
Nodes (59): AccountView, BalanceExportParams, BalanceParams, CreateAccount, JournalExportParams, JournalParams, JournalView, LedgerExportParams (+51 more)

### Community 70 - "QuoteDetailPage.tsx"
Cohesion: 0.12
Nodes (24): CreateTransferInput, useCancelQuote(), useCreateTransfer(), useCustomer(), useDepots(), useProducts(), useQuote(), QuoteBadge() (+16 more)

### Community 71 - "GStock27"
Cohesion: 0.08
Nodes (22): 1. Construire le paquet (poste de développement), 2. Installer (PC serveur, PowerShell administrateur), A. PC Windows au dépôt, B. Serveur Linux en ligne (Debian/Ubuntu), Caisse hors ligne, Contrôles après installation, HTTPS sur le réseau local (requis pour la caisse hors ligne), Mise en production (+14 more)

### Community 72 - "handlers/commissions.rs"
Cohesion: 0.19
Nodes (12): CommissionEventView, CommissionList, CommissionRow, CommissionStatement, MonthParams, PayCommission, SetCommissionRate, list() (+4 more)

### Community 73 - "CommissionsPage.tsx"
Cohesion: 0.22
Nodes (18): useCommissions(), useCommissionStatement(), usePayCommission(), CommissionRow, currentMonth(), EVENT_LABEL, monthLabel(), pad() (+10 more)

### Community 74 - "user_repo.rs"
Cohesion: 0.20
Nodes (18): admin_exists(), delete(), depot_ids(), depot_ids_for(), depot_ids_tx(), find_by_id(), find_by_username(), find_for_update() (+10 more)

### Community 75 - "purchase_order_service.rs"
Cohesion: 0.19
Nodes (17): CreatePurchaseLine, Finish, finish(), Cancel, Close, get(), list(), load() (+9 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.13
Nodes (6): api(), api_v1(), finish(), router(), router_with_static(), static_headers()

### Community 78 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 79 - "device.ts"
Cohesion: 0.10
Nodes (26): Task 10: Poste de caisse, garde-fous et indicateur, File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products` (+18 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "notification_service.rs"
Cohesion: 0.12
Nodes (14): NotificationListParams, ReadAllResult, get(), issue(), list(), pdf(), list(), read() (+6 more)

### Community 83 - "commission_service.rs"
Cohesion: 0.12
Nodes (24): Claim, claim(), New, Replay, store_response(), commission(), d(), exact_commission_and_floor() (+16 more)

### Community 84 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, allowArbitraryExtensions, allowImportingTsExtensions, erasableSyntaxOnly, jsx, lib, module, moduleDetection (+11 more)

### Community 85 - "React 19 · TypeScript · TanStack Query · Zustand · React Router 8"
Cohesion: 0.13
Nodes (11): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest), Avant de rendre la main (+3 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.22
Nodes (12): CustomerFilter, find(), find_by_phone(), insert(), ledger(), list(), lock(), lock_phone() (+4 more)

### Community 88 - "Card"
Cohesion: 0.08
Nodes (56): useCancelInventory(), useCountInventory(), useDashboard(), useInventory(), useInventoryWrite(), useSalesReport(), useValidateInventory(), InventoryLine (+48 more)

### Community 89 - "invoice_repo.rs"
Cohesion: 0.27
Nodes (9): InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines(), list() (+1 more)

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
Cohesion: 0.26
Nodes (9): CreditNoteLine, CreditNoteFilter, find(), insert(), insert_line(), lines(), list(), NewCreditNote (+1 more)

### Community 94 - "toschema"
Cohesion: 0.31
Nodes (3): Currency, MarginSettings, Depot

### Community 95 - "handlers/purchases.rs"
Cohesion: 0.27
Nodes (12): CreateSupplier, UpdateSupplier, create(), create_supplier(), created_or_replayed(), get(), get_supplier(), ledger() (+4 more)

### Community 96 - "common.rs"
Cohesion: 0.14
Nodes (13): DEFAULT_LIMIT, MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse(), patch() (+5 more)

### Community 97 - "sale_return_repo.rs"
Cohesion: 0.10
Nodes (22): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturnResponse, create() (+14 more)

### Community 98 - "stock_negative.rs"
Cohesion: 0.38
Nodes (17): add_bottles(), add_stock_covers_negative_balance_by_unpacking(), balance(), ctx(), entry_at_zero_with_inexact_cump_leaves_no_residue(), entry_landing_at_zero_at_other_cost(), entry_staying_negative_at_higher_cost(), info() (+9 more)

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
Cohesion: 0.11
Nodes (28): ExportFormatParam, Pdf, Xlsx, PeriodParams, SalesExportParams, SalesReportParams, StockExportParams, attachment() (+20 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "commission_repo.rs"
Cohesion: 0.28
Nodes (13): current_rates(), events(), insert_payout(), local_today(), lock_seller(), month_bounds(), NewPayout, payouts_for_period() (+5 more)

### Community 108 - "receivable_repo.rs"
Cohesion: 0.27
Nodes (6): LedgerDayRow, OverdueCustomer, current_term(), ledger_rows(), set_term(), today()

### Community 109 - "dto/purchase_order.rs"
Cohesion: 0.15
Nodes (12): CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived, Pending (+4 more)

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "sync_repo.rs"
Cohesion: 0.24
Nodes (17): BalanceRow, balances(), compositions(), ContainerLink, ContainerRow, containers(), customer_containers(), CustomerRow (+9 more)

### Community 113 - "app"
Cohesion: 0.15
Nodes (12): app, applicationId, env, excludePaths, host, hawk, spider, ajax (+4 more)

### Community 114 - "Commandes fournisseurs — conception"
Cohesion: 0.14
Nodes (13): Anti-objectifs, Approches, Commandes fournisseurs — conception, Conception, Données (migration `0019_purchase_orders.sql`), Frontend (`features/purchases/`, `ManagerOnly`), Intention, Laissé au développeur (+5 more)

### Community 115 - "tests/openapi.rs"
Cohesion: 0.21
Nodes (7): collect_refs(), declared_routes(), documented_routes(), METHODS, openapi_covers_every_route(), openapi_path_params_are_named(), openapi_refs_are_defined()

### Community 116 - "settings_service.rs"
Cohesion: 0.16
Nodes (19): SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin(), currency(), fetch() (+11 more)

### Community 117 - "2. Feuille de route vers l'achèvement"
Cohesion: 0.13
Nodes (14): 0. Passe de stabilisation (2026-12-31), 1. Rapport de contrôles, 2. Feuille de route vers l'achèvement, Avancement du projet GStock27 et feuille de route, Corrigé ensuite, Critères de fin, Défauts confirmés et corrigés, Défauts ouverts (+6 more)

### Community 118 - "jwt.rs"
Cohesion: 0.17
Nodes (7): Claims, JwtKeys, rejects_expired(), rejects_other_secret_and_tampering(), roundtrip(), SECRET, encode()

### Community 119 - "auth_service.rs"
Cohesion: 0.22
Nodes (9): BootstrapAdmin, LoginRequest, LoginResponse, MeResponse, login(), me(), bootstrap_admin(), login() (+1 more)

### Community 120 - "container_flows.rs"
Cohesion: 0.47
Nodes (9): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+1 more)

### Community 121 - "handlers/transfers.rs"
Cohesion: 0.15
Nodes (10): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse, create() (+2 more)

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 124 - "cash_repo.rs"
Cohesion: 0.28
Nodes (12): balance(), close(), find(), insert_movement(), insert_session(), list(), lock(), lock_open_for() (+4 more)

### Community 126 - "Review Focus"
Cohesion: 0.15
Nodes (12): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 3: Endpoint `sync/push` (ventes hors ligne) (+4 more)

### Community 127 - "handlers/purchase_orders.rs"
Cohesion: 0.36
Nodes (9): ClosePurchaseOrder, PurchaseOrderResponse, cancel(), close(), create(), created_or_replayed(), get(), list() (+1 more)

### Community 128 - "inventory_repo.rs"
Cohesion: 0.29
Nodes (11): current_balance(), find(), insert(), lines(), list(), lock(), mark_cancelled(), mark_validated() (+3 more)

### Community 129 - "run"
Cohesion: 0.18
Nodes (11): defaults, name, runs-on, defaults, run, defaults, name, runs-on (+3 more)

### Community 130 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.12
Nodes (16): Agents et sous-agents, API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal), Borrowing (emprunt) et lifetimes, Couches (sens unique), Erreurs, Handler, Migrations, Montants et nombres (+8 more)

### Community 131 - "Trésorerie — conception"
Cohesion: 0.17
Nodes (11): Anti-objectifs, API (sous `/api/v1`), Approches, Hors périmètre (v1), Intention, Laissé au constructeur, Mise en service, Objectifs (+3 more)

### Community 132 - "pg-common.ps1"
Cohesion: 0.24
Nodes (3): Find-PgTool(), Get-DatabaseUrl(), Set-UrlDatabase()

### Community 133 - "Design — synchronisation différentielle `GET /sync/pull`"
Cohesion: 0.17
Nodes (11): 1. Constat (vérifié dans le code), 2. Pièges à traiter avant tout code, 3. Périmètre, 4. Contrat, 5. Décisions à valider, 6. Ordre de construction (inchangé dans la chronologie), 7. Révisions à l'implémentation (étape 2), Côté frontend (plus tard, après validation backend) (+3 more)

### Community 134 - "useOffline.ts"
Cohesion: 0.10
Nodes (47): Task 7: Stockage local (IndexedDB) et appareil, OfflineSale, SyncError, SyncOperation, SyncResult, SyncSnapshot, OfflineSchema, openOfflineDb() (+39 more)

### Community 135 - "sale_return_service.rs"
Cohesion: 0.05
Nodes (39): CreditNoteResponse, get(), list(), pdf(), AuditEntry, document(), get(), issue_for_return() (+31 more)

### Community 136 - "import/mod.rs"
Cohesion: 0.12
Nodes (17): DataImportView, ImportMode, Apply, Check, ImportParams, ImportReport, ImportSummary, columns() (+9 more)

### Community 137 - "Review Focus"
Cohesion: 0.17
Nodes (11): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 3: Versements, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans (+3 more)

### Community 138 - "dto/purchase.rs"
Cohesion: 0.28
Nodes (6): CreatePurchase, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment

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
Cohesion: 0.12
Nodes (20): OverdueParams, PaymentTermRequest, PaymentTermView, get_payment_term(), overdue(), put_payment_term(), credit_without_debt_is_dropped(), d() (+12 more)

### Community 146 - "Bonnes pratiques — API Rust, React, Tailwind (GStock27)"
Cohesion: 0.15
Nodes (9): Avant de rendre la main, Bonnes pratiques — API Rust, React, Tailwind (GStock27), Erreurs fréquentes, Où lire, Composants à réutiliser plutôt que recoder, Rythme, Tailwind CSS v4, Thème (+1 more)

### Community 147 - "Table"
Cohesion: 0.23
Nodes (13): col_widths(), Column, column_header(), columns_fit_between_margins(), DocHeader, money_column(), numeric_column(), page_size() (+5 more)

### Community 148 - "notification_repo.rs"
Cohesion: 0.44
Nodes (6): insert_for_depot(), insert_for_managers_once(), list(), mark_all_read(), mark_read(), unread_count()

### Community 149 - "draw_row"
Cohesion: 0.35
Nodes (16): doc_header(), draw_header(), draw_notes(), draw_row(), first_body_top(), fit(), footer(), hline() (+8 more)

### Community 150 - "Alerte de marge minimale — conception"
Cohesion: 0.18
Nodes (10): Alerte de marge minimale — conception, Anti-objectifs, Approches, Décision de méthode de coût, Intention, Non-objectifs (v1), Objectifs, Questions ouvertes (+2 more)

### Community 151 - "import/stock.rs"
Cohesion: 0.21
Nodes (8): COLUMNS, EXAMPLE, Line, PACKAGING, QUANTITY, REASON, SKU, UNIT_COST

### Community 152 - "serialize"
Cohesion: 0.24
Nodes (4): NotificationPage, NotificationRow, Transfer, TransferLine

### Community 153 - "id_of"
Cohesion: 0.09
Nodes (40): biere(), create_product_with_packagings(), delete_category_only_when_unused(), packaging_rules(), price_by_unit_rule(), price_validation_is_strict(), services_and_permissions(), id_of() (+32 more)

### Community 154 - "PaymentMethod"
Cohesion: 0.29
Nodes (6): PaymentMethod, BankTransfer, Card, Cash, Credit, MobileMoney

### Community 155 - "template.rs"
Cohesion: 0.18
Nodes (9): TemplateFormat, Csv, Xlsx, XLSX_CONTENT_TYPE, csv(), csv_field(), template(), xlsx() (+1 more)

### Community 156 - "ci.yml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)"
Cohesion: 0.15
Nodes (13): Agents et sous-agents, API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal), Borrowing (emprunt) et lifetimes, Couches (sens unique), Erreurs, Handler, Migrations, Montants et nombres (+5 more)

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

### Community 169 - "api.rs"
Cohesion: 0.27
Nodes (11): get(), health_returns_503_when_db_down(), me_with_invalid_token_is_401(), me_without_token_is_401(), nul_byte_in_json_is_400(), nul_byte_in_query_is_400(), responses_carry_nosniff_header(), send() (+3 more)

### Community 171 - "helpers/api.ts"
Cohesion: 0.22
Nodes (10): Exploitation GStock27, Exploitation GStock27, api(), json(), Seed, seedSale(), tokenFor(), ADMIN (+2 more)

### Community 181 - "models/catalog.rs"
Cohesion: 0.64
Nodes (3): Category, Packaging, Product

### Community 182 - "MovementType"
Cohesion: 0.17
Nodes (11): MovementType, Adjustment, Inventory, Opening, Receipt, Sale, SaleCancel, SaleReturn (+3 more)

### Community 183 - "backend"
Cohesion: 0.33
Nodes (6): env, name, runs-on, CARGO_TERM_COLOR, DATABASE_URL, backend

### Community 184 - "frontend-audit"
Cohesion: 0.50
Nodes (4): defaults, name, runs-on, frontend-audit

### Community 185 - "User"
Cohesion: 0.23
Nodes (5): Role, Admin, Staff, Superuser, User

### Community 186 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 187 - "R"
Cohesion: 0.09
Nodes (45): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+37 more)

### Community 188 - "static_files.rs"
Cohesion: 0.28
Nodes (12): api_stays_json_under_static_mode(), files_outside_static_dir_are_never_served(), get(), hashed_assets_are_cached_permanently(), header_of(), INDEX, index_and_app_routes_serve_index_html(), SCRIPT (+4 more)

### Community 189 - "CheckoutDialog.tsx"
Cohesion: 0.10
Nodes (33): ConvertQuoteInput, useConvertQuote(), useCreateSale(), CreateSale, PaymentMethod, WalkIn, canSellOffline(), isProvisional() (+25 more)

### Community 190 - "Fichiers"
Cohesion: 0.17
Nodes (11): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock, Task 5 : Périodes et clôture (+3 more)

### Community 191 - "ImportKind"
Cohesion: 0.20
Nodes (7): ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers

### Community 192 - "formatMoney"
Cohesion: 0.08
Nodes (47): useCashMovement(), useCashMovements(), useCloseCashSession(), useCustomerLedger(), useCustomerPayment(), useSaveCustomer(), useSessionUpdated(), useSupplierLedger() (+39 more)

### Community 193 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 194 - "config/mod.rs"
Cohesion: 0.26
Nodes (6): Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or()

### Community 196 - "src/openapi.rs"
Cohesion: 0.21
Nodes (4): API_PREFIX, ApiDoc, BearerAuth, document()

### Community 197 - "invoice_service.rs"
Cohesion: 0.18
Nodes (14): InvoiceListParams, InvoiceResponse, IssueInvoice, doc_party(), document(), get(), issue(), list() (+6 more)

### Community 199 - "Layout.tsx"
Cohesion: 0.07
Nodes (40): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27, 2. Structure globale & navigation (`components/Layout.tsx`) (+32 more)

### Community 200 - "Review Focus"
Cohesion: 0.29
Nodes (6): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 201 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 202 - "handlers/sync.rs"
Cohesion: 0.40
Nodes (4): SyncPullParams, pull(), push(), snapshot()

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

### Community 208 - "Movement"
Cohesion: 0.40
Nodes (6): ActivityMovement, BalanceRow, Movement, ReplenishmentRow, SoldRow, StockItemRow

### Community 209 - "quotes.ts"
Cohesion: 0.27
Nodes (8): CreateQuoteInput, PriceType, DEFAULT_VALIDITY_DAYS, localDate(), quotePayload(), QuoteState, STATE_LABEL, line

### Community 210 - "PurchaseSummary"
Cohesion: 0.33
Nodes (9): 0. Commandes, 0. Commandes, Task 1: Schéma, création, liste, détail, API (Admin/Superuser + accès dépôt, comme les achats), ContainerMovementView, PurchaseSummary, SaleSummary, Query (+1 more)

### Community 211 - "models/commission.rs"
Cohesion: 0.61
Nodes (3): CommissionPayout, CommissionRate, MarginEvent

### Community 212 - "PurchaseOrder"
Cohesion: 0.53
Nodes (3): OrderReceipt, PurchaseOrder, PurchaseOrderLine

### Community 213 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 215 - "RowKind"
Cohesion: 0.50
Nodes (4): RowKind, Body, Summary, Total

### Community 216 - "currency.rs"
Cohesion: 0.54
Nodes (5): admin_sets_currency_and_it_is_audited(), get_currency_defaults_to_fcfa(), gnf(), put_currency_rejects_bad_denominations(), put_currency_requires_admin()

### Community 217 - "tests/expenses.rs"
Cohesion: 0.54
Nodes (4): category(), expense(), expenses_flow(), safe_balance()

### Community 218 - "AGENTS.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 219 - "React 19 · TypeScript · TanStack Query · Zustand · React Router 8"
Cohesion: 0.29
Nodes (7): Accessibilité, Composants et état, Formulaire : recette, Hooks de requête, Où va quoi, React 19 · TypeScript · TanStack Query · Zustand · React Router 8, Tests (vitest)

### Community 221 - "Tailwind CSS v4"
Cohesion: 0.40
Nodes (5): Composants à réutiliser plutôt que recoder, Rythme, Tailwind CSS v4, Thème, Écrire les classes

## Knowledge Gaps
- **180 isolated node(s):** `Pdf`, `Xlsx`, `Pdf`, `Xlsx`, `Cash` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1071 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `sale_return_service.rs` to `AuthUser`, `AppError`, `AuthUser`, `react`, `AppJson`, `customer_service.rs`, `commission_service.rs`, `AppState`, `treasury_service.rs`, `treasury_repo.rs`?**
  _High betweenness centrality (0.406) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `ErrorBox()` (e.g. with `1. Règle d'or : palette inchangée` and `1. Règle d'or : palette inchangée`) actually correct?**
  _`ErrorBox()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Pdf`, `Xlsx`, `Pdf` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `totals.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.10227936879018118 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `customer_service.rs` to `quote_service.rs`, `AppError`, `sale_return_service.rs`, `accounting_service.rs`, `import/mod.rs`, `sync_service.rs`, `report_service.rs`, `AppJson`, `export_service.rs`, `receivable_service.rs`, `Table`, `AppState`, `handlers/stock.rs`, `import/stock.rs`, `sync_pull_service.rs`, `template.rs`, `cash_service.rs`, `imports.rs`, `stock_service.rs`, `accounting_close_service.rs`, `AuthUser`, `sale_service.rs`, `inventory_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `user_service.rs`, `handlers/treasury.rs`, `treasury_service.rs`, `import/containers.rs`, `AuthUser`, `invoice_service.rs`, `handlers/commissions.rs`, `handlers/sync.rs`, `purchase_order_service.rs`, `import_repo.rs`, `notification_service.rs`, `commission_service.rs`, `errors/mod.rs`, `handlers/purchases.rs`, `common.rs`, `sale_return_repo.rs`, `report_export_service.rs`, `settings_service.rs`, `jwt.rs`, `auth_service.rs`, `handlers/transfers.rs`, `handlers/purchase_orders.rs`?**
  _High betweenness centrality (0.247) - this node is a cross-community bridge._
- **Should `LedgerTab.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.07792207792207792 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `react` to `Bonnes pratiques — API Rust, React, Tailwind (GStock27)`, `dateTime`, `sale_return_service.rs`?**
  _High betweenness centrality (0.206) - this node is a cross-community bridge._