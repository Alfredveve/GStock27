import { compareDecimal } from '../../lib/money'
import { create } from 'zustand'
import { createJSONStorage, persist } from 'zustand/middleware'
import type { Customer, PriceType, QuoteResponse, UnitPriceType } from '../../api/types'
import { newUuid } from '../../lib/uuid'

export interface CartLine {
  productId: string
  packagingId: string
  productName: string
  packagingName: string
  unitsPerPackage: number
  /** Produit suivi en stock (absent sur les lignes de devis : figées, sans plafond). */
  trackStock?: boolean
  /** Prix catalogue (chaînes décimales) ; `null` = non vendu à ce type de prix. */
  prices: Record<UnitPriceType, string | null>
  quantity: number
  /** Remise en montant sur la ligne (Admin/Superuser), chaîne décimale ; « 0 » = aucune. */
  discount: string
}

/** Prix catalogue courants par conditionnement (instantané ou API). */
export type CatalogPrices = Map<string, Record<UnitPriceType, string | null>>

const samePrice = (a: string | null, b: string | null) =>
  a === null || b === null ? a === b : compareDecimal(a, b) === 0

/**
 * Lignes aux prix du catalogue courant, ou `null` si rien ne change (égalité décimale exacte ;
 * conditionnement absent du catalogue : ligne laissée telle quelle, le serveur tranchera).
 */
export function repriceLines(lines: CartLine[], catalog: CatalogPrices): CartLine[] | null {
  let changed = false
  const next = lines.map((l) => {
    const p = catalog.get(l.packagingId)
    if (!p || (samePrice(p.retail, l.prices.retail) && samePrice(p.wholesale, l.prices.wholesale))) return l
    changed = true
    return { ...l, prices: { retail: p.retail, wholesale: p.wholesale } }
  })
  return changed ? next : null
}

/**
 * Type de prix réellement appliqué à une ligne : en mode mixte, l'unité de base (facteur 1) se vend
 * au détail et les autres conditionnements en gros.
 */
export function priceTypeOf(unitsPerPackage: number, priceType: PriceType): 'retail' | 'wholesale' {
  if (priceType !== 'mixed') return priceType
  return unitsPerPackage === 1 ? 'retail' : 'wholesale'
}

export const PRICE_TYPE_LABEL: Record<PriceType, string> = {
  retail: 'détail',
  wholesale: 'gros',
  mixed: 'mixte',
}

/** Prix unitaire au type de prix courant (`null` si indisponible : vente bloquée). */
export function unitPrice(line: CartLine, priceType: PriceType): string | null {
  return line.prices[priceTypeOf(line.unitsPerPackage, priceType)]
}

/** Devis en cours de transformation : lignes, prix et remises figés. */
export interface CartQuote {
  id: string
  number: string
  /** Client imposé par le devis (non modifiable). */
  customerLocked: boolean
}

interface CartState {
  depotId: string | null
  quote: CartQuote | null
  priceType: PriceType
  lines: CartLine[]
  customer: Pick<Customer, 'id' | 'code' | 'name' | 'balance' | 'credit_limit'> | null
  /** Vides rendus par emballage. */
  returned: Record<string, number>
  /**
   * Clé d'idempotence de la vente en cours : conservée tant que la vente n'est pas confirmée,
   * pour qu'un nouvel essai après coupure réseau ne crée pas de doublon.
   */
  idempotencyKey: string
  ensureDepot: (depotId: string) => void
  add: (line: Omit<CartLine, 'quantity' | 'discount'>, quantity?: number) => void
  setDiscount: (packagingId: string, discount: string) => void
  setQuantity: (packagingId: string, quantity: number) => void
  remove: (packagingId: string) => void
  setPriceType: (t: PriceType) => void
  setCustomer: (c: CartState['customer']) => void
  setReturned: (containerId: string, quantity: number) => void
  /** Le contenu a changé : la vente devient une nouvelle requête. */
  renewKey: () => void
  /** Charge un devis (remplace le panier) ; seuls client (si libre), vides et paiements restent modifiables. */
  loadQuote: (depotId: string, q: QuoteResponse, customer: CartState['customer']) => void
  clear: () => void
  /** Aligne les prix des lignes sur le catalogue courant (sans effet sur un devis, prix figés). */
  reprice: (catalog: CatalogPrices) => void
}

// UUID : sert aussi d'`operation_id` si la vente part dans la file hors ligne.
const newKey = () => newUuid()
const MAX_QTY = 100_000

export const useCart = create<CartState>()(
  persist(
    (set) => ({
      depotId: null,
      quote: null,
      priceType: 'retail',
      lines: [],
      customer: null,
      returned: {},
      idempotencyKey: newKey(),
      ensureDepot: (depotId) =>
        set((s) =>
          s.depotId === depotId
            ? s
            : { depotId, quote: null, lines: [], customer: null, returned: {}, idempotencyKey: newKey() },
        ),
      add: (line, quantity = 1) =>
        set((s) => {
          if (s.quote) return s
          // Règle de prix : pas de prix au type courant (ex. carton en Détail) = pas de vente.
          if (line.prices[priceTypeOf(line.unitsPerPackage, s.priceType)] === null) return s
          const existing = s.lines.find((l) => l.packagingId === line.packagingId)
          const lines = existing
            ? s.lines.map((l) =>
                l.packagingId === line.packagingId
                  ? { ...l, quantity: Math.min(MAX_QTY, l.quantity + quantity) }
                  : l,
              )
            : [...s.lines, { ...line, quantity, discount: '0' }]
          return { lines, idempotencyKey: newKey() }
        }),
      setDiscount: (packagingId, discount) =>
        set((s) => s.quote ? s : ({
          lines: s.lines.map((l) => (l.packagingId === packagingId ? { ...l, discount } : l)),
          idempotencyKey: newKey(),
        })),
      setQuantity: (packagingId, quantity) =>
        set((s) => s.quote ? s : ({
          lines:
            quantity <= 0
              ? s.lines.filter((l) => l.packagingId !== packagingId)
              : s.lines.map((l) =>
                  l.packagingId === packagingId
                    ? { ...l, quantity: Math.min(MAX_QTY, Math.floor(quantity)) }
                    : l,
                ),
          idempotencyKey: newKey(),
        })),
      remove: (packagingId) =>
        set((s) => s.quote ? s : ({
          lines: s.lines.filter((l) => l.packagingId !== packagingId),
          idempotencyKey: newKey(),
        })),
      setPriceType: (priceType) =>
        set((s) => {
          if (s.quote || s.priceType === priceType) return s
          // Changer de type ne doit pas laisser de ligne sans prix : vider le panier d'abord.
          if (s.lines.some((l) => l.prices[priceTypeOf(l.unitsPerPackage, priceType)] === null)) return s
          return { priceType, idempotencyKey: newKey() }
        }),
      setCustomer: (customer) =>
        set((s) => (s.quote?.customerLocked ? s : { customer, idempotencyKey: newKey() })),
      setReturned: (containerId, quantity) =>
        set((s) => {
          const returned = { ...s.returned }
          if (quantity > 0) returned[containerId] = Math.min(MAX_QTY, Math.floor(quantity))
          else delete returned[containerId]
          return { returned, idempotencyKey: newKey() }
        }),
      renewKey: () => set({ idempotencyKey: newKey() }),
      reprice: (catalog) =>
        set((s) => {
          if (s.quote) return s
          const lines = repriceLines(s.lines, catalog)
          return lines ? { lines, idempotencyKey: newKey() } : s
        }),
      loadQuote: (depotId, q, customer) =>
        set({
          depotId,
          quote: { id: q.id, number: q.number, customerLocked: q.customer_id !== null },
          priceType: q.price_type,
          // Prix du devis sur les deux types : la ligne garde son prix quel que soit le type.
          lines: q.lines.map((l) => ({
            productId: l.product_id,
            packagingId: l.packaging_id,
            productName: l.product_name,
            packagingName: l.packaging_name,
            unitsPerPackage: l.units_per_package,
            prices: { retail: l.unit_price, wholesale: l.unit_price },
            quantity: l.quantity,
            discount: l.discount,
          })),
          customer,
          returned: {},
          idempotencyKey: newKey(),
        }),
      clear: () =>
        set({ quote: null, lines: [], customer: null, returned: {}, idempotencyKey: newKey() }),
    }),
    {
      name: 'gstock27-cart',
      version: 4,
      storage: createJSONStorage(() => localStorage),
      // Ancien format de panier : on repart d'un panier vide.
      migrate: () => ({ quote: null, lines: [], returned: {}, customer: null }) as unknown as CartState,
    },
  ),
)
