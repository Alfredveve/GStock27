import type { CreatePurchaseOrderInput, PurchaseOrderFilter, ReceivePurchaseOrderInput } from '../../api/queries'
import type { PurchaseOrderDetail, PurchaseOrderStatus } from '../../api/types'
import { addDecimal, parseAmountInput } from '../../lib/money'
import { parseCount } from '../stock/stock'
import {
  lineTotal,
  MAX_LINE_QTY,
  MAX_LINES,
  purchasePayload,
  type PaymentForm,
  type PurchaseLineForm,
  type PurchaseTotals,
  type ReturnForm,
} from './purchase'

export const ORDER_STATUS_LABEL: Record<PurchaseOrderStatus, string> = {
  open: 'Ouverte',
  partially_received: 'Partiellement reçue',
  received: 'Reçue',
  closed: 'Soldée',
  cancelled: 'Annulée',
}

export const isPending = (s: PurchaseOrderStatus) => s === 'open' || s === 'partially_received'

export const ORDER_FILTERS: { id: PurchaseOrderFilter; label: string }[] = [
  { id: 'pending', label: 'En cours' },
  { id: 'received', label: 'Reçues' },
  { id: 'closed', label: 'Soldées' },
  { id: 'cancelled', label: 'Annulées' },
  { id: 'all', label: 'Toutes' },
]

/** Date ISO AAAA-MM-JJ → JJ/MM/AAAA. */
export const day = (d: string) => d.split('-').reverse().join('/')

// ------------------------------------ Création ------------------------------------

export interface OrderForm {
  supplierId: string
  /** AAAA-MM-JJ ou vide. */
  expectedDate: string
  notes: string
  lines: PurchaseLineForm[]
}

export type OrderResult =
  | { ok: true; value: Omit<CreatePurchaseOrderInput, 'idempotency_key'>; total: string }
  | { ok: false; errors: Record<string, string>; total: string }

/** Mêmes règles que le serveur : 1..200 lignes, une par conditionnement, quantités 1..1 000 000, coûts ≥ 0. */
export function orderPayload(f: OrderForm): OrderResult {
  let total = '0'
  for (const l of f.lines) total = addDecimal(total, lineTotal(l) ?? '0')
  const errors: Record<string, string> = {}
  if (!f.supplierId) errors.supplier = 'Fournisseur requis.'
  if (f.lines.length === 0) errors.lines = 'Ajoutez au moins un produit.'
  else if (f.lines.length > MAX_LINES) errors.lines = `${MAX_LINES} lignes maximum.`
  const seen = new Set<string>()
  const lines: CreatePurchaseOrderInput['lines'] = []
  f.lines.forEach((l, i) => {
    if (seen.has(l.packagingId)) errors[`dup-${i}`] = 'Conditionnement déjà commandé sur une autre ligne.'
    seen.add(l.packagingId)
    const q = parseCount(l.quantity)
    if (q == null || q === 0 || q > MAX_LINE_QTY) errors[`qty-${i}`] = 'Quantité entière de 1 à 1 000 000.'
    const c = parseAmountInput(l.unitCost)
    if (c == null) errors[`cost-${i}`] = 'Coût requis (≥ 0, 4 décimales max).'
    if (q && c != null) lines.push({ packaging_id: l.packagingId, quantity: q, unit_cost: c })
  })
  if (Object.keys(errors).length) return { ok: false, errors, total }
  const notes = f.notes.trim()
  return {
    ok: true,
    total,
    value: {
      supplier_id: f.supplierId,
      ...(f.expectedDate ? { expected_date: f.expectedDate } : {}),
      ...(notes ? { notes } : {}),
      lines,
    },
  }
}

// ------------------------------------ Réception ------------------------------------

export interface ReceiptLineForm {
  orderLineId: string
  label: string
  remaining: number
  /** Vide ou 0 = ligne non reçue cette fois. */
  quantity: string
  /** Coût réel d'un conditionnement (prérempli au coût de commande). */
  unitCost: string
}

export interface ReceiptForm {
  supplierReference: string
  notes: string
  lines: ReceiptLineForm[]
  payments: PaymentForm[]
  returns: ReturnForm[]
}

/** Lignes avec reliquat, préremplies au reste à livrer et au coût prévu. */
export function receiptForm(o: Pick<PurchaseOrderDetail, 'lines'>): ReceiptForm {
  return {
    supplierReference: '',
    notes: '',
    payments: [],
    returns: [],
    lines: o.lines
      .filter((l) => l.remaining_quantity > 0)
      .map((l) => ({
        orderLineId: l.id,
        label: `${l.product_name} · ${l.packaging_name}`,
        remaining: l.remaining_quantity,
        quantity: String(l.remaining_quantity),
        unitCost: l.unit_cost,
      })),
  }
}

export type ReceiptResult =
  | { ok: true; value: Omit<ReceivePurchaseOrderInput, 'idempotency_key'>; totals: PurchaseTotals }
  | { ok: false; errors: Record<string, string>; totals: PurchaseTotals }

/**
 * Lignes vides ou à 0 ignorées, quantités ≤ reste à livrer ; coûts, paiements et vides suivent
 * les règles d'un achat (`purchasePayload`, sur les seules lignes reçues).
 */
export function receiptPayload(f: ReceiptForm, supplierId: string): ReceiptResult {
  const errors: Record<string, string> = {}
  const kept: { index: number; line: ReceiptLineForm }[] = []
  f.lines.forEach((line, index) => {
    const q = parseCount(line.quantity)
    if (q === 0 || q === null) return
    if (q === undefined) errors[`qty-${index}`] = 'Quantité entière positive.'
    else if (q > line.remaining) errors[`qty-${index}`] = `Au plus ${line.remaining} (reste à livrer).`
    kept.push({ index, line })
  })
  const r = purchasePayload({
    supplierId,
    supplierReference: f.supplierReference,
    notes: f.notes,
    payments: f.payments,
    returns: f.returns,
    lines: kept.map(({ line }) => ({
      key: line.orderLineId,
      productName: line.label,
      packagings: [],
      packagingId: line.orderLineId,
      quantity: line.quantity,
      unitCost: line.unitCost,
    })),
  })
  if (!r.ok) {
    for (const [k, v] of Object.entries(r.errors)) {
      const m = /^(qty|cost)-(\d+)$/.exec(k)
      if (k === 'lines') errors.lines = 'Saisissez au moins une quantité reçue.'
      else if (m) errors[`${m[1]}-${kept[Number(m[2])].index}`] ??= v
      else errors[k] = v
    }
  }
  if (!r.ok || Object.keys(errors).length) return { ok: false, errors, totals: r.totals }
  const { lines, supplier_id: _, ...rest } = r.value
  return {
    ok: true,
    totals: r.totals,
    value: {
      ...rest,
      lines: lines.map((l) => ({ order_line_id: l.packaging_id, quantity: l.quantity, unit_cost: l.unit_cost })),
    },
  }
}
