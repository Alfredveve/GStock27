import { create } from 'zustand'
import { createJSONStorage, persist } from 'zustand/middleware'
import type { Customer, PriceType } from '../../api/types'

export interface CartLine {
  productId: string
  packagingId: string
  productName: string
  packagingName: string
  unitsPerPackage: number
  /** Prix catalogue (chaînes décimales) ; `null` = non vendu à ce type de prix. */
  prices: Record<PriceType, string | null>
  quantity: number
  /** Remise en montant sur la ligne (Admin/Superuser), chaîne décimale ; « 0 » = aucune. */
  discount: string
}

/** Prix unitaire au type de prix courant (`null` si indisponible : vente bloquée). */
export function unitPrice(line: CartLine, priceType: PriceType): string | null {
  return line.prices[priceType]
}

interface CartState {
  depotId: string | null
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
  clear: () => void
}

const newKey = () => `pos-${crypto.randomUUID()}`
const MAX_QTY = 100_000

export const useCart = create<CartState>()(
  persist(
    (set) => ({
      depotId: null,
      priceType: 'retail',
      lines: [],
      customer: null,
      returned: {},
      idempotencyKey: newKey(),
      ensureDepot: (depotId) =>
        set((s) =>
          s.depotId === depotId
            ? s
            : { depotId, lines: [], customer: null, returned: {}, idempotencyKey: newKey() },
        ),
      add: (line, quantity = 1) =>
        set((s) => {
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
        set((s) => ({
          lines: s.lines.map((l) => (l.packagingId === packagingId ? { ...l, discount } : l)),
          idempotencyKey: newKey(),
        })),
      setQuantity: (packagingId, quantity) =>
        set((s) => ({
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
        set((s) => ({
          lines: s.lines.filter((l) => l.packagingId !== packagingId),
          idempotencyKey: newKey(),
        })),
      setPriceType: (priceType) => set({ priceType, idempotencyKey: newKey() }),
      setCustomer: (customer) => set({ customer, idempotencyKey: newKey() }),
      setReturned: (containerId, quantity) =>
        set((s) => {
          const returned = { ...s.returned }
          if (quantity > 0) returned[containerId] = Math.min(MAX_QTY, Math.floor(quantity))
          else delete returned[containerId]
          return { returned, idempotencyKey: newKey() }
        }),
      renewKey: () => set({ idempotencyKey: newKey() }),
      clear: () =>
        set({ lines: [], customer: null, returned: {}, idempotencyKey: newKey() }),
    }),
    {
      name: 'gstock27-cart',
      version: 3,
      storage: createJSONStorage(() => localStorage),
      // Ancien format de panier : on repart d'un panier vide.
      migrate: () => ({ lines: [], returned: {}, customer: null }) as unknown as CartState,
    },
  ),
)
