import type { CreateQuoteInput } from '../../api/queries'
import type { PriceType, Quote } from '../../api/types'
import type { CartLine } from '../pos/cart'
import { isZero } from '../pos/totals'

/** Date locale AAAA-MM-JJ décalée de `days` jours. */
export function localDate(days = 0, now = new Date()): string {
  const d = new Date(now)
  d.setDate(d.getDate() + days)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`
}

/** Validité par défaut : 30 jours. Le serveur accepte d'aujourd'hui à +366 jours. */
export const DEFAULT_VALIDITY_DAYS = 30

export type QuoteState = 'open' | 'expired' | 'converted' | 'cancelled'

export function quoteState(q: Pick<Quote, 'status' | 'expired'>): QuoteState {
  return q.status === 'open' && q.expired ? 'expired' : q.status
}

export const STATE_LABEL: Record<QuoteState, string> = {
  open: 'Ouvert',
  expired: 'Expiré',
  converted: 'Transformé en vente',
  cancelled: 'Annulé',
}

/** Corps de création depuis le panier ; erreurs par champ sinon. */
export function quotePayload(
  cart: { lines: CartLine[]; priceType: PriceType; customerId?: string; idempotencyKey: string },
  validUntil: string,
  notes: string,
  today = localDate(),
): { ok: true; value: CreateQuoteInput } | { ok: false; errors: Record<string, string> } {
  const errors: Record<string, string> = {}
  if (cart.lines.length === 0) errors.lines = 'Panier vide.'
  if (!/^\d{4}-\d{2}-\d{2}$/.test(validUntil)) errors.valid_until = 'Date requise.'
  else if (validUntil < today) errors.valid_until = "Pas avant aujourd'hui."
  else if (validUntil > localDate(366, new Date(`${today}T12:00:00`))) errors.valid_until = '366 jours au plus.'
  if (Object.keys(errors).length) return { ok: false, errors }
  const n = notes.trim()
  return {
    ok: true,
    value: {
      idempotency_key: cart.idempotencyKey,
      price_type: cart.priceType,
      ...(cart.customerId ? { customer_id: cart.customerId } : {}),
      valid_until: validUntil,
      lines: cart.lines.map((l) => ({
        packaging_id: l.packagingId,
        quantity: l.quantity,
        ...(isZero(l.discount) ? {} : { discount: l.discount }),
      })),
      ...(n ? { notes: n } : {}),
    },
  }
}
