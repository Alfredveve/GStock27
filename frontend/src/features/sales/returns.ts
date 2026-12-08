import type { SaleResponse } from '../../api/types'
import { addDecimal, compareDecimal, prorata4, subtractDecimal } from '../../lib/money'
import { parseCount } from '../stock/stock'

export type RefundMethod = 'cash' | 'credit' | 'other'

export const REFUND_LABEL: Record<RefundMethod, string> = {
  cash: 'Espèces (ma caisse)',
  credit: 'Au compte du client',
  other: 'Mobile money / carte / virement (hors caisse)',
}

export interface SaleReturn {
  id: string
  sale_id: string
  number: string
  reason: string
  refund_method: RefundMethod
  refund_total: string
  cost_total: string
  created_at: string
  user_name: string
  sale_number: string
  /** Avoir émis si la vente était facturée. */
  credit_note_id: string | null
  credit_note_number: string | null
  lines: {
    id: string
    sale_line_id: string
    product_name: string
    packaging_name: string
    quantity: number
    restocked: boolean
    refund_amount: string
  }[]
}

export type ReturnDrafts = Record<string, { qty: string; restock: boolean }>

type Line = SaleResponse['lines'][number]

/**
 * Part remboursée pour `q` unités (même règle que le serveur) : le retour qui solde la ligne
 * prend le reliquat exact, sinon prorata arrondi à 4 décimales, borné au reliquat.
 */
export function refundShare(line: Line, alreadyRefunded: string, q: number): string {
  const left = subtractDecimal(line.line_total, alreadyRefunded) ?? '0'
  if (line.returned_quantity + q === line.quantity) return left
  const part = prorata4(line.line_total, q, line.quantity)
  return compareDecimal(part, left) > 0 ? left : part
}

/** Σ remboursé par ligne de vente sur les retours existants. */
export function refundedByLine(returns: SaleReturn[]): Map<string, string> {
  const m = new Map<string, string>()
  for (const r of returns) for (const l of r.lines) m.set(l.sale_line_id, addDecimal(m.get(l.sale_line_id) ?? '0', l.refund_amount))
  return m
}

export type ReturnResult =
  | { ok: true; estimate: string; value: { reason: string; refund_method: RefundMethod; lines: { sale_line_id: string; quantity: number; restock: boolean }[] } }
  | { ok: false; estimate: string; errors: Record<string, string> }

export function returnPayload(
  sale: SaleResponse,
  drafts: ReturnDrafts,
  refunded: Map<string, string>,
  method: RefundMethod,
  reason: string,
): ReturnResult {
  const errors: Record<string, string> = {}
  const lines: { sale_line_id: string; quantity: number; restock: boolean }[] = []
  let estimate = '0'
  for (const l of sale.lines) {
    const d = drafts[l.id]
    if (!d || d.qty.trim() === '') continue
    const q = parseCount(d.qty)
    const remaining = l.quantity - l.returned_quantity
    if (!q) errors[l.id] = 'Entier positif.'
    else if (q > remaining) errors[l.id] = `${remaining} au plus.`
    else {
      lines.push({ sale_line_id: l.id, quantity: q, restock: d.restock })
      estimate = addDecimal(estimate, refundShare(l, refunded.get(l.id) ?? '0', q))
    }
  }
  if (lines.length === 0 && Object.keys(errors).length === 0) errors.lines = 'Indiquez au moins une quantité.'
  if (!reason.trim()) errors.reason = 'Motif requis.'
  if (method === 'credit' && !sale.customer_id) errors.method = 'Vente sans client : pas de remboursement au compte.'
  if (Object.keys(errors).length) return { ok: false, estimate, errors }
  return { ok: true, estimate, value: { reason: reason.trim(), refund_method: method, lines } }
}
