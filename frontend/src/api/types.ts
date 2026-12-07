export type Role = 'admin' | 'superuser' | 'staff'

export interface Me {
  id: string
  username: string
  full_name: string
  role: Role
  /** Vide pour un Admin (accès à tous les dépôts). */
  depot_ids: string[]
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
    revenue: string
    cost: string
    margin: string
    discount_total: string
    deposit_total: string
    payments: Record<string, string>
  }
  purchases: CountValue
  stock: { stock_value: string; products_in_stock: number; low_stock_count: number }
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
  }[]
}

export interface SalesReport {
  period: { from: string; to: string; tz: string }
  rows: {
    key: string
    label: string
    sales_count: number
    quantity_base?: number
    revenue: string
    cost: string
    margin: string
  }[]
  totals: { revenue: string; cost: string; margin: string }
}
