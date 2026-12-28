import {
  keepPreviousData,
  useInfiniteQuery,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query'
import { ApiError, api } from '../lib/api'
import { useCart } from '../features/pos/cart'
import { sellableStock } from '../features/pos/availability'
import { useAuth } from '../stores/auth'
import { useCurrency } from '../stores/currency'
import type { RefundMethod, SaleReturn } from '../features/sales/returns'
import type {
  MarginSettings,
  AccountingAccount,
  AccountingBalance,
  AccountingChecks,
  AccountingJournal,
  AccountingLedger,
  AccountingPeriod,
  AccountMapping,
  AccountRole,
  JournalCode,
  DataImport,
  ImportKind,
  ImportReport,
  Currency,
  CashSession,
  CashSessionRow,
  CommissionList,
  CommissionRate,
  CommissionStatement,
  Expense,
  ExpenseCategory,
  ExpenseSummary,
  TreasuryAccount,
  TreasuryMovement,
  Category,
  CompositionItem,
  Container,
  ContainerBalances,
  CreateSale,
  Customer,
  Dashboard,
  Depot,
  LedgerEntry,
  LoginResponse,
  Me,
  Packaging,
  Page,
  PaymentMethod,
  PriceType,
  Product,
  Quote,
  QuoteResponse,
  QuoteStatus,
  SaleResponse,
  SaleStatus,
  SaleSummary,
  SalesReport,
  ActivityMovement,
  StockMovement,
  AdminUser,
  PasswordResetRequest,
  AuditLog,
  DepotDetail,
  ContainerMovementType,
  ContainerMovementView,
  Inventory,
  Invoice,
  CreditNote,
  InventoryDetail,
  Transfer,
  TransferDetail,
  PurchaseDetail,
  PurchaseOrderDetail,
  PurchaseOrderStatus,
  PurchaseOrderSummary,
  PurchaseSummary,
  Supplier,
  SupplierLedgerEntry,
  CashMovement,
  DepotStockTotal,
  ProductTotal,
  StockView,
  UserSummary,
  NotificationPage,
  ReplenishmentReport,
  OverdueCustomer,
  PaymentTerm,
} from './types'

export const keys = {
  me: ['me'] as const,
  depots: ['depots'] as const,
  dashboard: (depotId: string, from?: string, to?: string) =>
    ['dashboard', depotId, from, to] as const,
  salesReport: (depotId: string, groupBy: string, from?: string, to?: string) =>
    ['reports', 'sales', depotId, groupBy, from, to] as const,
}

/** Fuseau du navigateur : jours des rapports et « aujourd'hui » du tableau de bord. */
export const browserTz = Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'

export function useLogin() {
  const login = useAuth((s) => s.login)
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (v: { username: string; password: string }) =>
      api.post<LoginResponse>('/auth/login', v),
    onSuccess: (r) => {
      qc.clear()
      // Le panier (localStorage) ne doit pas passer d'un utilisateur à l'autre.
      useCart.getState().clear()
      login(r.access_token, r.expires_in, r.user)
    },
  })
}

export function useMe() {
  const setUser = useAuth((s) => s.setUser)
  return useQuery({
    queryKey: keys.me,
    queryFn: async () => {
      const me = await api.get<Me>('/auth/me')
      setUser(me)
      return me
    },
    staleTime: 60_000,
  })
}

/** Devise de l'installation, recopiée dans le store local (ticket, billetage, saisie). */
export function useCurrencySync() {
  const setCurrency = useCurrency((s) => s.setCurrency)
  return useQuery({
    queryKey: ['settings', 'currency'],
    queryFn: async () => {
      const c = await api.get<Currency>('/settings/currency')
      setCurrency(c)
      return c
    },
    staleTime: 5 * 60_000,
  })
}

export function useDepots() {
  return useQuery({
    queryKey: keys.depots,
    queryFn: () => api.get<Page<Depot>>('/depots', { limit: 200 }),
    select: (p) => p.items.filter((d) => d.is_active),
    staleTime: 5 * 60_000,
  })
}

export function useDashboard(depotId: string | null, from?: string, to?: string) {
  return useQuery({
    queryKey: keys.dashboard(depotId ?? '', from, to),
    queryFn: () =>
      api.get<Dashboard>(`/depots/${depotId}/dashboard`, { from, to, tz: browserTz }),
    enabled: !!depotId,
    placeholderData: keepPreviousData,
    refetchInterval: 60_000,
  })
}

export function useSalesReport(
  depotId: string | null,
  groupBy: 'day' | 'product' | 'seller',
  from?: string,
  to?: string,
) {
  return useQuery({
    queryKey: keys.salesReport(depotId ?? '', groupBy, from, to),
    queryFn: () =>
      api.get<SalesReport>(`/depots/${depotId}/reports/sales`, {
        group_by: groupBy,
        from,
        to,
        tz: browserTz,
      }),
    enabled: !!depotId,
    placeholderData: keepPreviousData,
  })
}

// ------------------------------------ Caisse (POS) ------------------------------------

export const posKeys = {
  products: (search: string) => ['products', search] as const,
  stock: (depotId: string) => ['stock', depotId] as const,
  customers: (search: string) => ['customers', search] as const,
  session: ['cash-session', 'current'] as const,
  containers: ['containers'] as const,
  composition: (productId: string, packagingId: string) =>
    ['composition', productId, packagingId] as const,
}

export function useProducts(search: string, enabled = true) {
  return useQuery({
    enabled,
    queryKey: posKeys.products(search),
    queryFn: () =>
      api.get<Page<Product>>('/products', { active: true, search: search || undefined, limit: 200 }),
    select: (p) => p.items,
    placeholderData: keepPreviousData,
    staleTime: 5 * 60_000,
  })
}

/** Stock du dépôt indexé par produit (unité de base). */
export function useStock(depotId: string | null, enabled = true) {
  return useQuery({
    queryKey: posKeys.stock(depotId ?? ''),
    queryFn: () => api.get<Page<StockView>>(`/depots/${depotId}/stock`, { limit: 200 }),
    select: (p) => new Map(p.items.map((s) => [s.product_id, sellableStock(s.quantity_base, s.min_quantity_base)])),
    enabled: enabled && !!depotId,
    refetchInterval: 60_000,
  })
}

export function useCustomers(search: string, enabled = true) {
  return useQuery({
    enabled,
    queryKey: posKeys.customers(search),
    queryFn: () => api.get<Page<Customer>>('/customers', { search: search || undefined, limit: 20 }),
    select: (p) => p.items.filter((c) => c.is_active),
    placeholderData: keepPreviousData,
  })
}

/** Session de caisse ouverte de l'utilisateur ; `null` si aucune (404). */
export function useCashSession() {
  return useQuery({
    queryKey: posKeys.session,
    queryFn: async () => {
      try {
        return await api.get<CashSession>('/cash-sessions/current')
      } catch (e) {
        if (e instanceof ApiError && e.status === 404) return null
        throw e
      }
    },
  })
}

export function useOpenCashSession(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (openingFloat: string) =>
      api.post<CashSession>(`/depots/${depotId}/cash-sessions`, { opening_float: openingFloat }),
    onSuccess: () => qc.invalidateQueries({ queryKey: posKeys.session }),
  })
}

export function useContainers(enabled = true) {
  return useQuery({
    enabled,
    queryKey: posKeys.containers,
    queryFn: () => api.get<Container[]>('/containers'),
    staleTime: 10 * 60_000,
  })
}

/** Compositions en emballages des conditionnements du panier. */
export function useCompositions(lines: { productId: string; packagingId: string }[], enabled = true) {
  return useQueries({
    queries: (enabled ? lines : []).map((l) => ({
      queryKey: posKeys.composition(l.productId, l.packagingId),
      queryFn: () =>
        api.get<CompositionItem[]>(`/products/${l.productId}/packagings/${l.packagingId}/containers`),
      staleTime: 10 * 60_000,
    })),
    combine: (results) => ({
      data: results.flatMap((r) => r.data ?? []),
      isPending: results.some((r) => r.isPending),
      isError: results.some((r) => r.isError),
    }),
  })
}

export function useCreateSale(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    // 15 s max : au-delà la caisse bascule hors ligne (même clé d'idempotence, sans doublon).
    mutationFn: (body: CreateSale) =>
      api.post<SaleResponse>(`/depots/${depotId}/sales`, body, { timeoutMs: 15_000 }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: posKeys.session })
      qc.invalidateQueries({ queryKey: posKeys.stock(depotId ?? '') })
      qc.invalidateQueries({ queryKey: ['customers'] })
      qc.invalidateQueries({ queryKey: ['sales'] })
    },
  })
}

// --------------------------------- Sessions de caisse ---------------------------------

export const cashKeys = {
  session: (id: string) => ['cash-session', id] as const,
  movements: (id: string) => ['cash-session', id, 'movements'] as const,
  open: (depotId: string) => ['cash-sessions', depotId, 'open'] as const,
  users: ['users'] as const,
}

export function useCashSessionById(id: string | undefined) {
  return useQuery({
    queryKey: cashKeys.session(id ?? ''),
    queryFn: () => api.get<CashSession>(`/cash-sessions/${id}`),
    enabled: !!id,
  })
}

/** Journal d'une session, plus récent d'abord, par pages (« Charger plus »). */
export function useCashMovements(id: string | undefined) {
  return useInfiniteQuery({
    queryKey: cashKeys.movements(id ?? ''),
    queryFn: ({ pageParam }) =>
      api.get<Page<CashMovement>>(`/cash-sessions/${id}/movements`, { limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    enabled: !!id,
  })
}

/** Sessions ouvertes du dépôt (Admin/Superuser), par pages (« Charger plus »). */
export function useOpenSessions(depotId: string | null, enabled: boolean) {
  return useInfiniteQuery({
    queryKey: cashKeys.open(depotId ?? ''),
    queryFn: ({ pageParam }) =>
      api.get<Page<CashSessionRow>>(`/depots/${depotId}/cash-sessions`, {
        status: 'open',
        limit: LIST_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    select: (d) => d.pages.flatMap((p) => p.items),
    enabled: !!depotId && enabled,
    refetchInterval: 60_000,
  })
}

/** Noms des utilisateurs (Admin uniquement côté API). */
export function useUserNames(enabled: boolean) {
  return useQuery({
    queryKey: cashKeys.users,
    queryFn: () => api.get<Page<UserSummary>>('/users', { limit: 200 }),
    select: (p) => new Map(p.items.map((u) => [u.id, u.full_name])),
    enabled,
    staleTime: 10 * 60_000,
  })
}

function useSessionUpdated() {
  const qc = useQueryClient()
  return (s: CashSession) => {
    qc.setQueryData(cashKeys.session(s.id), s)
    qc.invalidateQueries({ queryKey: posKeys.session })
    qc.invalidateQueries({ queryKey: ['cash-sessions'] })
    qc.invalidateQueries({ queryKey: ['dashboard'] })
  }
}

export function useCashMovement(sessionId: string) {
  const updated = useSessionUpdated()
  return useMutation({
    mutationFn: (v: { kind: 'cash_in' | 'cash_out'; amount: string; reason: string }) =>
      api.post<CashSession>(`/cash-sessions/${sessionId}/movements`, v),
    onSuccess: updated,
  })
}

export function useCloseCashSession(sessionId: string) {
  const updated = useSessionUpdated()
  return useMutation({
    mutationFn: (v: { counted_cash: string; note?: string }) =>
      api.post<CashSession>(`/cash-sessions/${sessionId}/close`, v),
    onSuccess: updated,
  })
}

// ------------------------------------- Historique -------------------------------------

export const salesKeys = {
  list: (depotId: string, f: SalesFilter) => ['sales', depotId, f] as const,
  detail: (id: string) => ['sale', id] as const,
}

export interface SalesFilter {
  status?: SaleStatus
  q?: string
  /** Début de période (ISO) ; fin ouverte. */
  from?: string
  /** Fin de période (ISO, exclusive). */
  to?: string
}

const SALES_PAGE = 30

/** Historique paginé (« Charger plus »), plus récentes d'abord. */
export function useSalesHistory(depotId: string | null, f: SalesFilter) {
  return useInfiniteQuery({
    queryKey: salesKeys.list(depotId ?? '', f),
    queryFn: ({ pageParam }) =>
      api.get<Page<SaleSummary>>(`/depots/${depotId}/sales`, {
        status: f.status,
        q: f.q || undefined,
        from: f.from,
        to: f.to,
        limit: SALES_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    enabled: !!depotId,
    placeholderData: keepPreviousData,
  })
}

export function useSale(id: string | undefined) {
  return useQuery({
    queryKey: salesKeys.detail(id ?? ''),
    queryFn: () => api.get<SaleResponse>(`/sales/${id}`),
    enabled: !!id,
  })
}

/** Annulation (Admin/Superuser) : stock, caisse, crédit client et emballages inversés. */
export function useCancelSale(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (reason: string) => api.post<SaleResponse>(`/sales/${id}/cancel`, { reason }),
    onSuccess: (sale) => {
      qc.setQueryData(salesKeys.detail(id), sale)
      for (const k of [['sales'], ['stock'], ['customers'], ['dashboard'], ['reports'], ['cash-session'], ['cash-sessions']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ---------------------------------------- Devis ----------------------------------------

export type QuoteFilterStatus = QuoteStatus | 'expired'

export function useQuotes(depotId: string | null, f: { status?: QuoteFilterStatus; q?: string; from?: string; to?: string }) {
  return useInfiniteQuery({
    queryKey: ['quotes', depotId ?? '', f],
    queryFn: ({ pageParam }) =>
      api.get<Page<Quote>>(`/depots/${depotId}/quotes`, {
        status: f.status,
        q: f.q || undefined,
        from: f.from,
        to: f.to,
        limit: SALES_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    enabled: !!depotId,
    placeholderData: keepPreviousData,
  })
}

export function useQuote(id: string | undefined) {
  return useQuery({
    queryKey: ['quote', id ?? ''],
    queryFn: () => api.get<QuoteResponse>(`/quotes/${id}`),
    enabled: !!id,
  })
}

export interface CreateQuoteInput {
  idempotency_key: string
  price_type: PriceType
  customer_id?: string
  valid_until: string
  lines: { packaging_id: string; quantity: number; discount?: string }[]
  notes?: string
}

export function useCreateQuote(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CreateQuoteInput) => api.post<QuoteResponse>(`/depots/${depotId}/quotes`, body),
    onSuccess: (q) => {
      qc.setQueryData(['quote', q.id], q)
      qc.invalidateQueries({ queryKey: ['quotes'] })
    },
  })
}

export function useCancelQuote(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (reason: string) => api.post<QuoteResponse>(`/quotes/${id}/cancel`, { reason }),
    onSuccess: (q) => {
      qc.setQueryData(['quote', id], q)
      qc.invalidateQueries({ queryKey: ['quotes'] })
    },
  })
}

export interface ConvertQuoteInput {
  idempotency_key: string
  customer_id?: string
  payments: { method: PaymentMethod; amount: string }[]
  containers_returned: { container_id: string; quantity: number }[]
  loss_override_reason?: string
}

/** Transformation en vente aux prix du devis (mêmes effets qu'une vente POS). */
export function useConvertQuote(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ quoteId, ...body }: ConvertQuoteInput & { quoteId: string }) =>
      api.post<SaleResponse>(`/quotes/${quoteId}/convert`, body),
    onSuccess: (_, v) => {
      qc.invalidateQueries({ queryKey: ['quote', v.quoteId] })
      qc.invalidateQueries({ queryKey: ['quotes'] })
      qc.invalidateQueries({ queryKey: posKeys.session })
      qc.invalidateQueries({ queryKey: posKeys.stock(depotId ?? '') })
      qc.invalidateQueries({ queryKey: ['customers'] })
      qc.invalidateQueries({ queryKey: ['sales'] })
    },
  })
}

// --------------------------------------- Factures ---------------------------------------

export function useInvoices(depotId: string | null, q: string, range: { from?: string; to?: string } = {}) {
  return useInfiniteQuery({
    queryKey: ['invoices', depotId ?? '', q, range],
    queryFn: ({ pageParam }) =>
      api.get<Page<Invoice>>(`/depots/${depotId}/invoices`, { q: q || undefined, ...range, limit: SALES_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    enabled: !!depotId,
    placeholderData: keepPreviousData,
  })
}

/** Émission (une par vente ; renvoie l'existante si déjà émise). */
export function useIssueInvoice(saleId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (customerId: string | null) =>
      api.post<Invoice>(`/sales/${saleId}/invoice`, customerId ? { customer_id: customerId } : {}),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: salesKeys.detail(saleId) })
      qc.invalidateQueries({ queryKey: ['invoices'] })
    },
  })
}

/** Télécharge le PDF figé d'une facture. */
export const downloadInvoice = (id: string) => api.download(`/invoices/${id}/pdf`)

/** Avoirs du dépôt (émis automatiquement par les retours sur ventes facturées). */
export function useCreditNotes(depotId: string | null, q: string, enabled = true, range: { from?: string; to?: string } = {}) {
  return useInfiniteQuery({
    queryKey: ['credit-notes', depotId ?? '', q, range],
    queryFn: ({ pageParam }) =>
      api.get<Page<CreditNote>>(`/depots/${depotId}/credit-notes`, { q: q || undefined, ...range, limit: SALES_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    enabled: enabled && !!depotId,
    placeholderData: keepPreviousData,
  })
}

/** Télécharge le PDF figé d'un avoir. */
export const downloadCreditNote = (id: string) => api.download(`/credit-notes/${id}/pdf`)

/** Retours d'une vente (plus anciens d'abord). */
export function useSaleReturns(saleId: string | undefined) {
  return useQuery({
    queryKey: ['sale-returns', saleId ?? ''],
    queryFn: () => api.get<SaleReturn[]>(`/sales/${saleId}/returns`),
    enabled: !!saleId,
  })
}

export interface CreateSaleReturnInput {
  idempotency_key: string
  reason: string
  refund_method: RefundMethod
  lines: { sale_line_id: string; quantity: number; restock: boolean }[]
}

/** Retour partiel (Admin/Superuser) : stock, caisse ou compte client mis à jour. */
export function useCreateSaleReturn(saleId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CreateSaleReturnInput) => api.post<SaleReturn>(`/sales/${saleId}/returns`, body),
    onSuccess: () => {
      for (const k of [['sale-returns', saleId], salesKeys.detail(saleId), ['sales'], ['credit-notes'], ['stock'], ['stock-movements'], ['customers'], ['dashboard'], ['reports'], ['cash-session'], ['cash-sessions']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// -------------------------------------- Catalogue --------------------------------------

export const catalogKeys = {
  categories: ['categories'] as const,
  list: (f: CatalogFilter) => ['products', 'catalog', f] as const,
  product: (id: string) => ['product', id] as const,
}

export interface CatalogFilter {
  search?: string
  categoryId?: string
  /** `undefined` = actifs et inactifs. */
  active?: boolean
}

export function useCategories() {
  return useQuery({
    queryKey: catalogKeys.categories,
    queryFn: () => api.get<Page<Category>>('/categories', { limit: 200 }),
    select: (p) => p.items,
    staleTime: 5 * 60_000,
  })
}

/** Catégories en gestion, par pages (« Charger plus »). Les listes de choix gardent `useCategories`. */
export function useCategoriesPaged() {
  return useInfiniteQuery({
    queryKey: [...catalogKeys.categories, 'paged'],
    queryFn: ({ pageParam }) => api.get<Page<Category>>('/categories', { limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    select: (d) => d.pages.flatMap((p) => p.items),
  })
}

const CATALOG_PAGE = 50

export function useCatalog(f: CatalogFilter) {
  return useInfiniteQuery({
    queryKey: catalogKeys.list(f),
    queryFn: ({ pageParam }) =>
      api.get<Page<Product>>('/products', {
        search: f.search || undefined,
        category_id: f.categoryId,
        active: f.active,
        limit: CATALOG_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    placeholderData: keepPreviousData,
  })
}

export function useProduct(id: string | undefined) {
  return useQuery({
    queryKey: catalogKeys.product(id ?? ''),
    queryFn: () => api.get<Product>(`/products/${id}`),
    enabled: !!id,
  })
}

/** Après une écriture catalogue : fiche, listes (catalogue et caisse), compositions. */
function useCatalogUpdated() {
  const qc = useQueryClient()
  return (p?: Product) => {
    if (p) qc.setQueryData(catalogKeys.product(p.id), p)
    qc.invalidateQueries({ queryKey: ['products'] })
  }
}

export interface ProductInput {
  sku: string
  name: string
  category_id?: string
  kind: 'product' | 'service'
  is_alcoholic: boolean
  base_unit: { name: string; barcode?: string; price_retail?: string; price_wholesale?: string }
  packagings: {
    name: string
    units_per_package: number
    barcode?: string
    price_retail?: string
    price_wholesale?: string
  }[]
}

export function useCreateProduct() {
  const updated = useCatalogUpdated()
  return useMutation({
    mutationFn: (body: ProductInput) => api.post<Product>('/products', body),
    onSuccess: updated,
  })
}

export function useUpdateProduct(id: string) {
  const updated = useCatalogUpdated()
  return useMutation({
    mutationFn: (patch: Record<string, unknown>) => api.patch<Product>(`/products/${id}`, patch),
    onSuccess: updated,
  })
}

export function useAddPackaging(productId: string) {
  const updated = useCatalogUpdated()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, unknown>) =>
      api.post<Packaging>(`/products/${productId}/packagings`, body),
    onSuccess: () => {
      updated()
      qc.invalidateQueries({ queryKey: catalogKeys.product(productId) })
    },
  })
}

export function useUpdatePackaging(productId: string, packagingId: string) {
  const updated = useCatalogUpdated()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (patch: Record<string, unknown>) =>
      api.patch<Packaging>(`/products/${productId}/packagings/${packagingId}`, patch),
    onSuccess: () => {
      updated()
      qc.invalidateQueries({ queryKey: catalogKeys.product(productId) })
    },
  })
}

export function useSaveCategory() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (v: { id?: string; name?: string; is_active?: boolean }) =>
      v.id
        ? api.patch<Category>(`/categories/${v.id}`, { name: v.name, is_active: v.is_active })
        : api.post<Category>('/categories', { name: v.name }),
    onSuccess: () => qc.invalidateQueries({ queryKey: catalogKeys.categories }),
  })
}

/** Suppression d'une catégorie : refusée (409) si des produits l'utilisent. */
export function useDeleteCategory() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.delete<void>(`/categories/${id}`),
    onSuccess: () => qc.invalidateQueries({ queryKey: catalogKeys.categories }),
  })
}

export function useComposition(productId: string, packagingId: string) {
  return useQuery({
    queryKey: posKeys.composition(productId, packagingId),
    queryFn: () =>
      api.get<CompositionItem[]>(`/products/${productId}/packagings/${packagingId}/containers`),
  })
}

export function useSetComposition(productId: string, packagingId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (items: { container_id: string; quantity: number }[]) =>
      api.put<CompositionItem[]>(`/products/${productId}/packagings/${packagingId}/containers`, { items }),
    onSuccess: (data) => qc.setQueryData(posKeys.composition(productId, packagingId), data),
  })
}

// --------------------------------------- Clients ---------------------------------------

export const customerKeys = {
  list: (search: string, withBalance: boolean) => ['customers', 'list', search, withBalance] as const,
  detail: (id: string) => ['customers', 'detail', id] as const,
  ledger: (id: string) => ['customers', 'ledger', id] as const,
  containers: (id: string) => ['customers', 'containers', id] as const,
}

export function useCustomerList(search: string, withBalance: boolean) {
  return useInfiniteQuery({
    queryKey: customerKeys.list(search, withBalance),
    queryFn: ({ pageParam }) =>
      api.get<Page<Customer>>('/customers', {
        search: search || undefined,
        with_balance: withBalance || undefined,
        limit: 50,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    placeholderData: keepPreviousData,
  })
}

export function useCustomer(id: string | undefined) {
  return useQuery({
    queryKey: customerKeys.detail(id ?? ''),
    queryFn: () => api.get<Customer>(`/customers/${id}`),
    enabled: !!id,
  })
}

export function useCustomerLedger(id: string) {
  return useInfiniteQuery({
    queryKey: customerKeys.ledger(id),
    queryFn: ({ pageParam }) =>
      api.get<Page<LedgerEntry>>(`/customers/${id}/ledger`, { limit: 30, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
  })
}

export function useCustomerContainers(id: string) {
  return useQuery({
    queryKey: customerKeys.containers(id),
    queryFn: () => api.get<ContainerBalances>(`/customers/${id}/containers`),
  })
}

export interface CustomerInput {
  code?: string
  name?: string
  phone?: string
  address?: string
  credit_limit?: string
  is_active?: boolean
}

export function useSaveCustomer(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CustomerInput) =>
      id ? api.patch<Customer>(`/customers/${id}`, body) : api.post<Customer>('/customers', body),
    onSuccess: (c) => {
      qc.setQueryData(customerKeys.detail(c.id), c)
      qc.invalidateQueries({ queryKey: ['customers', 'list'] })
      qc.invalidateQueries({ queryKey: posKeys.customers('') })
    },
  })
}

/** Règlement idempotent : la clé est fournie par l'appelant (conservée pour un nouvel essai). */
export function useCustomerPayment(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: {
      idempotency_key: string
      depot_id: string
      method: Exclude<PaymentMethod, 'credit'>
      amount: string
      reference?: string
    }) => api.post<Customer>(`/customers/${id}/payments`, body),
    onSuccess: (c) => {
      qc.setQueryData(customerKeys.detail(id), c)
      for (const k of [['customers'], ['cash-session'], ['cash-sessions'], ['dashboard']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ------------------------------------ Stock ------------------------------------

/** Tri de la liste de stock : par nom, ou par date de mise à jour (récente / ancienne d'abord). */
export type StockSort = 'name' | 'updated_desc' | 'updated_asc'

export const stockKeys = {
  list: (depotId: string, search: string, lowOnly: boolean, negativeOnly = false, soldFrom?: string, sort: StockSort = 'name') =>
    ['stock', depotId, 'list', search, lowOnly, negativeOnly, soldFrom ?? '', sort] as const,
  movements: (depotId: string, productId?: string) =>
    ['stock-movements', depotId, productId ?? 'all'] as const,
}

const STOCK_PAGE = 50

/** Stock de tout le dépôt indexé par produit (catalogue) : toutes les pages, pas de filtre. */
export function useDepotStockByProduct(depotId: string | null) {
  return useQuery({
    queryKey: ['stock', depotId ?? '', 'by-product'],
    enabled: depotId !== null,
    queryFn: async () => {
      const byProduct = new Map<string, StockView>()
      for (let offset = 0; ; ) {
        const page = await api.get<Page<StockView>>(`/depots/${depotId}/stock`, { limit: 200, offset })
        for (const s of page.items) byProduct.set(s.product_id, s)
        if (page.items.length < page.limit) return byProduct
        offset = page.offset + page.items.length
      }
    },
  })
}

/** `soldFrom` : début de la période des quantités vendues (ISO) ; la fin est maintenant. */
export function useStockList(
  depotId: string | null,
  search: string,
  lowOnly: boolean,
  negativeOnly = false,
  soldFrom?: string,
  sort: StockSort = 'name',
) {
  return useInfiniteQuery({
    queryKey: stockKeys.list(depotId ?? '', search, lowOnly, negativeOnly, soldFrom, sort),
    queryFn: ({ pageParam }) =>
      api.get<Page<StockView>>(`/depots/${depotId}/stock`, {
        search: search || undefined,
        low_only: lowOnly || undefined,
        negative_only: negativeOnly || undefined,
        from: soldFrom,
        sort: sort === 'name' ? undefined : sort,
        limit: STOCK_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    placeholderData: keepPreviousData,
    enabled: !!depotId,
  })
}

/** Totaux par produit sur les dépôts accessibles, avec détail par dépôt (recherche nom/SKU). */
export function useProductTotals(search: string) {
  return useInfiniteQuery({
    queryKey: ['stock', 'totals', search],
    queryFn: ({ pageParam }) =>
      api.get<Page<ProductTotal>>('/stock/totals', {
        search: search || undefined,
        limit: STOCK_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    placeholderData: keepPreviousData,
  })
}

/** Valeur et alertes de tous les produits, par dépôt accessible. */
export function useDepotStockTotals() {
  return useQuery({
    queryKey: ['stock', 'depots'],
    queryFn: () => api.get<DepotStockTotal[]>('/stock/depots'),
    placeholderData: keepPreviousData,
  })
}

/** Ligne de stock d'un produit (null si jamais stocké dans ce dépôt). */
export function useStockItem(depotId: string | null, productId: string | undefined) {
  return useQuery({
    queryKey: ['stock', depotId ?? '', 'item', productId ?? ''],
    queryFn: () =>
      api.get<Page<StockView>>(`/depots/${depotId}/stock`, { product_id: productId, limit: 1 }),
    select: (p) => p.items[0] ?? null,
    enabled: !!depotId && !!productId,
  })
}

/**
 * Derniers mouvements de tous les dépôts accessibles (cloche). Clé sous `stock-movements` :
 * invalidée par chaque écriture de stock de cet appareil ; les autres postes et dépôts sont vus
 * au prochain rafraîchissement (30 s).
 */
export function useStockActivity(enabled = true) {
  return useQuery({
    queryKey: ['stock-movements', 'activity'] as const,
    queryFn: () => api.get<Page<ActivityMovement>>('/stock/activity', { limit: 100 }),
    enabled,
    refetchInterval: 30_000,
  })
}

/**
 * Notifications persistées de l'utilisateur (alertes stock faible, relances clients), tous dépôts.
 * Rafraîchies toutes les 30 s ; le marquage de lecture les renvoie à jour.
 */
export function useNotifications(enabled = true) {
  return useQuery({
    queryKey: ['notifications'] as const,
    queryFn: () => api.get<NotificationPage>('/notifications', { limit: 50 }),
    enabled,
    refetchInterval: 30_000,
  })
}

export function useMarkNotificationRead() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.post<void>(`/notifications/${id}/read`),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['notifications'] }),
  })
}

export function useMarkAllNotificationsRead() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: () => api.post<{ updated: number }>('/notifications/read-all'),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['notifications'] }),
  })
}

/** Prévision de réapprovisionnement du dépôt (tout utilisateur du dépôt). */
export function useReplenishment(depotId: string | null, horizonDays: number) {
  return useQuery({
    queryKey: ['stock', depotId, 'replenishment', horizonDays] as const,
    queryFn: () =>
      api.get<ReplenishmentReport>(`/depots/${depotId}/stock/replenishment`, { horizon_days: horizonDays }),
    enabled: !!depotId,
  })
}

/** Clients en retard (Admin, Superuser), du plus gros montant échu au plus petit. */
/** Relances, par pages (« Charger plus »), du plus gros montant échu au plus petit. */
export function useOverdueCustomers(enabled = true) {
  return useInfiniteQuery({
    queryKey: ['receivables', 'overdue'] as const,
    queryFn: ({ pageParam }) =>
      api.get<Page<OverdueCustomer>>('/receivables/overdue', { limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    enabled,
  })
}

/** Délai de paiement d'un client (Admin, Superuser). */
export function usePaymentTerm(customerId: string, enabled = true) {
  return useQuery({
    queryKey: ['receivables', 'term', customerId] as const,
    queryFn: () => api.get<PaymentTerm>(`/customers/${customerId}/payment-term`),
    enabled: enabled && !!customerId,
  })
}

export function useSetPaymentTerm(customerId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (days: number | null) =>
      api.put<PaymentTerm>(`/customers/${customerId}/payment-term`, { payment_term_days: days }),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['receivables'] }),
  })
}

export function useStockMovements(depotId: string | null, productId?: string) {
  return useInfiniteQuery({
    queryKey: stockKeys.movements(depotId ?? '', productId),
    queryFn: ({ pageParam }) =>
      api.get<Page<StockMovement>>(`/depots/${depotId}/stock/movements`, {
        product_id: productId,
        limit: STOCK_PAGE,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: (last) =>
      last.items.length < last.limit ? undefined : last.offset + last.items.length,
    enabled: !!depotId,
  })
}

function invalidateStock(qc: ReturnType<typeof useQueryClient>) {
  for (const k of [['stock'], ['stock-movements'], ['dashboard'], ['reports']]) {
    qc.invalidateQueries({ queryKey: k })
  }
}

export interface AdjustmentInput {
  idempotency_key: string
  reason: string
  lines: { packaging_id: string; quantity: number; unit_cost?: string }[]
}

/** Ajustement (Admin/Superuser) : entrées/sorties signées, déconditionnement automatique. */
export function useStockAdjust(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: AdjustmentInput) =>
      api.post<{ stock: StockView[] }>(`/depots/${depotId}/stock/adjustments`, body),
    onSuccess: () => invalidateStock(qc),
  })
}

export function useSetThreshold(depotId: string | null, productId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (min: number | null) =>
      api.put<StockView>(`/depots/${depotId}/stock/${productId}/threshold`, {
        min_quantity_base: min,
      }),
    onSuccess: () => invalidateStock(qc),
  })
}

// ------------------------------------ Fournisseurs / achats ------------------------------------

export const supplierKeys = {
  list: (search: string, withBalance: boolean) => ['suppliers', 'list', search, withBalance] as const,
  detail: (id: string) => ['suppliers', 'detail', id] as const,
  ledger: (id: string) => ['suppliers', 'ledger', id] as const,
  containers: (id: string) => ['suppliers', 'containers', id] as const,
}

const nextOffset = (last: Page<unknown>) =>
  last.items.length < last.limit ? undefined : last.offset + last.items.length

/** Taille de page des listes de gestion chargées par « Charger plus ». */
const LIST_PAGE = 50

export function useSupplierList(search: string, withBalance: boolean) {
  return useInfiniteQuery({
    queryKey: supplierKeys.list(search, withBalance),
    queryFn: ({ pageParam }) =>
      api.get<Page<Supplier>>('/suppliers', {
        search: search || undefined,
        with_balance: withBalance || undefined,
        limit: 50,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    placeholderData: keepPreviousData,
  })
}

export function useSupplier(id: string | undefined) {
  return useQuery({
    queryKey: supplierKeys.detail(id ?? ''),
    queryFn: () => api.get<Supplier>(`/suppliers/${id}`),
    enabled: !!id,
  })
}

export function useSupplierLedger(id: string) {
  return useInfiniteQuery({
    queryKey: supplierKeys.ledger(id),
    queryFn: ({ pageParam }) =>
      api.get<Page<SupplierLedgerEntry>>(`/suppliers/${id}/ledger`, { limit: 30, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
  })
}

export function useSupplierContainers(id: string) {
  return useQuery({
    queryKey: supplierKeys.containers(id),
    queryFn: () => api.get<ContainerBalances>(`/suppliers/${id}/containers`),
  })
}

export interface SupplierInput {
  code?: string
  name?: string
  phone?: string
  address?: string
  is_active?: boolean
}

export function useSaveSupplier(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: SupplierInput) =>
      id ? api.patch<Supplier>(`/suppliers/${id}`, body) : api.post<Supplier>('/suppliers', body),
    onSuccess: (s) => {
      qc.setQueryData(supplierKeys.detail(s.id), s)
      qc.invalidateQueries({ queryKey: ['suppliers', 'list'] })
    },
  })
}

export type NonCreditMethod = Exclude<PaymentMethod, 'credit'>

/** Règlement fournisseur (≤ solde dû) ; espèces → sortie de la caisse du payeur. */
export function useSupplierPayment(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: {
      idempotency_key: string
      depot_id: string
      method: NonCreditMethod
      amount: string
      reference?: string
    }) => api.post<Supplier>(`/suppliers/${id}/payments`, body),
    onSuccess: () => {
      for (const k of [['suppliers'], ['cash-session'], ['cash-sessions'], ['dashboard']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

export const purchaseKeys = {
  list: (depotId: string, q: string, supplierId?: string) =>
    ['purchases', 'list', depotId, q, supplierId ?? 'all'] as const,
  detail: (id: string) => ['purchases', 'detail', id] as const,
}

export function usePurchases(depotId: string | null, q: string, supplierId?: string, range: { from?: string; to?: string } = {}) {
  return useInfiniteQuery({
    queryKey: [...purchaseKeys.list(depotId ?? '', q, supplierId), range],
    queryFn: ({ pageParam }) =>
      api.get<Page<PurchaseSummary>>(`/depots/${depotId}/purchases`, {
        q: q || undefined,
        supplier_id: supplierId,
        ...range,
        limit: 30,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    placeholderData: keepPreviousData,
    enabled: !!depotId,
  })
}

export function usePurchase(id: string | undefined) {
  return useQuery({
    queryKey: purchaseKeys.detail(id ?? ''),
    queryFn: () => api.get<PurchaseDetail>(`/purchases/${id}`),
    enabled: !!id,
  })
}

export interface CreatePurchaseInput {
  idempotency_key: string
  supplier_id: string
  supplier_reference?: string
  lines: { packaging_id: string; quantity: number; unit_cost: string }[]
  payments: { method: NonCreditMethod; amount: string; reference?: string }[]
  notes?: string
  containers_returned: { container_id: string; quantity: number }[]
}

/** Réception : stock au coût saisi, dette fournisseur, espèces, emballages. */
export function useCreatePurchase(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CreatePurchaseInput) =>
      api.post<PurchaseDetail>(`/depots/${depotId}/purchases`, body),
    onSuccess: (p) => {
      qc.setQueryData(purchaseKeys.detail(p.id), p)
      for (const k of [['purchases'], ['suppliers'], ['stock'], ['stock-movements'], ['cash-session'], ['cash-sessions'], ['dashboard'], ['reports']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ------------------------------------ Commandes fournisseurs ------------------------------------

/** `pending` = ouvertes ou partiellement reçues. */
export type PurchaseOrderFilter = 'pending' | PurchaseOrderStatus | 'all'

export const purchaseOrderKeys = {
  list: (depotId: string, status: PurchaseOrderFilter, q: string) =>
    ['purchase-orders', 'list', depotId, status, q] as const,
  detail: (id: string) => ['purchase-orders', 'detail', id] as const,
}

export function usePurchaseOrders(depotId: string | null, status: PurchaseOrderFilter, q: string, range: { from?: string; to?: string } = {}) {
  return useInfiniteQuery({
    queryKey: [...purchaseOrderKeys.list(depotId ?? '', status, q), range],
    queryFn: ({ pageParam }) =>
      api.get<Page<PurchaseOrderSummary>>(`/depots/${depotId}/purchase-orders`, {
        status: status === 'all' ? undefined : status,
        q: q || undefined,
        ...range,
        limit: 30,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    placeholderData: keepPreviousData,
    enabled: !!depotId,
  })
}

export function usePurchaseOrder(id: string | undefined) {
  return useQuery({
    queryKey: purchaseOrderKeys.detail(id ?? ''),
    queryFn: () => api.get<PurchaseOrderDetail>(`/purchase-orders/${id}`),
    enabled: !!id,
  })
}

export interface CreatePurchaseOrderInput {
  idempotency_key: string
  supplier_id: string
  expected_date?: string
  notes?: string
  lines: { packaging_id: string; quantity: number; unit_cost: string }[]
}

export function useCreatePurchaseOrder(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CreatePurchaseOrderInput) =>
      api.post<PurchaseOrderDetail>(`/depots/${depotId}/purchase-orders`, body),
    onSuccess: (o) => {
      qc.setQueryData(purchaseOrderKeys.detail(o.id), o)
      qc.invalidateQueries({ queryKey: ['purchase-orders', 'list'] })
    },
  })
}

export interface ReceivePurchaseOrderInput {
  idempotency_key: string
  supplier_reference?: string
  notes?: string
  lines: { order_line_id: string; quantity: number; unit_cost: string }[]
  payments: CreatePurchaseInput['payments']
  containers_returned: CreatePurchaseInput['containers_returned']
}

/** Réception : achat lié (stock, dette, espèces, emballages) ; reliquat mis à jour. */
export function useReceivePurchaseOrder(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: ReceivePurchaseOrderInput) =>
      api.post<PurchaseDetail>(`/purchase-orders/${id}/receive`, body),
    onSuccess: (p) => {
      qc.setQueryData(purchaseKeys.detail(p.id), p)
      for (const k of [['purchase-orders'], ['purchases'], ['suppliers'], ['stock'], ['stock-movements'], ['cash-session'], ['cash-sessions'], ['dashboard'], ['reports']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

/** Solder (reliquat abandonné) ou annuler (rien reçu), motif obligatoire. */
export function useClosePurchaseOrder(id: string, action: 'close' | 'cancel') {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (reason: string) => api.post<PurchaseOrderDetail>(`/purchase-orders/${id}/${action}`, { reason }),
    onSuccess: (o) => {
      qc.setQueryData(purchaseOrderKeys.detail(o.id), o)
      qc.invalidateQueries({ queryKey: ['purchase-orders', 'list'] })
    },
  })
}

// ------------------------------------ Transferts ------------------------------------

export type TransferDirection = 'outgoing' | 'incoming'

export function useTransfers(depotId: string | null, direction?: TransferDirection, range: { from?: string; to?: string } = {}) {
  return useInfiniteQuery({
    queryKey: ['transfers', 'list', depotId ?? '', direction ?? 'all', range],
    queryFn: ({ pageParam }) =>
      api.get<Page<Transfer>>(`/depots/${depotId}/transfers`, { direction, ...range, limit: 30, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    placeholderData: keepPreviousData,
    enabled: !!depotId,
  })
}

export function useTransfer(id: string | undefined) {
  return useQuery({
    queryKey: ['transfers', 'detail', id ?? ''],
    queryFn: () => api.get<TransferDetail>(`/transfers/${id}`),
    enabled: !!id,
  })
}

export interface CreateTransferInput {
  idempotency_key: string
  dest_depot_id: string
  lines: { packaging_id: string; quantity: number }[]
  notes?: string
}

/** Transfert immédiat (Admin/Superuser, accès aux deux dépôts) : valeur conservée au CUMP source. */
export function useCreateTransfer(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: CreateTransferInput) => api.post<TransferDetail>(`/depots/${depotId}/transfers`, body),
    onSuccess: (t) => {
      qc.setQueryData(['transfers', 'detail', t.id], t)
      for (const k of [['transfers'], ['stock'], ['stock-movements'], ['dashboard'], ['reports']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ------------------------------------ Inventaires ------------------------------------

export function useInventories(depotId: string | null) {
  return useInfiniteQuery({
    queryKey: ['inventories', 'list', depotId ?? ''],
    queryFn: ({ pageParam }) =>
      api.get<Page<Inventory>>(`/depots/${depotId}/inventories`, { limit: 30, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    enabled: !!depotId,
  })
}

export function useInventory(id: string | undefined) {
  return useQuery({
    queryKey: ['inventories', 'detail', id ?? ''],
    queryFn: () => api.get<InventoryDetail>(`/inventories/${id}`),
    enabled: !!id,
  })
}

function useInventoryWrite<B>(fn: (body: B) => Promise<InventoryDetail>, stockChanged = false) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: fn,
    onSuccess: (inv) => {
      qc.setQueryData(['inventories', 'detail', inv.id], inv)
      qc.invalidateQueries({ queryKey: ['inventories', 'list'] })
      if (stockChanged) {
        for (const k of [['stock'], ['stock-movements'], ['dashboard'], ['reports']]) {
          qc.invalidateQueries({ queryKey: k })
        }
      }
    },
  })
}

export function useOpenInventory(depotId: string | null) {
  return useInventoryWrite((body: { notes?: string }) =>
    api.post<InventoryDetail>(`/depots/${depotId}/inventories`, body),
  )
}

export function useCountInventory(id: string) {
  return useInventoryWrite((body: { lines: { packaging_id: string; counted_quantity: number }[] }) =>
    api.put<InventoryDetail>(`/inventories/${id}/counts`, body),
  )
}

export function useValidateInventory(id: string) {
  return useInventoryWrite(() => api.post<InventoryDetail>(`/inventories/${id}/validate`), true)
}

export function useCancelInventory(id: string) {
  return useInventoryWrite((body: { reason: string }) =>
    api.post<InventoryDetail>(`/inventories/${id}/cancel`, body),
  )
}

// ------------------------------------ Emballages / consignes ------------------------------------

/** Catalogue complet (inactifs compris) pour la gestion ; `useContainers` = actifs (caisse). */
export function useAllContainers() {
  return useQuery({
    queryKey: ['containers', 'all'],
    queryFn: () => api.get<Container[]>('/containers', { include_inactive: true }),
  })
}

export function useDepotContainers(depotId: string | null) {
  return useQuery({
    queryKey: ['container-balances', depotId ?? ''],
    queryFn: () => api.get<ContainerBalances>(`/depots/${depotId}/containers`),
    enabled: !!depotId,
  })
}

export function useContainerMovements(depotId: string | null) {
  return useInfiniteQuery({
    queryKey: ['container-movements', depotId ?? ''],
    queryFn: ({ pageParam }) =>
      api.get<Page<ContainerMovementView>>(`/depots/${depotId}/containers/movements`, { limit: 30, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    enabled: !!depotId,
  })
}

export interface ContainerInput {
  code?: string
  name?: string
  deposit_price?: string
  is_active?: boolean
}

/** Création / modification (Admin/Superuser ; changement de prix de consigne audité). */
export function useSaveContainer(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: ContainerInput) =>
      id ? api.patch<Container>(`/containers/${id}`, body) : api.post<Container>('/containers', body),
    onSuccess: () => {
      for (const k of [['containers'], ['container-balances'], ['composition']]) qc.invalidateQueries({ queryKey: k })
    },
  })
}

export interface ContainerOperationInput {
  idempotency_key: string
  movement_type: Exclude<ContainerMovementType, 'exchange' | 'sale_cancel'>
  customer_id?: string
  supplier_id?: string
  reason?: string
  reference?: string
  lines: { container_id: string; quantity: number }[]
}

export function useContainerOperation(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: ContainerOperationInput) =>
      api.post<{ operation_id: string; refund_amount?: string }>(`/depots/${depotId}/containers/movements`, body),
    onSuccess: () => {
      for (const k of [['container-balances'], ['container-movements'], ['customers'], ['suppliers'], ['cash-session'], ['cash-sessions'], ['dashboard']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ------------------------------------ Administration (Admin) ------------------------------------

export function useUsers(enabled = true) {
  return useQuery({
    queryKey: ['users', 'list'],
    queryFn: () => api.get<Page<AdminUser>>('/users', { limit: 200 }),
    select: (p) => p.items,
    enabled,
  })
}

/** Tous les utilisateurs, par pages (« Charger plus ») : liste de gestion uniquement. */
export function useUsersPaged() {
  return useInfiniteQuery({
    queryKey: ['users', 'paged'],
    queryFn: ({ pageParam }) => api.get<Page<AdminUser>>('/users', { limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    select: (d) => d.pages.flatMap((p) => p.items),
  })
}

export function useSaveUser(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, unknown>) =>
      id ? api.patch<AdminUser>(`/users/${id}`, body) : api.post<AdminUser>('/users', body),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['users'] })
      qc.invalidateQueries({ queryKey: keys.me })
    },
  })
}

/** Réinitialisation par l'Admin : mot de passe temporaire, demande ouverte résolue. */
export function useResetPassword(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (new_password: string) => api.put<unknown>(`/users/${id}/password`, { new_password }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['users'] })
      qc.invalidateQueries({ queryKey: ['reset-requests'] })
    },
  })
}

/** Changement de son propre mot de passe (tout utilisateur, y compris le temporaire). */
export function useChangePassword() {
  return useMutation({
    mutationFn: (body: { current_password: string; new_password: string }) => api.post<unknown>('/auth/password', body),
    onSuccess: () => {
      const { user, setUser } = useAuth.getState()
      if (user?.must_change_password) setUser({ ...user, must_change_password: false })
    },
  })
}

/** Inscription publique : compte en attente d'activation par un Admin. */
export function useRegister() {
  return useMutation({
    mutationFn: (body: { username: string; full_name: string; password: string }) =>
      api.post<{ username: string; pending_approval: boolean }>('/auth/register', body),
  })
}

/** Demande publique de réinitialisation (réponse identique, compte connu ou non). */
export function useRequestPasswordReset() {
  return useMutation({
    mutationFn: (body: { username: string; message?: string }) =>
      api.post<unknown>('/auth/password-reset-requests', body),
  })
}

export function useResetRequests(enabled = true) {
  return useQuery({
    queryKey: ['reset-requests'],
    queryFn: () => api.get<PasswordResetRequest[]>('/password-reset-requests'),
    enabled,
    refetchInterval: 60_000,
  })
}

export function useDismissResetRequest() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.post<unknown>(`/password-reset-requests/${id}/dismiss`),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['reset-requests'] }),
  })
}

/** Refus d'une inscription en attente (le compte est supprimé). */
export function useRejectRegistration() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (id: string) => api.delete<unknown>(`/users/${id}`),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['users'] }),
  })
}

/** Tous les dépôts, inactifs compris (gestion), par pages ; `useDepots` = actifs autorisés. */
export function useAllDepots() {
  return useInfiniteQuery({
    queryKey: [...keys.depots, 'all'],
    queryFn: ({ pageParam }) => api.get<Page<DepotDetail>>('/depots', { limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    select: (d) => d.pages.flatMap((p) => p.items),
  })
}

export function useSaveDepot(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, unknown>) =>
      id ? api.patch<DepotDetail>(`/depots/${id}`, body) : api.post<DepotDetail>('/depots', body),
    onSuccess: () => qc.invalidateQueries({ queryKey: keys.depots }),
  })
}

/** Seuil de marge minimale global (lecture : tout utilisateur connecté). */
export function useMarginSettings() {
  return useQuery({
    queryKey: ['settings', 'margin'],
    queryFn: () => api.get<MarginSettings>('/settings/margin'),
    staleTime: 5 * 60_000,
  })
}

/** Admin : nouveau seuil global (en pourcentage, chaîne). */
export function useSetMarginSettings() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: MarginSettings) => api.put<MarginSettings>('/settings/margin', body),
    onSuccess: (m) => qc.setQueryData(['settings', 'margin'], m),
  })
}

/** Admin : nouvelle devise (aucun montant converti) ; recopiée dans le store local. */
export function useSetCurrency() {
  const qc = useQueryClient()
  const setCurrency = useCurrency((s) => s.setCurrency)
  return useMutation({
    mutationFn: (body: Currency) => api.put<Currency>('/settings/currency', body),
    onSuccess: (c) => {
      setCurrency(c)
      qc.setQueryData(['settings', 'currency'], c)
    },
  })
}

// ------------------------------------ Journal d'audit ------------------------------------

export interface AuditFilter {
  /** `null` = tous les dépôts (Admin uniquement). */
  depotId: string | null
  category?: string
  from?: string
  /** Borne de fin exclusive (ISO) : `from` < `to` exigé par le serveur. */
  to?: string
}

export function useAuditLogs(f: AuditFilter, enabled = true) {
  return useInfiniteQuery({
    queryKey: ['audit', f],
    queryFn: ({ pageParam }) =>
      api.get<Page<AuditLog>>('/audit-logs', {
        depot_id: f.depotId ?? undefined,
        category: f.category,
        from: f.from,
        to: f.to,
        limit: 50,
        offset: pageParam,
      }),
    initialPageParam: 0,
    getNextPageParam: nextOffset,
    enabled,
  })
}

// ------------------------------------ Commissions ------------------------------------

const commissionKeys = {
  rates: (userId: string) => ['commission-rates', userId] as const,
  list: (depotId: string, month: string) => ['commissions', depotId, 'list', month] as const,
  statement: (depotId: string, sellerId: string, month: string) => ['commissions', depotId, sellerId, month] as const,
}

export function useCommissionRates(userId: string | undefined) {
  return useQuery({
    queryKey: commissionKeys.rates(userId ?? ''),
    queryFn: () => api.get<CommissionRate[]>(`/users/${userId}/commission-rates`),
    enabled: !!userId,
  })
}

export function useSetCommissionRate(userId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: { rate: string; effective_from?: string }) =>
      api.put<CommissionRate>(`/users/${userId}/commission-rate`, body),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: commissionKeys.rates(userId) })
      qc.invalidateQueries({ queryKey: ['commissions'] })
    },
  })
}

export function useCommissions(depotId: string | null, month: string) {
  return useQuery({
    queryKey: commissionKeys.list(depotId ?? '', month),
    queryFn: () => api.get<CommissionList>(`/depots/${depotId}/commissions?month=${month}`),
    enabled: !!depotId,
  })
}

export function useCommissionStatement(depotId: string | null, sellerId: string | undefined, month: string) {
  return useQuery({
    queryKey: commissionKeys.statement(depotId ?? '', sellerId ?? '', month),
    queryFn: () => api.get<CommissionStatement>(`/depots/${depotId}/commissions/${sellerId}?month=${month}`),
    enabled: !!depotId && !!sellerId,
  })
}

export function usePayCommission(depotId: string | null, sellerId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: { idempotency_key: string; month: string; expected_amount: string; notes?: string }) =>
      api.post<CommissionStatement>(`/depots/${depotId}/commissions/${sellerId}/payouts`, body),
    onSuccess: () => {
      for (const k of [['commissions'], ['cash-session'], ['cash-sessions']]) {
        qc.invalidateQueries({ queryKey: k })
      }
    },
  })
}

// ------------------------------------ Trésorerie ------------------------------------

const treasuryKeys = {
  accounts: ['treasury', 'accounts'] as const,
  movements: (id: string) => ['treasury', 'movements', id] as const,
}

/** Après toute écriture touchant un coffre ou une banque. */
function invalidateTreasury(qc: ReturnType<typeof useQueryClient>) {
  for (const k of [['treasury'], ['expenses'], ['cash-session'], ['cash-sessions']]) qc.invalidateQueries({ queryKey: k })
}

export function useTreasuryAccounts(enabled = true) {
  return useQuery({
    queryKey: treasuryKeys.accounts,
    queryFn: () => api.get<TreasuryAccount[]>('/treasury/accounts'),
    enabled,
  })
}

export function useTreasuryMovements(accountId: string | undefined) {
  return useInfiniteQuery({
    queryKey: treasuryKeys.movements(accountId ?? ''),
    queryFn: ({ pageParam }) =>
      api.get<Page<TreasuryMovement>>(`/treasury/accounts/${accountId}/movements?limit=50&offset=${pageParam}`),
    initialPageParam: 0,
    getNextPageParam: (last) => (last.items.length < last.limit ? undefined : last.offset + last.limit),
    enabled: !!accountId,
  })
}

export function useSaveBankAccount(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, unknown>) =>
      id ? api.patch<TreasuryAccount>(`/treasury/accounts/${id}`, body) : api.post<TreasuryAccount>('/treasury/accounts', body),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['treasury'] }),
  })
}

export function useTreasuryEntry(accountId: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: { idempotency_key: string; kind: string; amount: string; reason?: string }) =>
      api.post<TreasuryAccount>(`/treasury/accounts/${accountId}/entries`, body),
    onSuccess: () => invalidateTreasury(qc),
  })
}

export function useTreasuryTransfer() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, string>) =>
      api.post<{ transfer_id: string; from: TreasuryAccount; to: TreasuryAccount }>('/treasury/transfers', body),
    onSuccess: () => invalidateTreasury(qc),
  })
}

export function useExpenseCategories(enabled = true) {
  return useQuery({
    queryKey: ['expense-categories'],
    queryFn: () => api.get<ExpenseCategory[]>('/expense-categories'),
    enabled,
  })
}

export function useSaveExpenseCategory(id?: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: { name?: string; is_active?: boolean }) =>
      id
        ? api.patch<ExpenseCategory>(`/expense-categories/${id}`, body)
        : api.post<ExpenseCategory>('/expense-categories', body),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['expense-categories'] }),
  })
}

export interface ExpenseFilters {
  categoryId?: string
  status?: 'active' | 'cancelled'
  q?: string
  from?: string
  to?: string
}

export function useExpenses(depotId: string | null, f: ExpenseFilters) {
  return useInfiniteQuery({
    queryKey: ['expenses', depotId, 'list', f],
    queryFn: ({ pageParam }) => {
      const p = new URLSearchParams({ limit: '50', offset: String(pageParam) })
      if (f.categoryId) p.set('category_id', f.categoryId)
      if (f.status) p.set('status', f.status)
      if (f.q?.trim()) p.set('q', f.q.trim())
      if (f.from) p.set('from', f.from)
      if (f.to) p.set('to', f.to)
      return api.get<Page<Expense>>(`/depots/${depotId}/expenses?${p}`)
    },
    initialPageParam: 0,
    getNextPageParam: (last) => (last.items.length < last.limit ? undefined : last.offset + last.limit),
    enabled: !!depotId,
  })
}

export function useExpense(id: string | undefined) {
  return useQuery({
    queryKey: ['expenses', 'detail', id],
    queryFn: () => api.get<Expense>(`/expenses/${id}`),
    enabled: !!id,
  })
}

export function useCreateExpense(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, string>) => api.post<Expense>(`/depots/${depotId}/expenses`, body),
    onSuccess: () => invalidateTreasury(qc),
  })
}

export function useCancelExpense(id: string) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (reason: string) => api.post<Expense>(`/expenses/${id}/cancel`, { reason }),
    onSuccess: () => invalidateTreasury(qc),
  })
}

export function useExpenseSummary(depotId: string | null) {
  return useQuery({
    queryKey: ['expenses', depotId, 'summary'],
    queryFn: () => api.get<ExpenseSummary>(`/depots/${depotId}/expenses/summary`),
    enabled: !!depotId,
  })
}

/* ---------- Comptabilité (Admin) ---------- */

export interface JournalFilter {
  period: string
  journal?: JournalCode
  depotId?: string
}

export interface LedgerFilter {
  account: string
  auxiliary?: string
  fromPeriod: string
  toPeriod: string
}

export interface BalanceFilter {
  fromPeriod: string
  toPeriod: string
  auxiliaries: boolean
}

const journalQuery = (f: JournalFilter) => ({ period: f.period, journal: f.journal, depot_id: f.depotId })
const ledgerQuery = (f: LedgerFilter) => ({
  account: f.account.trim(),
  auxiliary: f.auxiliary?.trim() || undefined,
  from_period: f.fromPeriod,
  to_period: f.toPeriod,
})
const balanceQuery = (f: BalanceFilter) => ({
  from_period: f.fromPeriod,
  to_period: f.toPeriod,
  auxiliaries: f.auxiliaries ? 'true' : undefined,
})

export function useAccountingPeriods() {
  return useQuery({
    queryKey: ['accounting', 'periods'],
    queryFn: () => api.get<AccountingPeriod[]>('/accounting/periods'),
  })
}

export function useJournal(f: JournalFilter) {
  return useQuery({
    queryKey: ['accounting', 'journal', f],
    queryFn: () => api.get<AccountingJournal>('/accounting/journal', journalQuery(f)),
    placeholderData: keepPreviousData,
  })
}

export function useLedger(f: LedgerFilter) {
  return useQuery({
    queryKey: ['accounting', 'ledger', f],
    queryFn: () => api.get<AccountingLedger>('/accounting/ledger', ledgerQuery(f)),
    enabled: /^[0-9]{2,12}$/.test(f.account.trim()) && f.fromPeriod <= f.toPeriod,
    placeholderData: keepPreviousData,
  })
}

export function useBalance(f: BalanceFilter) {
  return useQuery({
    queryKey: ['accounting', 'balance', f],
    queryFn: () => api.get<AccountingBalance>('/accounting/balance', balanceQuery(f)),
    enabled: f.fromPeriod <= f.toPeriod,
    placeholderData: keepPreviousData,
  })
}

export function useAccountingChecks(period: string | null) {
  return useQuery({
    queryKey: ['accounting', 'checks', period],
    queryFn: () => api.get<AccountingChecks>('/accounting/checks', { period: period ?? undefined }),
    enabled: !!period,
  })
}

export function useAccounts() {
  return useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: () => api.get<AccountingAccount[]>('/accounting/accounts'),
  })
}

export function useMappings() {
  return useQuery({
    queryKey: ['accounting', 'mappings'],
    queryFn: () => api.get<AccountMapping[]>('/accounting/mappings'),
  })
}

/** Toute écriture de paramétrage ou clôture : brouillards, balances et périodes à relire. */
function invalidateAccounting(qc: ReturnType<typeof useQueryClient>) {
  qc.invalidateQueries({ queryKey: ['accounting'] })
}

export function useClosePeriodMutation() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (period: string) => api.post<AccountingPeriod>(`/accounting/periods/${period}/close`),
    onSuccess: () => invalidateAccounting(qc),
  })
}

export function useSetMapping() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: { role: AccountRole; key_id: string | null; account_number: string | null }) =>
      api.put<AccountMapping>('/accounting/mappings', body),
    onSuccess: () => invalidateAccounting(qc),
  })
}

export function useAccountMutations() {
  const qc = useQueryClient()
  const onSuccess = () => invalidateAccounting(qc)
  return {
    create: useMutation({
      mutationFn: (body: { number: string; label: string }) => api.post<AccountingAccount>('/accounting/accounts', body),
      onSuccess,
    }),
    update: useMutation({
      mutationFn: ({ number, ...body }: { number: string; label?: string; is_active?: boolean }) =>
        api.patch<AccountingAccount>(`/accounting/accounts/${number}`, body),
      onSuccess,
    }),
    remove: useMutation({
      mutationFn: (number: string) => api.delete<void>(`/accounting/accounts/${number}`),
      onSuccess,
    }),
  }
}

export const downloadJournal = (f: JournalFilter, format: 'csv' | 'xlsx') =>
  api.download('/accounting/journal/export', { ...journalQuery(f), format })
export const downloadLedger = (f: LedgerFilter, format: 'xlsx' | 'pdf') =>
  api.download('/accounting/ledger/export', { ...ledgerQuery(f), format })
export const downloadBalance = (f: BalanceFilter, format: 'xlsx' | 'pdf') =>
  api.download('/accounting/balance/export', { ...balanceQuery(f), format })

// ─── Reprise des données (Admin) ───────────────────────────────────────────────────────────

export interface ImportRequest {
  kind: ImportKind
  file: File
  contentType: string
  /** Dépôt concerné (tous les types sauf `products`). */
  depotId: string | null
  /** Même clé pour le contrôle et l'application d'un même fichier. */
  idempotencyKey: string
}

const importKeys = {
  all: ['imports'] as const,
  list: (kind?: ImportKind) => ['imports', 'list', kind ?? 'all'] as const,
}

function runImport(r: ImportRequest, mode: 'check' | 'apply') {
  return api
    .upload<ImportReport>(`/imports/${r.kind}`, r.file, r.contentType, {
      mode,
      depot_id: r.kind === 'products' ? null : r.depotId,
      idempotency_key: mode === 'apply' ? r.idempotencyKey : null,
    })
    .then((x) => x.report)
}

/** Contrôle à blanc : rien n'est écrit. */
export function useImportCheck() {
  return useMutation({ mutationFn: (r: ImportRequest) => runImport(r, 'check') })
}

/** Application tout-ou-rien ; toutes les données lues ailleurs peuvent avoir changé. */
export function useImportApply() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (r: ImportRequest) => runImport(r, 'apply'),
    onSuccess: (report) => {
      if (report.valid) qc.invalidateQueries()
    },
  })
}

/** Historique des reprises (Admin), par pages. La réponse est un tableau nu : fin = page incomplète. */
export function useImports(kind?: ImportKind) {
  return useInfiniteQuery({
    queryKey: importKeys.list(kind),
    queryFn: ({ pageParam }) =>
      api.get<DataImport[]>('/imports', { kind, limit: LIST_PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last, all) => (last.length < LIST_PAGE ? undefined : all.flat().length),
    select: (d) => d.pages.flat(),
  })
}

export const downloadTemplate = (kind: ImportKind, format: 'xlsx' | 'csv') =>
  api.download(`/imports/templates/${kind}`, { format })
