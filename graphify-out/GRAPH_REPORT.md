# Graph Report - GStock27  (2026-12-27)

## Corpus Check
- 544 files · ~331,196 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 9 file(s) not represented in the graph (top: (none) 6, .example 2, .service 1)

## Summary
- 5741 nodes · 20308 edges · 210 communities (188 shown, 22 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 702 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a4a6e6ae`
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
- parseAmountInput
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
- AppState
- import/mod.rs
- api.ts
- sheet.rs
- handlers/purchase_orders.rs
- with
- stock_service.rs
- accounting_close_service.rs
- stock_repo.rs
- sync_push.rs
- container_service.rs
- tests/containers.rs
- Sheet
- sale_service.rs
- react
- inventory_service.rs
- accounting_close.rs
- account_service.rs
- money.ts
- package.json
- products.rs
- parties.rs
- app
- common.rs
- handlers/containers.rs
- dateTime
- Button
- serialize
- sale_repo.rs
- treasury_service.rs
- catalog_repo.rs
- user_service.rs
- purchase_repo.rs
- quote_repo.rs
- CommissionsPage.tsx
- import/containers.rs
- extract.rs
- quote_service.rs
- models/depot.rs
- handlers/customers.rs
- template.rs
- ContainerMovement
- GStock27
- inventory_repo.rs
- posData.ts
- sale_return_repo.rs
- Layout.tsx
- imports_containers.rs
- routes/mod.rs
- import_repo.rs
- device.ts
- sync_pull_repo.rs
- MovementType
- import/mod.rs
- commission_service.rs
- compilerOptions
- API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)
- AppError
- customer_repo.rs
- DashboardPage.tsx
- invoice_repo.rs
- Caisse hors ligne — conception
- OperationForm.tsx
- CashMovementType
- credit_note_repo.rs
- handlers/sales.rs
- stock_negative.rs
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
- useOffline.ts
- cash_repo.rs
- imports_stock.rs
- tests/stock.rs
- import/stock.rs
- app
- Commandes fournisseurs — conception
- tests/openapi.rs
- settings_service.rs
- tests/purchases.rs
- static_files.rs
- handlers/sync.rs
- container_flows.rs
- dto/transfer.rs
- Comptabilité — conception
- treasury_repo.rs
- Notifications.tsx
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
- transfer_service.rs
- tests/sync_pull.rs
- Review Focus
- MovementType
- depot_repo.rs
- models/purchase.rs
- id_of
- Review Focus
- postgres
- tests/purchase_orders.rs
- receivable_service.rs
- main.tsx
- deserialize
- expense_service.rs
- models/quote.rs
- Alerte de marge minimale — conception
- report_service.rs
- models/transfer.rs
- tests/treasury.rs
- PaymentMethod
- Cell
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
- vite.config.ts
- Fichiers
- availability.ts
- dto/sync_pull.rs
- Review Focus
- walkIn.ts
- CLAUDE.md
- PriceType
- handlers/invoices.rs
- accounting_chart.rs
- Disposition UI/UX — GStock27
- db.ts
- tests/transfers.rs
- dto/container.rs
- models/inventory.rs
- ContainerMovement
- Role
- scripts
- paymentTerm.ts
- RowKind

## God Nodes (most connected - your core abstractions)
1. `AppResult` - 557 edges
2. `AppState` - 404 edges
3. `R` - 395 edges
4. `AuthUser` - 369 edges
5. `Button()` - 194 edges
6. `ErrorBox()` - 193 edges
7. `errorMessage()` - 193 edges
8. `Ctx` - 169 edges
9. `formatMoney()` - 159 edges
10. `id_of()` - 149 edges

## Surprising Connections (you probably didn't know these)
- `Task 6: Lecture « à régulariser » et traçabilité des ventes` --references--> `SaleResponse`  [INFERRED]
  docs/superpowers/plans/2026-12-11-offline-pos.md → frontend/src/api/types.ts
- `Task 1: Schéma, création, liste, détail` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/plans/2026-12-09-purchase-orders.md → frontend/src/api/types.ts
- `API (Admin/Superuser + accès dépôt, comme les achats)` --references--> `PurchaseSummary`  [INFERRED]
  docs/superpowers/specs/2026-12-09-purchase-orders-design.md → frontend/src/api/types.ts
- `Task 1: Migration et types `opening`` --references--> `ContainerMovementType`  [INFERRED]
  docs/superpowers/plans/2026-12-12-data-import.md → frontend/src/api/types.ts
- `Où va quoi` --references--> `ApiError`  [INFERRED]
  .claude/skills/bonnes-pratiques/react.md → frontend/src/lib/api.ts

## Import Cycles
- 2-file cycle: `backend/src/services/import/mod.rs -> backend/src/services/import/sheet.rs -> backend/src/services/import/mod.rs`
- 2-file cycle: `backend/src/services/purchase_order_service.rs -> backend/src/services/purchase_service.rs -> backend/src/services/purchase_order_service.rs`
- 2-file cycle: `backend/src/services/accounting_close_service.rs -> backend/src/services/accounting_service.rs -> backend/src/services/accounting_close_service.rs`
- 2-file cycle: `backend/src/services/quote_service.rs -> backend/src/services/sale_service.rs -> backend/src/services/quote_service.rs`

## Communities (210 total, 22 thin omitted)

### Community 0 - "money.ts"
Cohesion: 0.05
Nodes (84): ConvertQuoteInput, CreateQuoteInput, useConvertQuote(), useCreateQuote(), useCreateSale(), Customer, PaymentMethod, PriceType (+76 more)

### Community 1 - "LedgerTab.tsx"
Cohesion: 0.07
Nodes (66): Task 8 : Écrans Comptabilité, BalanceFilter, balanceQuery(), downloadBalance(), downloadJournal(), downloadLedger(), invalidateAccounting(), JournalFilter (+58 more)

### Community 2 - "queries.ts"
Cohesion: 0.02
Nodes (140): 0. Commandes, Fichiers modèles, Task 4: Frontend — logique et requêtes, Task 3: Versements, Task 1 : Plan de comptes et affectations, AdjustmentInput, AuditFilter, browserTz (+132 more)

### Community 3 - "id_of"
Cohesion: 0.05
Nodes (38): dec(), setup(), stock_reconciliation_balanced_after_partial_removal(), actions(), audit_log_rights_and_filters(), category(), expense(), expenses_flow() (+30 more)

### Community 4 - "handlers/stock.rs"
Cohesion: 0.14
Nodes (22): ActivityParams, AdjustmentLine, AdjustmentRequest, BalanceView, DepotTotalView, MovementListParams, ProductTotalView, ReplenishmentPackaging (+14 more)

### Community 5 - "ImportPanel.tsx"
Cohesion: 0.07
Nodes (40): Task 4: Écran « Devise » de l'Administration, documentation, Task 9: Écran « Reprise des données », downloadTemplate(), ImportRequest, runImport(), useImportApply(), useImportCheck(), useSetCurrency() (+32 more)

### Community 6 - "purchase_service.rs"
Cohesion: 0.07
Nodes (43): CreatePurchase, CreatePurchaseLine, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse, SupplierListParams, SupplierPayment (+35 more)

### Community 7 - "accounting_service.rs"
Cohesion: 0.27
Nodes (21): DraftEntry, AccountRef, COUNTER, draft(), EntryBuilder, expenses_entries(), flows_entries(), in_range() (+13 more)

### Community 8 - "sync_service.rs"
Cohesion: 0.13
Nodes (26): default_price_type(), OfflineSale, OfflineSaleLine, Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot (+18 more)

### Community 9 - "AccountRole"
Cohesion: 0.06
Nodes (28): AccountRole, .ALL, BankTransfer, Card, CashRegister, CashShortage, Commissions, ContainerDeposits (+20 more)

### Community 10 - "Ctx"
Cohesion: 0.09
Nodes (51): balance(), depot_setup(), entries_by_type(), entry_lines(), find_entry(), journal(), open_session(), Row (+43 more)

### Community 11 - "notification_service.rs"
Cohesion: 0.09
Nodes (16): AuditListParams, NotificationListParams, NotificationPage, ReadAllResult, list(), list(), read(), read_all() (+8 more)

### Community 12 - "parseAmountInput"
Cohesion: 0.05
Nodes (73): Task 6: Type `containers`, NonCreditMethod, useCreatePurchase(), useCreatePurchaseOrder(), useReceivePurchaseOrder(), useSaveSupplier(), useSupplier(), InventoryLine (+65 more)

### Community 13 - "AppJson"
Cohesion: 0.09
Nodes (42): BaseUnitInput, CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse, UpdateCategory, UpdatePackaging (+34 more)

### Community 14 - "export_service.rs"
Cohesion: 0.07
Nodes (49): BODY, BODY_SMALL, BOLD, BRAND, col_widths(), Column, column_header(), columns_fit_between_margins() (+41 more)

### Community 15 - "handlers/purchases.rs"
Cohesion: 0.18
Nodes (21): add_composition(), add_customer(), add_empty(), add_supplier(), clear_composition(), composition_for(), customer_balances(), depot_balances() (+13 more)

### Community 16 - "AppResult"
Cohesion: 0.08
Nodes (36): AppResult, audit_code(), audit_credit(), charge_sale(), check_credit(), create(), credit_back(), credit_limit_is_inclusive() (+28 more)

### Community 17 - "Ctx"
Cohesion: 0.08
Nodes (23): cash(), commission_cancel_next_month(), commission_payout(), commission_payout_in_usd_pays_cents(), commission_rates(), commission_statement(), last_month_activity(), month_first() (+15 more)

### Community 18 - "ErrorBox"
Cohesion: 0.06
Nodes (137): 1. Règle d'or : palette inchangée, useAllContainers(), useCancelInventory(), useCancelQuote(), useCancelSale(), useCashSessionById(), useCatalog(), useClosePurchaseOrder() (+129 more)

### Community 19 - "unpack.rs"
Cohesion: 0.20
Nodes (27): Bal, bal(), Cover, cover_negatives(), cover_negatives_noop_when_positive(), cover_negatives_opens_one_case(), cover_negatives_partial_when_not_enough(), enough_target_no_unpack() (+19 more)

### Community 20 - "handlers/treasury.rs"
Cohesion: 0.27
Nodes (9): CreateBankAccount, ManualEntry, create_bank(), created(), list_accounts(), manual_entry(), movements(), transfer() (+1 more)

### Community 21 - "dto/quote.rs"
Cohesion: 0.13
Nodes (17): CancelQuote, ConvertQuote, CreateQuote, default_price_type(), QuoteListParams, QuoteResponse, QuoteStatusParam, Cancelled (+9 more)

### Community 22 - "expense_repo.rs"
Cohesion: 0.19
Nodes (14): CategoryTotal, ExpenseCategory, cancel(), categories(), category(), current_month(), find(), insert() (+6 more)

### Community 23 - "accounting_export_service.rs"
Cohesion: 0.12
Nodes (31): BalanceExportParams, JournalExportFormat, Csv, Xlsx, JournalExportParams, LedgerExportParams, ExportFormatParam, Pdf (+23 more)

### Community 24 - "dto/accounting.rs"
Cohesion: 0.16
Nodes (19): BalanceRow, BalanceTotals, BalanceView, CashSurplusView, ChecksParams, ChecksView, EntryView, JournalView (+11 more)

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
Cohesion: 0.10
Nodes (36): CashMovementParams, CloseSession, ManualKind, CashIn, CashOut, ManualMovement, OpenSession, SessionListParams (+28 more)

### Community 29 - "AppState"
Cohesion: 0.07
Nodes (57): JournalParams, MonthParams, AppQuery, balance(), checks(), close_period(), create_account(), delete_account() (+49 more)

### Community 30 - "import/mod.rs"
Cohesion: 0.09
Nodes (19): DataImportView, ImportKind, .ALL, Containers, Customers, Products, Stock, Suppliers (+11 more)

### Community 31 - "api.ts"
Cohesion: 0.08
Nodes (33): Erreurs fréquentes, useChangePassword(), useLogin(), useRegister(), useRequestPasswordReset(), AuthField(), AuthHeading(), AuthNotice() (+25 more)

### Community 32 - "sheet.rs"
Cohesion: 0.13
Nodes (28): RowError, blank_rows_skipped(), boolean(), booleans_and_ints(), build(), COLS, Column, csv_comma() (+20 more)

### Community 33 - "handlers/purchase_orders.rs"
Cohesion: 0.07
Nodes (38): ClosePurchaseOrder, CreatePurchaseOrder, CreatePurchaseOrderLine, OrderStatusParam, Cancelled, Closed, Open, PartiallyReceived (+30 more)

### Community 34 - "with"
Cohesion: 0.23
Nodes (13): steps, steps, steps, steps, run, uses, with, cache (+5 more)

### Community 35 - "stock_service.rs"
Cohesion: 0.10
Nodes (35): ReplenishmentParams, PackagingInfo, activity(), add_stock(), adjust(), DEFAULT_HORIZON_DAYS, Delta, ensure_active_depot() (+27 more)

### Community 36 - "accounting_close_service.rs"
Cohesion: 0.13
Nodes (25): BalanceParams, DraftLine, any_open(), balance(), check_balanced(), CLOSE_GRACE_MINUTES, close_refuses_bad_line_amounts(), close_refuses_unbalanced_draft() (+17 more)

### Community 37 - "stock_repo.rs"
Cohesion: 0.13
Nodes (29): ActivityMovement, BalanceRow, Movement, ReplenishmentRow, SoldRow, StockItemRow, add_balance(), balances_for() (+21 more)

### Community 38 - "sync_push.rs"
Cohesion: 0.25
Nodes (35): walk_in(), bottles(), cash(), dashboard_counts_to_regularize(), final_rejection_is_audited_for_managers(), offline_sale_cancel_after_entry(), offline_sale_return_after_entry(), online_sale_still_refuses_shortage() (+27 more)

### Community 39 - "container_service.rs"
Cohesion: 0.12
Nodes (27): BalancesResponse, apply_deltas(), ApplyCtx, balances(), ContainerDelta, customer_balances(), deltas_for(), depot_balances() (+19 more)

### Community 40 - "tests/containers.rs"
Cohesion: 0.47
Nodes (6): containers_composition_and_balances(), dec(), get(), op(), pk_of(), qty()

### Community 41 - "Sheet"
Cohesion: 0.09
Nodes (39): useAllDepots(), useDismissResetRequest(), useRejectRegistration(), useResetPassword(), useResetRequests(), useSaveDepot(), useSaveUser(), useUsers() (+31 more)

### Community 42 - "sale_service.rs"
Cohesion: 0.13
Nodes (23): WalkInCustomer, CANCELLERS, create(), create_inner(), credit_total(), d(), delta(), DISCOUNTERS (+15 more)

### Community 43 - "react"
Cohesion: 0.05
Nodes (71): Task 5: Frontend — types, requêtes, logique, useCashMovement(), useCashSession(), useCustomerPayment(), useExpenseCategories(), useOpenCashSession(), useSaveBankAccount(), useSaveExpenseCategory() (+63 more)

### Community 44 - "inventory_service.rs"
Cohesion: 0.13
Nodes (25): CancelInventory, CountLine, CountRequest, InventoryLineView, InventoryListParams, InventoryResponse, OpenInventory, cancel() (+17 more)

### Community 45 - "accounting_close.rs"
Cohesion: 0.19
Nodes (24): audit_codes(), close(), close_numbers_and_freezes(), close_refuses_month_before_activity(), close_rules_and_frozen_period(), customer_code_locked_once_closed(), frozen_order_matches_draft(), mapping_change_spares_closed_period() (+16 more)

### Community 46 - "account_service.rs"
Cohesion: 0.14
Nodes (21): PasswordResetRequestCreate, RegisterRequest, RegisterResponse, dismiss_reset_request(), list_reset_requests(), register(), reject_registration(), request_password_reset() (+13 more)

### Community 47 - "money.ts"
Cohesion: 0.07
Nodes (49): Montants, CreateSaleReturnInput, useCloseCashSession(), useCreateSaleReturn(), useSessionUpdated(), CashMovementType, CashSession, CashSessionRow (+41 more)

### Community 48 - "package.json"
Cohesion: 0.10
Nodes (25): devDependencies, fake-indexeddb@^6.2.9, jsdom@^31.0.1, oxlint@^1.94.0, @testing-library/jest-dom@^8.0.0, @testing-library/react@^16.3.3, @types/node@^26.6.6, @types/react@^19.3.0 (+17 more)

### Community 49 - "products.rs"
Cohesion: 0.12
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

### Community 53 - "handlers/containers.rs"
Cohesion: 0.28
Nodes (11): ContainerListParams, create(), customer_balances(), depot_balances(), get_composition(), list(), movements(), operate() (+3 more)

### Community 54 - "dateTime"
Cohesion: 0.07
Nodes (56): Task 5: Frontend — écrans, downloadCreditNote(), downloadInvoice(), QuoteFilterStatus, TransferDirection, useAuditLogs(), useCreditNotes(), useExpenseSummary() (+48 more)

### Community 55 - "Button"
Cohesion: 0.09
Nodes (47): ProductInput, useAddPackaging(), useCatalogUpdated(), useCategories(), useComposition(), useContainers(), useCreateProduct(), useMarginSettings() (+39 more)

### Community 56 - "serialize"
Cohesion: 0.13
Nodes (17): LoginResponse, MeResponse, CreatePayment, CreateSale, CreateSaleLine, default_price_type(), SaleListParams, SaleResponse (+9 more)

### Community 57 - "sale_repo.rs"
Cohesion: 0.18
Nodes (24): containers(), depot_code(), find(), insert_container(), insert_line(), insert_payment(), insert_sale(), lines() (+16 more)

### Community 58 - "treasury_service.rs"
Cohesion: 0.06
Nodes (47): AuditEntry, AuditFilter, insert(), list(), Claim, claim(), New, Replay (+39 more)

### Community 59 - "catalog_repo.rs"
Cohesion: 0.17
Nodes (22): applicable_prices(), count_products_in_category(), delete_category(), find_category_for_update(), find_packaging_for_update(), find_product(), find_product_for_update(), insert_category() (+14 more)

### Community 60 - "user_service.rs"
Cohesion: 0.05
Nodes (59): BootstrapAdmin, LoginRequest, ChangePassword, CreateUser, PasswordResetRequestView, ResetPassword, UpdateUser, UserResponse (+51 more)

### Community 61 - "purchase_repo.rs"
Cohesion: 0.18
Nodes (18): find_purchase(), find_supplier(), insert_line(), insert_purchase(), insert_supplier(), ledger(), ledger_for_purchase(), lines() (+10 more)

### Community 62 - "quote_repo.rs"
Cohesion: 0.22
Nodes (12): find(), insert(), insert_line(), lines(), list(), lock(), Locked, mark_cancelled() (+4 more)

### Community 63 - "CommissionsPage.tsx"
Cohesion: 0.18
Nodes (22): useCommissionRates(), useCommissions(), useCommissionStatement(), usePayCommission(), useSetCommissionRate(), CommissionRow, currentMonth(), EVENT_LABEL (+14 more)

### Community 64 - "import/containers.rs"
Cohesion: 0.13
Nodes (19): CODE, COLUMNS, CONTAINER, err(), EXAMPLE, Holder, HOLDER, Customer (+11 more)

### Community 65 - "extract.rs"
Cohesion: 0.18
Nodes (5): AppError, AppJson<T>, AppQuery<T>, contains_nul(), nul_rejected()

### Community 66 - "quote_service.rs"
Cohesion: 0.15
Nodes (13): cancel(), create(), get(), list(), load(), lock_for_sale(), MANAGERS, MAX_LINE_QTY (+5 more)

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

### Community 73 - "posData.ts"
Cohesion: 0.15
Nodes (25): Task 9: Caisse sur l'instantané et encaissement hors ligne, useCompositions(), useCustomers(), useStock(), CompositionItem, newSaleKey(), payload, snap (+17 more)

### Community 74 - "sale_return_repo.rs"
Cohesion: 0.10
Nodes (22): CreateSaleReturn, RefundMethod, Cash, Credit, Other, ReturnLineIn, SaleReturnResponse, create() (+14 more)

### Community 75 - "Layout.tsx"
Cohesion: 0.18
Nodes (21): Task 3: Devise côté client (store, saisie, ticket, billetage), useCurrencySync(), useMe(), BrandMark(), DepotSelect(), Group, GROUPS, initials() (+13 more)

### Community 76 - "imports_containers.rs"
Cohesion: 0.35
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_containers(), qty(), setup() (+1 more)

### Community 77 - "routes/mod.rs"
Cohesion: 0.11
Nodes (4): create(), get(), list(), static_headers()

### Community 78 - "import_repo.rs"
Cohesion: 0.20
Nodes (19): product_columns!, barcode_owner(), category_by_name(), container_by_key(), customer_container_has_movements(), customer_has_entries(), customer_id_by_code(), depot_container_has_movements() (+11 more)

### Community 79 - "device.ts"
Cohesion: 0.20
Nodes (16): Task 10: Poste de caisse, garde-fous et indicateur, Me, remove(), save(), Device, DeviceState, getDevice(), isValidCashierLabel() (+8 more)

### Community 80 - "sync_pull_repo.rs"
Cohesion: 0.34
Nodes (16): BalanceRow, balances_for(), CompositionRow, compositions_for(), ContainerRow, containers_after(), CustomerRow, customers_after() (+8 more)

### Community 81 - "MovementType"
Cohesion: 0.13
Nodes (15): MovementType, Adjustment, BankIn, BankOut, CashIn, CashOut, Expense, ExpenseReversal (+7 more)

### Community 82 - "import/mod.rs"
Cohesion: 0.17
Nodes (14): ImportSummary, process(), columns(), example(), file_hash(), ImportCtx, KEY_MAX, KEY_MIN (+6 more)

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
Nodes (39): AppError, AccountPending, BadRequest, BelowThreshold, CashSessionRequired, Conflict, CreditLimitExceeded, CreditOfflineForbidden (+31 more)

### Community 87 - "customer_repo.rs"
Cohesion: 0.22
Nodes (12): CustomerFilter, find(), find_by_phone(), insert(), ledger(), list(), lock(), lock_phone() (+4 more)

### Community 88 - "DashboardPage.tsx"
Cohesion: 0.10
Nodes (32): CreateTransferInput, useCreateTransfer(), useDashboard(), useDepots(), useProducts(), useSalesReport(), Dashboard, change() (+24 more)

### Community 89 - "invoice_repo.rs"
Cohesion: 0.27
Nodes (9): InvoiceLine, find(), id_for_sale(), insert(), insert_line(), InvoiceFilter, lines(), list() (+1 more)

### Community 90 - "Caisse hors ligne — conception"
Cohesion: 0.11
Nodes (17): 1. Serveur — instantané, 3. Stock négatif (option A), 4. Prix hors ligne, 5. Ventes : traçabilité, 6. Interface web, 7. Prérequis d'exploitation, Anti-objectifs (échec même si « ça marche »), Approches considérées (+9 more)

### Community 91 - "OperationForm.tsx"
Cohesion: 0.17
Nodes (18): useContainerOperation(), useSaveContainer(), Container, ContainerForm(), containerPayload(), MOVEMENT_LABEL, OPERATION, OperationForm (+10 more)

### Community 92 - "CashMovementType"
Cohesion: 0.18
Nodes (10): CashMovementType, CashIn, CashOut, CommissionPayout, CustomerPayment, DepositRefund, OpeningFloat, Refund (+2 more)

### Community 93 - "credit_note_repo.rs"
Cohesion: 0.18
Nodes (11): CreditNote, CreditNoteLine, CreditNoteRef, CreditNoteFilter, find(), insert(), insert_line(), lines() (+3 more)

### Community 94 - "handlers/sales.rs"
Cohesion: 0.29
Nodes (5): CancelSale, cancel(), create(), get(), list()

### Community 95 - "stock_negative.rs"
Cohesion: 0.38
Nodes (17): add_bottles(), add_stock_covers_negative_balance_by_unpacking(), balance(), ctx(), entry_at_zero_with_inexact_cump_leaves_no_residue(), entry_landing_at_zero_at_other_cost(), entry_staying_negative_at_higher_cost(), info() (+9 more)

### Community 96 - "common.rs"
Cohesion: 0.08
Nodes (23): DEFAULT_LIMIT, double_option(), MAX_LIMIT, MAX_SCALE, opt(), optional_text(), Page, parse() (+15 more)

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
Cohesion: 0.25
Nodes (12): StockExportParams, ExportFormat, Pdf, Xlsx, col(), depot_label(), ExportFile, file() (+4 more)

### Community 106 - "imports_parties.rs"
Cohesion: 0.36
Nodes (11): apply_twice_rejected(), CSV, customers_file(), customers_with_opening_balance(), depot_required(), existing_customer_updated_without_balance(), find(), reserved_and_duplicate_codes() (+3 more)

### Community 107 - "invoice_service.rs"
Cohesion: 0.21
Nodes (11): doc_party(), document(), get(), list(), load(), money_row(), not_found(), party() (+3 more)

### Community 108 - "useOffline.ts"
Cohesion: 0.18
Nodes (18): Task 7: Stockage local (IndexedDB) et appareil, SyncOperation, SyncResult, ApplySummary, dismiss(), BATCH_SIZE, exclusive(), nextDelay() (+10 more)

### Community 109 - "cash_repo.rs"
Cohesion: 0.28
Nodes (12): balance(), close(), find(), insert_movement(), insert_session(), list(), lock(), lock_open_for() (+4 more)

### Community 110 - "imports_stock.rs"
Cohesion: 0.37
Nodes (9): apply(), apply_twice_rejected(), CSV, file(), Fx, opening_stock_valued(), product_with_activity_refused(), service_and_unknown_refused() (+1 more)

### Community 111 - "tests/stock.rs"
Cohesion: 0.40
Nodes (11): activity_across_depots(), adj(), assert_invariant(), b(), concurrent_removals_never_oversell(), entry_unpack_and_cump(), idempotent_replay(), insufficient_stock_rolls_back() (+3 more)

### Community 112 - "import/stock.rs"
Cohesion: 0.19
Nodes (9): COLUMNS, EXAMPLE, Line, PACKAGING, QUANTITY, read_line(), REASON, SKU (+1 more)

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
Cohesion: 0.22
Nodes (14): Currency, MarginSettings, SetCurrency, SetMarginSettings, currency(), margin(), set_currency(), set_margin() (+6 more)

### Community 117 - "tests/purchases.rs"
Cohesion: 0.20
Nodes (13): balance(), credit_sale(), credit_sale_payment_and_cancel(), customer_crud_and_rights(), sell(), setup(), v_id(), dec() (+5 more)

### Community 118 - "static_files.rs"
Cohesion: 0.05
Nodes (35): Config, ConfigError, Invalid, Missing, MIN_JWT_SECRET_LEN, parse_or(), Claims, JwtKeys (+27 more)

### Community 119 - "handlers/sync.rs"
Cohesion: 0.33
Nodes (6): SyncPullParams, SyncPush, SyncPushResponse, pull(), push(), snapshot()

### Community 120 - "container_flows.rs"
Cohesion: 0.25
Nodes (14): anonymous_deposit_refund(), empties(), get(), purchase_receives_and_returns_containers(), qty(), sale(), sales_charge_deposit_or_customer_balance(), World (+6 more)

### Community 121 - "dto/transfer.rs"
Cohesion: 0.26
Nodes (7): CreateTransfer, CreateTransferLine, TransferDirection, Incoming, Outgoing, TransferListParams, TransferResponse

### Community 122 - "Comptabilité — conception"
Cohesion: 0.15
Nodes (12): Anti-objectifs, Approches, Choix faits sans l'utilisateur (à vérifier), Comptabilité — conception, Consultation et exports (Admin), Contraintes, Hors périmètre (v1), Intention (+4 more)

### Community 123 - "treasury_repo.rs"
Cohesion: 0.27
Nodes (11): find(), has_movements(), insert_bank(), insert_movement(), insert_safe(), list_accounts(), lock(), movements() (+3 more)

### Community 124 - "Notifications.tsx"
Cohesion: 0.10
Nodes (32): useMarkAllNotificationsRead(), useMarkNotificationRead(), useNotifications(), useStockActivity(), ActivityMovement, AppNotification, StockMovement, StockMovementType (+24 more)

### Community 126 - "Review Focus"
Cohesion: 0.13
Nodes (14): Caisse hors ligne — plan de réalisation, Global Constraints, Review Focus, Task 11: Écrans du gérant, Task 12: Application installable, documentation, vérification de bout en bout, Task 1: Migration hors ligne, Task 2: Stock négatif dans le moteur de stock, Task 3: Endpoint `sync/push` (ventes hors ligne) (+6 more)

### Community 127 - "dependencies"
Cohesion: 0.12
Nodes (17): dependencies, clsx@^2.1.1, @fontsource-variable/manrope@^5.3.2, idb@^8.0.4, lucide-react@^1.88.0, radix-ui@^1.8.3, react@^19.3.1, react-router@^8.5.3 (+9 more)

### Community 128 - "models/accounting.rs"
Cohesion: 0.35
Nodes (13): ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PartyKind, Customer, Supplier (+5 more)

### Community 129 - "run"
Cohesion: 0.18
Nodes (11): defaults, name, runs-on, defaults, run, defaults, name, runs-on (+3 more)

### Community 130 - "File Structure"
Cohesion: 0.15
Nodes (12): File Structure, Global Constraints, Reprise des données (import Excel/CSV et soldes d'ouverture) Implementation Plan, Review Focus, Task 10: Documentation et vérification finale, Task 1: Migration et types `opening`, Task 2: Lecture des fichiers, Task 3: Socle d'import, route, modèles et type `products` (+4 more)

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
Cohesion: 0.19
Nodes (20): openOfflineDb(), applyResults(), clearUserData(), countPending(), countPendingElsewhere(), countPendingForUser(), dismissRejected(), enqueueSale() (+12 more)

### Community 135 - "transfer_service.rs"
Cohesion: 0.20
Nodes (9): create(), get(), list(), load(), MAX_LINE_QTY, MAX_LINES, not_found(), overflow() (+1 more)

### Community 136 - "tests/sync_pull.rs"
Cohesion: 0.31
Nodes (8): changed_product_is_returned_after_cursor(), composition_change_returns_packaging(), deactivated_product_comes_back_as_tombstone(), late_commit_reaches_next_pull(), pages_cover_rows_sharing_one_timestamp(), product(), rejects_bad_limit_and_cursor(), route_checks_depot_access_and_paginates()

### Community 137 - "Review Focus"
Cohesion: 0.20
Nodes (9): Commissions vendeurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, fuseau métier, taux, Task 2: Calcul et relevés, Task 4: Frontend — logique, types, requêtes, Task 5: Frontend — écrans, Task 6: Documentation (+1 more)

### Community 138 - "MovementType"
Cohesion: 0.17
Nodes (11): MovementType, Adjustment, Inventory, Opening, Receipt, Sale, SaleCancel, SaleReturn (+3 more)

### Community 139 - "depot_repo.rs"
Cohesion: 0.36
Nodes (6): find(), find_for_update(), insert(), list(), NewDepot, update()

### Community 140 - "models/purchase.rs"
Cohesion: 0.53
Nodes (5): Purchase, PurchaseLine, PurchaseSummary, Supplier, SupplierLedgerEntry

### Community 141 - "id_of"
Cohesion: 0.10
Nodes (32): sell(), cancel_refunds_from_canceller_session(), cash(), sell(), session_lifecycle(), session_visibility(), setup(), biere() (+24 more)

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
Cohesion: 0.12
Nodes (20): OverdueParams, PaymentTermRequest, PaymentTermView, get_payment_term(), overdue(), put_payment_term(), credit_without_debt_is_dropped(), d() (+12 more)

### Community 146 - "main.tsx"
Cohesion: 0.22
Nodes (6): react-dom@^19.3.1, App(), AppUpdate(), queryClient, root, react-dom

### Community 147 - "deserialize"
Cohesion: 0.47
Nodes (3): CashMovement, CashSession, CashTotal

### Community 148 - "expense_service.rs"
Cohesion: 0.10
Nodes (32): CancelExpense, CreateExpense, ExpenseListParams, ExpenseStatus, Active, Cancelled, ExpenseSummary, SaveCategory (+24 more)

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

### Community 155 - "Cell"
Cohesion: 0.25
Nodes (8): Cell, Empty, Int, Money, Text, cell_text(), format_money(), money_is_grouped_and_exact()

### Community 156 - "ci.yml"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 157 - "Routage économe en tokens"
Cohesion: 0.25
Nodes (7): Directives d'exécution, Exemple de frontmatter, Matrice d'attribution, Objectif, Quand s'applique cette règle, Routage économe en tokens, Règles d'escalade et de garde-fous

### Community 158 - "credit_note_service.rs"
Cohesion: 0.12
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

### Community 162 - "stock_totals.rs"
Cohesion: 0.51
Nodes (7): admin_sees_sum_of_all_active_depots(), inactive_depot_is_excluded(), line(), search_filters_by_name_or_sku(), setup(), superuser_sees_only_assigned_depots(), totals()

### Community 163 - "backup.sh"
Cohesion: 1.00
Nodes (3): fail(), log(), backup.sh script

### Community 165 - "Review Focus"
Cohesion: 0.33
Nodes (5): Devise de l'installation — plan d'implémentation, Global Constraints, Review Focus, Task 1: Paramètre de devise (base, API, instantané), Task 2: Devise figée sur factures/avoirs, commissions à la décimale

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
Cohesion: 0.38
Nodes (6): has_key(), shop(), snapshot_304_when_unchanged(), snapshot_includes_currency(), snapshot_lists_catalog_stock_customers(), snapshot_requires_depot_access()

### Community 186 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 187 - "R"
Cohesion: 0.10
Nodes (44): account_changes_wait_for_close_lock(), account_number_validation(), chart_is_seeded_and_admin_only(), default_target_accounts_are_protected(), depot(), find(), frozen_lines_are_immutable_and_pin_their_account(), mapping_override_and_reset() (+36 more)

### Community 188 - "receivable_repo.rs"
Cohesion: 0.27
Nodes (6): LedgerDayRow, OverdueCustomer, current_term(), ledger_rows(), set_term(), today()

### Community 189 - "vite.config.ts"
Cohesion: 0.29
Nodes (6): @tailwindcss/vite@^4.3.5, vite-plugin-pwa@^2.0.0, @vitejs/plugin-react@^6.3.0, @tailwindcss/vite, vite-plugin-pwa, @vitejs/plugin-react

### Community 190 - "Fichiers"
Cohesion: 0.17
Nodes (11): Comptabilité SYSCOHADA — plan d'implémentation, Fichiers, Global Constraints, Review Focus, Task 2 : Brouillard — ventes, paiements, annulations, retours, Task 3 : Brouillard — achats, règlements, consignes, commissions, Task 4 : Brouillard — caisse, coffre, banque, dépenses, variation de stock, Task 5 : Périodes et clôture (+3 more)

### Community 191 - "availability.ts"
Cohesion: 0.48
Nodes (4): AvailabilityLine, engagedUnits(), packagingCap(), cap()

### Community 192 - "dto/sync_pull.rs"
Cohesion: 0.53
Nodes (8): ContainerChange, CustomerChange, HoldingChange, PackagingChange, ProductChange, StockChange, SyncChanges, SyncPullPage

### Community 193 - "Review Focus"
Cohesion: 0.25
Nodes (7): Commandes fournisseurs — plan d'implémentation, Global Constraints, Review Focus, Task 1: Schéma, création, liste, détail, Task 2: Réception partielle, Task 3: Solder / annuler, Task 6: Documentation

### Community 194 - "walkIn.ts"
Cohesion: 0.67
Nodes (4): WalkIn, walkInDigits(), walkInError(), walkInPayload()

### Community 195 - "CLAUDE.md"
Cohesion: 0.29
Nodes (5): 1. Contexte & Architecture, 2. Règles Métier Critiques, 3. Périmètre Fonctionnel, 4. Conventions Code & Économie de Tokens, graphify

### Community 196 - "PriceType"
Cohesion: 0.33
Nodes (4): PriceType, Mixed, Retail, Wholesale

### Community 197 - "handlers/invoices.rs"
Cohesion: 0.24
Nodes (7): InvoiceListParams, InvoiceResponse, IssueInvoice, get(), issue(), list(), pdf()

### Community 198 - "accounting_chart.rs"
Cohesion: 0.16
Nodes (17): AccountView, CreateAccount, MappingView, audit(), category_default(), Chart, create_account(), delete_account() (+9 more)

### Community 199 - "Disposition UI/UX — GStock27"
Cohesion: 0.25
Nodes (7): 2. Structure globale & navigation (`components/Layout.tsx`), 3. Cartes & conteneurs, 4. Grilles & rythme (tableau de bord, synthèses), 5. Tableaux & listes, 6. Formulaires, onglets & modales, 7. Vérification avant livraison d'un écran, Disposition UI/UX — GStock27

### Community 202 - "db.ts"
Cohesion: 0.26
Nodes (11): OfflineSale, SyncError, SyncSnapshot, OfflineSchema, resetOfflineDb(), applyAll(), json(), OutboxItem (+3 more)

### Community 204 - "tests/transfers.rs"
Cohesion: 0.42
Nodes (7): dec(), Setup, setup(), stock(), transfer(), transfer_rights_and_visibility(), transfer_unpacks_and_keeps_value()

### Community 205 - "dto/container.rs"
Cohesion: 0.33
Nodes (8): CompositionIn, ContainerMovementParams, ContainerOperation, ContainerOpLine, CreateContainer, OperationResponse, SetComposition, UpdateContainer

### Community 207 - "ContainerMovement"
Cohesion: 0.44
Nodes (5): CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementView

### Community 211 - "Role"
Cohesion: 0.29
Nodes (4): Role, Admin, Staff, Superuser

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
- **180 isolated node(s):** `CashIn`, `CashOut`, `OpeningFloat`, `Sale`, `Refund` (+175 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1036 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `create()` connect `expense_service.rs` to `queries.ts`, `AppJson`, `AppResult`, `sale_repo.rs`, `treasury_service.rs`, `treasury_repo.rs`, `AppState`?**
  _High betweenness centrality (0.384) - this node is a cross-community bridge._
- **What connects `CashIn`, `CashOut`, `OpeningFloat` to the rest of the system?**
  _180 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `money.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.054993678887484194 - nodes in this community are weakly interconnected._
- **Why does `Fichiers modèles` connect `queries.ts` to `react`, `ErrorBox`, `expense_service.rs`, `API Rust (axum 0.8 · sqlx 0.9 · PostgreSQL · utoipa · rust_decimal)`, `dateTime`?**
  _High betweenness centrality (0.384) - this node is a cross-community bridge._
- **Should `LedgerTab.tsx` be split into smaller, more focused modules?**
  _Cohesion score 0.0699942627653471 - nodes in this community are weakly interconnected._
- **Why does `AppResult` connect `AppResult` to `handlers/stock.rs`, `purchase_service.rs`, `accounting_service.rs`, `sync_service.rs`, `transfer_service.rs`, `notification_service.rs`, `AppJson`, `export_service.rs`, `receivable_service.rs`, `expense_service.rs`, `dto/quote.rs`, `handlers/treasury.rs`, `accounting_export_service.rs`, `report_service.rs`, `sync_pull_service.rs`, `cash_service.rs`, `AppState`, `import/mod.rs`, `credit_note_service.rs`, `handlers/purchase_orders.rs`, `stock_service.rs`, `accounting_close_service.rs`, `container_service.rs`, `sale_service.rs`, `inventory_service.rs`, `account_service.rs`, `products.rs`, `parties.rs`, `common.rs`, `handlers/containers.rs`, `sale_repo.rs`, `treasury_service.rs`, `user_service.rs`, `import/containers.rs`, `quote_service.rs`, `handlers/customers.rs`, `handlers/invoices.rs`, `accounting_chart.rs`, `template.rs`, `sale_return_repo.rs`, `routes/mod.rs`, `import_repo.rs`, `import/mod.rs`, `commission_service.rs`, `AppError`, `handlers/sales.rs`, `common.rs`, `report_export_service.rs`, `invoice_service.rs`, `import/stock.rs`, `settings_service.rs`, `static_files.rs`, `handlers/sync.rs`?**
  _High betweenness centrality (0.246) - this node is a cross-community bridge._
- **Should `queries.ts` be split into smaller, more focused modules?**
  _Cohesion score 0.02445302445302445 - nodes in this community are weakly interconnected._