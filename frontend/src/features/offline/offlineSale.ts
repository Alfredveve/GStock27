import type { CreateSale, OfflineSale, PaymentMethod, PriceType, SaleResponse } from '../../api/types'
import { addDecimal, subtractDecimal } from '../../lib/money'
import { type CartLine, unitPrice } from '../pos/cart'
import { type ContainerFlow, lineNet } from '../pos/totals'
import { newUuid } from '../../lib/uuid'

/** Clé de vente : UUID, sert aussi d'`operation_id` si la vente part hors ligne. */
export function newSaleKey(): string {
  return newUuid()
}

/** Hors ligne : jamais de crédit (encours client invérifiable). */
export function canSellOffline(payments: { method: PaymentMethod; amount?: string }[]): boolean {
  return !payments.some((p) => p.method === 'credit')
}

/** Coupure pendant l'envoi d'une vente qui ne peut pas attendre en file : motif affiché. */
export function unqueueableReason(payments: { method: PaymentMethod; amount?: string }[]): string | null {
  return canSellOffline(payments)
    ? null
    : 'Connexion perdue : vente à crédit impossible hors ligne. Réessayez une fois le réseau revenu.'
}

/** Vente hors ligne : la requête en ligne sans clé, avec le prix affiché de chaque ligne. */
export function toOfflineSale(payload: CreateSale, cart: CartLine[], priceType: PriceType): OfflineSale {
  const { idempotency_key: _key, ...rest } = payload
  return {
    ...rest,
    price_type: priceType,
    lines: payload.lines.map((l) => {
      const c = cart.find((x) => x.packagingId === l.packaging_id)
      return { ...l, unit_price: (c && unitPrice(c, priceType)) ?? '0' }
    }),
  }
}

/** Ticket provisoire d'une vente mise en file (numéro définitif à la synchronisation). */
export type ProvisionalSale = SaleResponse & { provisional: true }

export function provisionalReceipt(args: {
  offlineRef: string
  sale: OfflineSale
  cart: CartLine[]
  sellerName: string
  customerName: string | null
  total: string
  discount: string
  deposit: string
  createdAt: string
  /** Emballages partis / rendus estimés par le panier (détail de la consigne). */
  flows?: ContainerFlow[]
}): ProvisionalSale {
  const { sale, cart } = args
  const paid = sale.payments.reduce((s, p) => addDecimal(s, p.amount), '0')
  const due = addDecimal(args.total, args.deposit)
  return {
    provisional: true,
    id: '',
    number: args.offlineRef,
    status: 'completed',
    seller_name: args.sellerName,
    customer_id: sale.customer_id ?? null,
    customer_name: args.customerName,
    cancelled_at: null,
    cancelled_by_name: null,
    cancel_reason: null,
    invoice_id: null,
    invoice_number: null,
    subtotal: addDecimal(args.total, args.discount),
    discount_total: args.discount,
    total: args.total,
    deposit_total: args.deposit,
    paid_total: paid,
    change_due: subtractDecimal(paid, due) ?? '0',
    created_at: args.createdAt,
    lines: cart.map((l, i) => ({
      id: String(i),
      packaging_id: l.packagingId,
      product_name: l.productName,
      packaging_name: l.packagingName,
      quantity: l.quantity,
      unit_price: unitPrice(l, sale.price_type) ?? '0',
      discount: l.discount,
      line_total: lineNet(l, sale.price_type) ?? '0',
      returned_quantity: 0,
    })),
    payments: sale.payments.map((p) => ({ ...p, reference: null })),
    containers: (args.flows ?? [])
      .filter((f) => f.out > 0 || f.returned > 0)
      .map((f) => ({
        container_id: f.containerId,
        quantity_out: f.out,
        quantity_returned: f.returned,
        deposit_amount: f.deposit,
      })),
  }
}

export function isProvisional(s: SaleResponse): s is ProvisionalSale {
  return 'provisional' in s && (s as ProvisionalSale).provisional
}
