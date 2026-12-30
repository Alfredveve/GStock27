export type Role = 'admin' | 'superuser' | 'staff'

export interface Me {
  id: string
  username: string
  full_name: string
  role: Role
  /** Vide pour un Admin (accès à tous les dépôts). */
  depot_ids: string[]
  /** Mot de passe temporaire (réinitialisé par un Admin) : à changer avant tout. */
  must_change_password: boolean
}

export interface LoginResponse {
  access_token: string
  token_type: string
  expires_in: number
  user: Me
}

export interface Page<T> {
  items: T[]
  limit: number
  offset: number
}

export interface Depot {
  id: string
  code: string
  name: string
  kind: string
  is_active: boolean
}

export interface CountValue {
  count: number
  value: string
}

export interface Dashboard {
  period: { from: string; to: string; tz: string }
  sales: {
    sales_count: number
    cancelled_count: number
    /** CA des ventes de la période, avant retours. */
    gross_revenue: string
    /** CA net des remboursements de la période. */
    revenue: string
    /** Coût net des articles retournés remis en stock. */
    cost: string
    margin: string
    returns_count: number
    returns_total: string
    /** Remboursements par mode (`cash`, `credit`, `other`). */
    refunds: Record<string, string>
    discount_total: string
    deposit_total: string
    payments: Record<string, string>
  }
  purchases: CountValue
  stock: {
    stock_value: string
    products_in_stock: number
    low_stock_count: number
    /** Produits en stock négatif (vendus hors ligne sans stock). */
    to_regularize: number
  }
  open_cash: CountValue
  receivables: CountValue
  payables: CountValue
  containers: { empties: CountValue; held_by_customers: CountValue }
  top_products: {
    product_id: string
    sku: string
    name: string
    quantity_base: number
    revenue: string
    cost: string
    returns: string
  }[]
  /** Actions en attente (« À traiter »), instantané hors période. */
  todo: TodoCounts
}

/** Compteurs d'actions en attente ; comptes et demandes à 0 hors Admin. */
export interface TodoCounts {
  quotes_expiring: number
  purchase_orders_open: number
  inventories_open: number
  password_requests: number
  pending_accounts: number
}

export interface SalesReport {
  period: { from: string; to: string; tz: string }
  rows: {
    key: string
    label: string
    sales_count: number
    quantity_base?: number
    /** Net des remboursements (`returns`). */
    revenue: string
    cost: string
    margin: string
    returns: string
  }[]
  totals: { revenue: string; cost: string; margin: string; returns: string }
}

export type PaymentMethod = 'cash' | 'mobile_money' | 'card' | 'bank_transfer' | 'credit'
/** Type de prix d'une vente ou d'un devis ; `mixed` = chaque ligne à son prix (détail unité, gros sinon). */
export type PriceType = 'retail' | 'wholesale' | 'mixed'

/** Prix stockés par conditionnement (le mode mixte n'a pas de prix propre). */
export type UnitPriceType = 'retail' | 'wholesale'

export interface Packaging {
  id: string
  product_id: string
  name: string
  units_per_package: number
  is_base: boolean
  barcode: string | null
  price_retail: string | null
  price_wholesale: string | null
  is_sellable: boolean
  is_purchasable: boolean
  is_active: boolean
}

export interface Category {
  id: string
  name: string
  is_active: boolean
}

export interface Product {
  id: string
  sku: string
  name: string
  category_id: string | null
  kind: 'product' | 'service'
  is_alcoholic: boolean
  track_stock: boolean
  is_active: boolean
  /** Seuil de marge propre au produit (%) ; `null` = seuil global. */
  margin_threshold: string | null
  /** Triés par facteur croissant (unité de base en premier). */
  packagings: Packaging[]
}

export interface StockBalance {
  packaging_id: string
  name: string
  units_per_package: number
  quantity: number
}

/** Quantité vendue nette des retours sur la période, en conditionnements. */
export interface SoldBalance {
  packaging_id: string
  name: string
  units_per_package: number
  quantity: number
}

export interface StockView {
  depot_id: string
  product_id: string
  sku: string
  name: string
  /** Total consolidé en unité de base. */
  quantity_base: number
  /** Stock physique par conditionnement (non nuls, du plus grand au plus petit). */
  balances: StockBalance[]
  /** Ventes nettes des retours sur la période demandée (liste seulement). */
  sold: SoldBalance[]
  stock_value: string
  /** CUMP par unité de base (null si stock nul). */
  avg_cost: string | null
  /** Seuil d'alerte en unité de base. */
  min_quantity_base: number | null
  is_low: boolean
  /** Stock négatif : à régulariser. */
  to_regularize: boolean
  updated_at: string
}

/** Part d'un produit dans un dépôt (GET /stock/totals). */
export interface DepotTotal {
  depot_id: string
  depot_code: string
  depot_name: string
  quantity_base: number
  stock_value: string
}

/** Total d'un produit sur les dépôts accessibles (GET /stock/totals). */
export interface ProductTotal {
  product_id: string
  sku: string
  name: string
  /** Somme des dépôts listés, en unité de base. */
  quantity_base: number
  stock_value: string
  depots: DepotTotal[]
}

/** Valeur totale de tous les produits d'un dépôt, avec alertes (GET /stock/depots). */
export interface DepotStockTotal {
  depot_id: string
  depot_code: string
  depot_name: string
  stock_value: string
  products_in_stock: number
  low_stock_count: number
  to_regularize: number
}

export type StockMovementType =
  | 'adjustment'
  | 'unpack'
  | 'receipt'
  | 'sale'
  | 'sale_cancel'
  | 'sale_return'
  | 'transfer_out'
  | 'transfer_in'
  | 'inventory'

export interface StockMovement {
  id: number
  operation_id: string
  product_id: string
  packaging_id: string
  movement_type: StockMovementType
  /** En conditionnements, signé. */
  quantity: number
  quantity_base: number
  value_delta: string
  reference_type: string | null
  reference_id: string | null
  reason: string | null
  created_at: string
  product_name: string
  packaging_name: string
  user_name: string | null
}

/** Mouvement de l'activité multi-dépôts (`GET /stock/activity`). */
export interface ActivityMovement extends StockMovement {
  depot_id: string
  depot_code: string
  depot_name: string
}

export interface Customer {
  id: string
  code: string
  name: string
  phone: string | null
  address: string | null
  credit_limit: string
  balance: string
  is_active: boolean
}

export type CashMovementType =
  | 'opening_float'
  | 'sale'
  | 'refund'
  | 'cash_in'
  | 'cash_out'
  | 'customer_payment'
  | 'supplier_payment'
  | 'deposit_refund'
  | 'commission_payout'

export interface CashMovement {
  id: number
  movement_type: CashMovementType
  /** Signé : + entrée, − sortie. */
  amount: string
  reference_type: string | null
  reference_id: string | null
  user_id: string
  reason: string | null
  created_at: string
}

/** Ligne de `cash_sessions` (listes). */
export interface CashSessionRow {
  id: string
  depot_id: string
  user_id: string
  status: 'open' | 'closed'
  opening_float: string
  opened_at: string
  closed_at: string | null
  closed_by: string | null
  expected_cash: string | null
  counted_cash: string | null
  difference: string | null
  closing_note: string | null
}

/** Total d'un type de mouvement sur la session (calculé par le serveur sur toute la session). */
export interface CashTotal {
  movement_type: CashMovementType
  count: number
  total: string
}

/** Session détaillée : espèces attendues en temps réel et totaux (le journal est paginé). */
export interface CashSession extends CashSessionRow {
  current_cash: string
  totals: CashTotal[]
}

export interface UserSummary {
  id: string
  username: string
  full_name: string
}

export interface Container {
  id: string
  code: string
  name: string
  deposit_price: string
  is_active: boolean
}

export interface CompositionItem {
  packaging_id: string
  container_id: string
  code: string
  name: string
  quantity: number
}

export type SaleStatus = 'completed' | 'cancelled'

/** Ligne de l'historique (`GET /depots/{id}/sales`), sans coût ni marge. */
export interface SaleSummary {
  id: string
  number: string
  status: SaleStatus
  created_at: string
  seller_id: string
  seller_name: string
  customer_id: string | null
  customer_name: string | null
  /** Client de passage (fiche par téléphone). */
  walk_in: boolean
  subtotal: string
  discount_total: string
  total: string
  deposit_total: string
  paid_total: string
  change_due: string
  cancelled_at: string | null
  /** Ticket provisoire d'une vente hors ligne. */
  offline_ref: string | null
}

export interface SaleResponse {
  id: string
  number: string
  status: SaleStatus
  seller_name: string
  customer_id: string | null
  customer_name: string | null
  cancelled_at: string | null
  cancelled_by_name: string | null
  cancel_reason: string | null
  /** Facture émise (une par vente). */
  invoice_id: string | null
  invoice_number: string | null
  subtotal: string
  discount_total: string
  total: string
  deposit_total: string
  paid_total: string
  change_due: string
  created_at: string
  /** Avertissements de marge (prix catalogue sous le seuil), sans blocage. */
  margin_warnings?: MarginWarning[]
  /** Ventes à perte dérogées par un Admin (ligne, coût et prix). */
  loss_overrides?: MarginWarning[]
  /** Vente encaissée hors ligne puis synchronisée. */
  is_offline?: boolean
  offline_ref?: string | null
  /** Heure de la vente sur l'appareil. */
  client_created_at?: string | null
  lines: {
    id: string
    packaging_id: string
    product_name: string
    packaging_name: string
    quantity: number
    unit_price: string
    discount: string
    line_total: string
    /** Déjà retournée (retours partiels). */
    returned_quantity: number
    /** Unités de base vendues sans stock (hors ligne). */
    shortage_base?: number
    /** Prix hors ligne différent du catalogue à la synchronisation. */
    price_mismatch?: boolean
  }[]
  payments: { method: PaymentMethod; amount: string; reference: string | null }[]
  containers: {
    container_id: string
    quantity_out: number
    quantity_returned: number
    deposit_amount: string
  }[]
}

export type QuoteStatus = 'open' | 'converted' | 'cancelled'

export interface Quote {
  id: string
  depot_id: string
  number: string
  user_id: string
  customer_id: string | null
  price_type: PriceType
  status: QuoteStatus
  /** Dernier jour de validité (AAAA-MM-JJ, inclus). */
  valid_until: string
  subtotal: string
  discount_total: string
  total: string
  notes: string | null
  sale_id: string | null
  closed_at: string | null
  cancel_reason: string | null
  created_at: string
  /** Ouvert et validité dépassée. */
  expired: boolean
  user_name: string
  customer_name: string | null
  closed_by_name: string | null
  sale_number: string | null
}

export interface QuoteLine {
  id: string
  line_no: number
  product_id: string
  packaging_id: string
  quantity: number
  unit_price: string
  discount: string
  line_total: string
  product_name: string
  packaging_name: string
  units_per_package: number
}

export interface QuoteResponse extends Quote {
  lines: QuoteLine[]
}

export interface InvoiceParty {
  code: string
  name: string
  address: string | null
  phone: string | null
}

/** Facture figée à l'émission (instantanés émetteur / client, montants, paiements). */
export interface Invoice {
  id: string
  depot_id: string
  number: string
  sale_id: string
  customer_id: string
  issued_at: string
  issued_by_name: string
  seller: InvoiceParty
  buyer: InvoiceParty
  sale_number: string
  sale_date: string
  subtotal: string
  discount_total: string
  total: string
  deposit_total: string
  paid_total: string
  change_due: string
  /** Part portée au compte client (reste dû à l'émission). */
  credit_total: string
  payments: { method: PaymentMethod; amount: string; reference: string | null }[]
}

/** Avoir figé émis par un retour sur vente facturée. */
export interface CreditNote {
  id: string
  depot_id: string
  number: string
  invoice_id: string
  sale_return_id: string
  customer_id: string
  issued_at: string
  issued_by_name: string
  seller: InvoiceParty
  buyer: InvoiceParty
  invoice_number: string
  return_number: string
  sale_number: string
  reason: string
  refund_method: 'cash' | 'credit' | 'other'
  total: string
  sale_id: string
}

export interface CreateSale {
  idempotency_key: string
  price_type: PriceType
  customer_id?: string
  /** Client de passage (sans compte) : téléphone obligatoire. Exclusif de `customer_id`. */
  walk_in?: WalkIn
  lines: { packaging_id: string; quantity: number; discount?: string }[]
  payments: { method: PaymentMethod; amount: string }[]
  containers_returned: { container_id: string; quantity: number }[]
  /** Motif de dérogation à la vente à perte (Admin). */
  loss_override_reason?: string
}

export interface WalkIn {
  /** Chiffres seuls (6 à 15). */
  phone: string
  name?: string
}

/** Avertissement de marge renvoyé par le serveur (sans blocage). */
export interface MarginWarning {
  name: string
  product_id?: string
  packaging_id?: string
  unit_price?: string
  line_cost?: string
  threshold_percent?: string
}

export interface MarginSettings {
  min_margin_percent: string
}

export type LedgerEntryType = 'sale_credit' | 'payment' | 'sale_cancel' | 'sale_return'

/** Grand livre client : + dette, − règlement ou annulation. */
export interface LedgerEntry {
  id: number
  depot_id: string
  entry_type: LedgerEntryType
  amount: string
  payment_method: PaymentMethod | null
  reference_type: string | null
  reference_id: string | null
  user_name: string
  sale_number: string | null
  created_at: string
}

export interface ContainerBalances {
  items: { container_id: string; code: string; name: string; quantity: number; deposit_price: string; deposit_value: string }[]
  total_deposit_value: string
}

// ------------------------------------ Fournisseurs / achats ------------------------------------

export interface Supplier {
  id: string
  code: string
  name: string
  phone: string | null
  address: string | null
  /** Montant dû au fournisseur ; négatif = avance. */
  balance: string
  is_active: boolean
}

export type SupplierEntryType = 'purchase' | 'payment'

export interface SupplierLedgerEntry {
  id: number
  depot_id: string
  entry_type: SupplierEntryType
  amount: string
  payment_method: PaymentMethod | null
  reference_type: string | null
  reference_id: string | null
  /** Référence d'un paiement saisi à l'achat. */
  note: string | null
  user_name: string
  purchase_number: string | null
  created_at: string
}

export interface PurchaseSummary {
  id: string
  depot_id: string
  number: string
  supplier_id: string
  supplier_reference: string | null
  total: string
  paid_total: string
  notes: string | null
  created_at: string
  supplier_name: string
  user_name: string
  purchase_order_id: string | null
  purchase_order_number: string | null
}

export interface PurchaseLine {
  id: string
  line_no: number
  product_id: string
  packaging_id: string
  quantity: number
  quantity_base: number
  unit_cost: string
  line_total: string
  product_name: string
  packaging_name: string
}

export interface PurchaseDetail extends PurchaseSummary {
  /** Renvoyés à la création seulement : CUMP sous le seuil de marge après achat. */
  margin_warnings?: MarginWarning[]
  lines: PurchaseLine[]
  ledger: SupplierLedgerEntry[]
  containers: { id: number; container_id: string; movement_type: string; empty_delta: number; party_delta: number }[]
}

// ------------------------------------ Commandes fournisseurs ------------------------------------

export type PurchaseOrderStatus = 'open' | 'partially_received' | 'received' | 'closed' | 'cancelled'

export interface PurchaseOrderSummary {
  id: string
  depot_id: string
  number: string
  supplier_id: string
  status: PurchaseOrderStatus
  expected_date: string | null
  /** Total estimatif (coûts prévus). */
  total: string
  notes: string | null
  user_id: string
  closed_at: string | null
  close_reason: string | null
  created_at: string
  updated_at: string
  supplier_name: string
  user_name: string
  closed_by_name: string | null
  /** Lignes avec un reste à livrer. */
  remaining_lines: number
}

export interface PurchaseOrderLine {
  id: string
  line_no: number
  product_id: string
  packaging_id: string
  quantity: number
  received_quantity: number
  remaining_quantity: number
  unit_cost: string
  line_total: string
  product_name: string
  packaging_name: string
  units_per_package: number
}

export interface PurchaseOrderDetail extends PurchaseOrderSummary {
  lines: PurchaseOrderLine[]
  receipts: { id: string; number: string; supplier_reference: string | null; total: string; user_name: string; created_at: string }[]
}

// ------------------------------------ Transferts / inventaires ------------------------------------

export interface Transfer {
  id: string
  number: string
  source_depot_id: string
  dest_depot_id: string
  /** Valeur exacte transférée (au CUMP du dépôt source). */
  total_value: string
  notes: string | null
  user_name: string
  created_at: string
}

export interface TransferLine {
  id: string
  line_no: number
  product_id: string
  packaging_id: string
  quantity: number
  quantity_base: number
  value: string
  product_name: string
  packaging_name: string
}

export interface TransferDetail extends Transfer {
  lines: TransferLine[]
}

export type InventoryStatus = 'open' | 'validated' | 'cancelled'

export interface Inventory {
  id: string
  depot_id: string
  number: string
  status: InventoryStatus
  notes: string | null
  opened_by_name: string
  opened_at: string
  closed_by_name: string | null
  closed_at: string | null
  close_reason: string | null
  /** Écart de valeur total, fixé à la validation. */
  value_delta: string | null
}

export interface InventoryLine {
  id: string
  product_id: string
  packaging_id: string
  /** Stock du conditionnement figé à la saisie. */
  expected_quantity: number
  counted_quantity: number
  unit_cost: string | null
  value_delta: string | null
  difference: number
  product_name: string
  packaging_name: string
  units_per_package: number
  counted_by_name: string
  updated_at: string
}

export interface InventoryDetail extends Inventory {
  lines: InventoryLine[]
}

// ------------------------------------ Emballages / consignes ------------------------------------

export type ContainerMovementType =
  | 'customer_out'
  | 'customer_return'
  | 'supplier_in'
  | 'supplier_return'
  | 'adjustment'
  | 'exchange'
  | 'sale_cancel'
  | 'deposit_refund'

export interface ContainerMovementView {
  id: number
  container_id: string
  movement_type: ContainerMovementType
  /** Variation des vides du dépôt. */
  empty_delta: number
  /** Variation du solde du tiers (client : détenus ; fournisseur : dus). */
  party_delta: number
  customer_id: string | null
  supplier_id: string | null
  reference_type: string | null
  reference_id: string | null
  reason: string | null
  created_at: string
  container_name: string
  customer_name: string | null
  supplier_name: string | null
  user_name: string
  document_number: string | null
}

// ------------------------------------ Administration ------------------------------------

export interface AdminUser {
  id: string
  username: string
  full_name: string
  role: Role
  is_active: boolean
  /** Inscription en libre-service non encore activée. */
  pending_approval: boolean
  must_change_password: boolean
  /** Vide pour un Admin (tous les dépôts). */
  depot_ids: string[]
  last_login_at: string | null
  created_at: string
  updated_at: string
}

export interface DepotDetail extends Depot {
  address: string | null
  phone: string | null
  created_at: string
  updated_at: string
}

export interface AuditLog {
  id: number
  user_id: string | null
  user_name: string | null
  depot_id: string | null
  depot_code: string | null
  action: string
  entity_type: string
  entity_id: string | null
  old_values: unknown
  new_values: unknown
  reason: string | null
  ip_address: string | null
  created_at: string
}

/** Demande de réinitialisation de mot de passe ouverte (vue Admin). */
export interface PasswordResetRequest {
  id: string
  user_id: string
  username: string
  full_name: string
  message: string | null
  created_at: string
}

// ------------------------------------ Commissions ------------------------------------

export interface CommissionRate {
  id: string
  user_id: string
  rate: string
  effective_from: string
  set_by: string
  set_by_name: string
  created_at: string
}

export interface CommissionPayout {
  id: string
  depot_id: string
  seller_id: string
  period: string
  amount: string
  due_before: string
  user_id: string
  user_name: string
  notes: string | null
  created_at: string
}

export interface CommissionRow {
  seller_id: string
  seller_name: string
  current_rate: string
  margin: string
  commission: string
  due: string
  amount_payable: string
  payable: boolean
  superseded: boolean
  payout: CommissionPayout | null
}

export interface CommissionEvent {
  kind: 'sale' | 'cancel' | 'return'
  at: string
  sale_id: string
  sale_number: string
  document_number: string
  margin: string
  rate: string
  commission: string
}

interface CommissionPeriod {
  depot_id: string
  month: string
  period_start: string
  period_end: string
}

export interface CommissionList extends CommissionPeriod {
  items: CommissionRow[]
}

export type CommissionStatement = CommissionPeriod & CommissionRow & { events: CommissionEvent[] }

// ------------------------------------ Trésorerie ------------------------------------

export interface TreasuryAccount {
  id: string
  kind: 'safe' | 'bank'
  depot_id: string | null
  depot_code: string | null
  name: string
  bank_name: string | null
  account_number: string | null
  balance: string
  is_active: boolean
  created_at: string
  updated_at: string
}

export interface TreasuryMovement {
  id: number
  account_id: string
  movement_type: string
  amount: string
  balance_after: string
  reference_type: string | null
  reference_id: string | null
  transfer_id: string | null
  user_id: string
  user_name: string
  reason: string | null
  created_at: string
}

export interface ExpenseCategory {
  id: string
  name: string
  is_active: boolean
}

export interface Expense {
  id: string
  number: string
  depot_id: string
  account_id: string
  account_name: string
  category_id: string
  category_name: string
  amount: string
  payee: string
  reason: string
  receipt_ref: string | null
  user_id: string
  user_name: string
  status: 'active' | 'cancelled'
  cancelled_at: string | null
  cancelled_by: string | null
  cancelled_by_name: string | null
  cancel_reason: string | null
  created_at: string
}

export interface ExpenseSummary {
  from: string
  to: string
  total: string
  categories: { category_id: string; category_name: string; count: number; total: string }[]
}

// ----------------------------- Caisse hors ligne -----------------------------

/** Vente hors ligne : champs de `CreateSale` sans clé, avec le prix affiché par ligne. */
export interface OfflineSale {
  price_type: PriceType
  customer_id?: string
  walk_in?: WalkIn
  lines: { packaging_id: string; quantity: number; discount?: string; unit_price: string }[]
  payments: { method: PaymentMethod; amount: string }[]
  containers_returned: { container_id: string; quantity: number }[]
}

export interface SyncOperation {
  operation_id: string
  kind: 'sale'
  client_created_at: string
  offline_ref: string
  sale: OfflineSale
}

export interface SyncError {
  code: string
  message: string
  retryable: boolean
}

export interface SyncResult {
  operation_id: string
  status: 'applied' | 'applied_with_shortage' | 'rejected'
  sale_id: string | null
  number: string | null
  shortages: { product_id: string; packaging_id: string; missing_base: number }[]
  price_mismatches: string[]
  error: SyncError | null
}

export interface SyncQty {
  container_id: string
  quantity: number
}

/** Instantané du dépôt (catalogue, prix, emballages, stock connu, clients), sans coûts. */
/** Devise unique de l'installation (`GET /settings/currency`). */
export interface Currency {
  code: string
  label: string
  decimals: number
  /** Coupures du billetage, décroissantes. */
  denominations: string[]
}

export interface SyncSnapshot {
  generated_at: string
  currency: Currency
  depot: { id: string; code: string; name: string }
  user: { id: string; role: string }
  cash_session_id: string | null
  products: {
    id: string
    sku: string
    name: string
    track_stock: boolean
    packagings: {
      id: string
      name: string
      units_per_package: number
      is_base: boolean
      is_sellable: boolean
      price_retail: string | null
      price_wholesale: string | null
      containers: SyncQty[]
    }[]
  }[]
  containers: { id: string; name: string; deposit_price: string }[]
  stock: {
    product_id: string
    quantity_base: number
    min_quantity_base: number | null
    balances: { packaging_id: string; quantity: number }[]
  }[]
  customers: { id: string; code: string; name: string; phone: string | null; containers: SyncQty[] }[]
}

/* Comptabilité SYSCOHADA (Admin) */
export type JournalCode = 'AN' | 'VE' | 'AC' | 'CA' | 'BQ' | 'OD'
export type AccountRole =
  | 'sales_goods'
  | 'sales_services'
  | 'purchases'
  | 'stock_variation'
  | 'stock'
  | 'customers'
  | 'suppliers'
  | 'container_deposits'
  | 'mobile_money'
  | 'card'
  | 'bank_transfer'
  | 'other_refunds'
  | 'cash_shortage'
  | 'commissions'
  | 'suspense'
  | 'cash_register'
  | 'treasury'
  | 'expense_category'
  | 'opening_balance'

export interface AccountingAccount {
  number: string
  label: string
  is_active: boolean
  /** Visé par une affectation ou une écriture figée : suppression impossible. */
  used: boolean
}

export interface AccountMapping {
  role: AccountRole
  key_id: string | null
  key_label: string | null
  account_number: string
  account_label: string
  is_default: boolean
}

export interface AccountingLine {
  account: string
  account_label: string
  auxiliary: string | null
  label: string
  debit: string
  credit: string
}

export interface AccountingEntry {
  journal: JournalCode
  number: string | null
  date: string
  piece: string
  label: string
  source_type: string
  source_id: string
  depot_code: string
  debit_total: string
  credit_total: string
  lines: AccountingLine[]
}

export interface AccountingJournal {
  period: string
  provisional: boolean
  currency_label: string
  entries: AccountingEntry[]
}

export interface AccountingPeriod {
  period: string
  status: 'open' | 'closed'
  closed_at: string | null
  closed_by_name: string | null
  entry_count: number | null
  /** Seule période clôturable maintenant (décidé par le serveur, fuseau métier). */
  closable: boolean
}

export interface AccountingLedger {
  account: string
  account_label: string
  auxiliary: string | null
  opening: string
  lines: {
    date: string
    journal: JournalCode
    number: string | null
    piece: string
    label: string
    auxiliary: string | null
    debit: string
    credit: string
    balance: string
  }[]
  debit_total: string
  credit_total: string
  closing: string
  /** Un mois de la plage n'est pas clos. */
  provisional: boolean
}

export interface AccountingBalance {
  rows: {
    account: string
    account_label: string
    auxiliary: string | null
    opening: string
    debit: string
    credit: string
    closing: string
  }[]
  totals: { opening: string; debit: string; credit: string; closing: string }
  /** Un mois de la plage n'est pas clos. */
  provisional: boolean
}

export interface AccountingChecks {
  period: string
  cash_surpluses: {
    cash_session_id: string
    depot_code: string
    user_name: string
    closed_at: string
    difference: string
    closing_note: string | null
  }[]
  suspense_entries: AccountingEntry[]
  offline_shortages: {
    sale_id: string
    sale_number: string
    offline_ref: string | null
    product_name: string
    shortage_base: number
  }[]  /** Concordance tiers à ce jour : solde comptable de l'auxiliaire ≠ solde client/fournisseur. */
  party_mismatches: {
    kind: 'customer' | 'supplier'
    code: string
    name: string | null
    operational_balance: string | null
    accounting_balance: string
  }[]
  /** Solde (débit − crédit) du compte de reprise jusqu'à la fin de la période ; à solder. */
  opening_balance: string
}

// ─── Reprise des données ───────────────────────────────────────────────────────────────────

export type ImportKind = 'products' | 'customers' | 'suppliers' | 'stock' | 'containers'

export interface ImportRowError {
  /** Ligne du fichier (1 = en-tête, 0 = fichier entier). */
  line: number
  column: string | null
  code: string
  message: string
}

export interface ImportReport {
  kind: ImportKind
  mode: 'check' | 'apply'
  rows: number
  valid: boolean
  errors: ImportRowError[]
  summary: {
    created: number
    updated: number
    stock_value: string | null
    customer_balance: string | null
    supplier_balance: string | null
    container_quantity: number | null
  }
  file_hash: string
  import_id: string | null
}

export interface DataImport {
  id: string
  kind: ImportKind
  depot_id: string | null
  depot_code: string | null
  user_id: string
  user_name: string
  file_hash: string
  row_count: number
  summary: ImportReport['summary']
  created_at: string
}

/** Notification persistée (`GET /notifications`), propre à l'utilisateur connecté. */
export interface AppNotification {
  id: string
  depot_id: string | null
  kind: 'low_stock' | 'overdue_receivable'
  title: string
  message: string
  /** Chemin interne (ex. `/stock`, `/customers/{id}`), ou `null`. */
  link: string | null
  read_at: string | null
  created_at: string
}

export interface NotificationPage {
  unread_count: number
  items: AppNotification[]
  limit: number
  offset: number
}

/** Client en retard (`GET /receivables/overdue`) : dette non soldée au-delà de son délai de paiement. */
export interface OverdueCustomer {
  customer_id: string
  code: string
  name: string
  balance: string
  payment_term_days: number
  overdue_amount: string
  /** Jour de la dette échue la plus ancienne (AAAA-MM-JJ). */
  oldest_overdue_date: string
}

/** Délai de paiement d'un client ; `null` = aucun suivi d'échéance. */
export interface PaymentTerm {
  customer_id: string
  payment_term_days: number | null
}

/** Prévision de réapprovisionnement (`GET /depots/{id}/stock/replenishment`), unités de base. */
export interface ReplenishmentItem {
  product_id: string
  sku: string
  name: string
  current_base: number
  min_quantity_base: number | null
  /** Quantité vendue nette sur la fenêtre. */
  sold_base: number
  /** Vrai si le stock ne couvre pas l'horizon. */
  needs_reorder: boolean
  /** Conditionnements actifs, du plus grand au plus petit (base incluse). */
  packagings: ReplenishmentPackaging[]
}

export interface ReplenishmentPackaging {
  name: string
  units_per_package: number
  is_base: boolean
}

export interface ReplenishmentReport {
  window_days: number
  horizon_days: number
  items: ReplenishmentItem[]
}
