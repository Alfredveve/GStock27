import type { CreatePurchaseInput, NonCreditMethod } from '../../api/queries'
import type { Packaging, Supplier } from '../../api/types'
import { addDecimal, compareDecimal, mulDecimalInt, parseAmountInput, subtractDecimal } from '../../lib/money'
import { parseCount } from '../stock/stock'

export const MAX_LINES = 200
export const MAX_LINE_QTY = 1_000_000
export const MAX_PAYMENTS = 10

export interface PurchaseLineForm {
  key: string
  productName: string
  packagings: Packaging[]
  packagingId: string
  quantity: string
  /** Coût d'un conditionnement. */
  unitCost: string
}

export interface PaymentForm {
  key: string
  method: NonCreditMethod
  amount: string
  reference: string
}

export interface ReturnForm {
  containerId: string
  quantity: string
}

export interface PurchaseForm {
  supplierId: string
  supplierReference: string
  notes: string
  lines: PurchaseLineForm[]
  payments: PaymentForm[]
  returns: ReturnForm[]
}

/** Total exact d'une ligne (null si saisie incomplète ou invalide). */
export function lineTotal(l: Pick<PurchaseLineForm, 'quantity' | 'unitCost'>): string | null {
  const q = parseCount(l.quantity)
  const c = parseAmountInput(l.unitCost)
  if (q == null || c == null) return null
  return mulDecimalInt(c, q)
}

export interface PurchaseTotals {
  total: string
  paid: string
  /** Reste dû = dette fournisseur créée (≥ 0 si valide). */
  due: string
}

export function totals(f: Pick<PurchaseForm, 'lines' | 'payments'>): PurchaseTotals {
  let total = '0'
  for (const l of f.lines) total = addDecimal(total, lineTotal(l) ?? '0')
  let paid = '0'
  for (const p of f.payments) paid = addDecimal(paid, parseAmountInput(p.amount) ?? '0')
  return { total, paid, due: subtractDecimal(total, paid) ?? '0' }
}

/** Espèces sortant de la caisse (paiements `cash`). */
export function cashOutOf(payments: PaymentForm[]): string {
  return payments
    .filter((p) => p.method === 'cash')
    .reduce((s, p) => addDecimal(s, parseAmountInput(p.amount) ?? '0'), '0')
}

export type PurchaseResult =
  | { ok: true; value: Omit<CreatePurchaseInput, 'idempotency_key'>; totals: PurchaseTotals }
  | { ok: false; errors: Record<string, string>; totals: PurchaseTotals }

/** Mêmes règles que le serveur : 1..200 lignes, quantités 1..1 000 000, coûts ≥ 0, Σ paiements ≤ total. */
export function purchasePayload(f: PurchaseForm): PurchaseResult {
  const t = totals(f)
  const errors: Record<string, string> = {}
  if (!f.supplierId) errors.supplier = 'Fournisseur requis.'
  if (f.lines.length === 0) errors.lines = 'Ajoutez au moins un produit.'
  else if (f.lines.length > MAX_LINES) errors.lines = `${MAX_LINES} lignes maximum.`
  const lines: CreatePurchaseInput['lines'] = []
  f.lines.forEach((l, i) => {
    const q = parseCount(l.quantity)
    if (q == null || q === 0 || q > MAX_LINE_QTY) errors[`qty-${i}`] = 'Quantité entière de 1 à 1 000 000.'
    const c = parseAmountInput(l.unitCost)
    if (c == null) errors[`cost-${i}`] = 'Coût requis (≥ 0, 4 décimales max).'
    if (q && c != null) lines.push({ packaging_id: l.packagingId, quantity: q, unit_cost: c })
  })
  if (f.payments.length > MAX_PAYMENTS) errors.payments = `${MAX_PAYMENTS} paiements maximum.`
  const payments: CreatePurchaseInput['payments'] = []
  f.payments.forEach((p, i) => {
    const a = parseAmountInput(p.amount)
    if (a == null || compareDecimal(a, '0') <= 0) {
      errors[`pay-${i}`] = 'Montant positif requis.'
      return
    }
    const reference = p.reference.trim()
    payments.push({ method: p.method, amount: a, ...(reference ? { reference } : {}) })
  })
  if (!errors.payments && compareDecimal(t.paid, t.total) > 0) errors.payments = 'Les paiements dépassent le total.'
  const containers_returned: CreatePurchaseInput['containers_returned'] = []
  f.returns.forEach((r, i) => {
    const q = parseCount(r.quantity)
    if (q == null || q === 0) errors[`ret-${i}`] = 'Quantité entière positive.'
    else containers_returned.push({ container_id: r.containerId, quantity: q })
  })
  if (Object.keys(errors).length) return { ok: false, errors, totals: t }
  const ref = f.supplierReference.trim()
  const notes = f.notes.trim()
  return {
    ok: true,
    totals: t,
    value: {
      supplier_id: f.supplierId,
      ...(ref ? { supplier_reference: ref } : {}),
      ...(notes ? { notes } : {}),
      lines,
      payments,
      containers_returned,
    },
  }
}

// ------------------------------------ Fiche fournisseur ------------------------------------

export interface SupplierForm {
  code: string
  name: string
  phone: string
  address: string
  isActive: boolean
}

export const supplierForm = (s?: Supplier): SupplierForm => ({
  code: s?.code ?? '',
  name: s?.name ?? '',
  phone: s?.phone ?? '',
  address: s?.address ?? '',
  isActive: s?.is_active ?? true,
})

/** Création (`orig` absent) ou correctif minimal ; téléphone/adresse vides = effacés. */
export function supplierPayload(
  f: SupplierForm,
  orig?: Supplier,
): { ok: true; value: Record<string, unknown> } | { ok: false; errors: Record<string, string> } {
  const errors: Record<string, string> = {}
  if (!f.code.trim()) errors.code = 'Code requis'
  if (!f.name.trim()) errors.name = 'Nom requis'
  if (Object.keys(errors).length) return { ok: false, errors }
  const out: Record<string, unknown> = {}
  const text = (key: string, v: string, before: string | null | undefined) => {
    const t = v.trim()
    if (orig ? t !== (before ?? '') : t !== '') out[key] = t
  }
  text('code', f.code, orig?.code)
  text('name', f.name, orig?.name)
  text('phone', f.phone, orig?.phone)
  text('address', f.address, orig?.address)
  if (orig && f.isActive !== orig.is_active) out.is_active = f.isActive
  return { ok: true, value: out }
}
