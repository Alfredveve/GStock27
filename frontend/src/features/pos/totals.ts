import type { CompositionItem, Container, PaymentMethod, PriceType } from '../../api/types'
import { addDecimal, compareDecimal, isValidAmount, mulDecimalInt, parseAmountInput, subtractDecimal } from '../../lib/money'
import { type CartLine, unitPrice } from './cart'

export interface ContainerFlow {
  containerId: string
  code: string
  name: string
  depositPrice: string
  /** Emballages partis avec la marchandise. */
  out: number
  returned: number
  /** Consigne estimée (vente anonyme) = (partis − rendus) × prix. */
  deposit: string
}

/** Montant brut d'une ligne (prix × quantité) ; `null` sans prix au type courant. */
export function lineGross(line: CartLine, priceType: PriceType): string | null {
  const p = unitPrice(line, priceType)
  return p === null ? null : mulDecimalInt(p, line.quantity)
}

/** Remise valide : montant ≥ 0, 4 décimales max, ≤ brut de la ligne (règle serveur). */
export function discountValid(line: CartLine, priceType: PriceType): boolean {
  const gross = lineGross(line, priceType)
  return gross !== null && isValidAmount(line.discount) && compareDecimal(line.discount, gross) <= 0
}

/** Net d'une ligne (brut − remise) ; `null` si prix absent ou remise invalide. */
export function lineNet(line: CartLine, priceType: PriceType): string | null {
  const gross = lineGross(line, priceType)
  if (gross === null || !discountValid(line, priceType)) return null
  return subtractDecimal(gross, line.discount)
}

/** Total net du panier ; `null` si une ligne est invalide (prix absent, remise > brut). */
export function cartTotal(lines: CartLine[], priceType: PriceType): string | null {
  let acc = '0'
  for (const l of lines) {
    const net = lineNet(l, priceType)
    if (net === null) return null
    acc = addDecimal(acc, net)
  }
  return acc
}

export function discountTotal(lines: CartLine[]): string {
  return lines.reduce((acc, l) => (isValidAmount(l.discount) ? addDecimal(acc, l.discount) : acc), '0')
}

export interface PaymentEntry {
  method: PaymentMethod
  /** Saisie normalisée (chaîne décimale) ou `null` si invalide. */
  amount: string | null
}

export type SettleResult =
  | { ok: true; paid: string; change: string; credit: string; remaining: '0' }
  | { ok: false; reason: 'invalid' | 'insufficient' | 'credit_without_customer' | 'non_cash_over_due'; paid: string; remaining: string }

/**
 * Lignes de paiement saisies → paiements envoyés. Une ligne vide ou à 0 n'est pas un
 * paiement : elle est ignorée (le serveur refuse les montants nuls). Une saisie illisible
 * reste `null` pour être signalée par `settle`.
 */
export function paymentEntries(rows: { method: PaymentMethod; input: string }[]): PaymentEntry[] {
  return rows.flatMap((r) => {
    if (r.input.trim() === '') return []
    const amount = parseAmountInput(r.input)
    return amount !== null && isZero(amount) ? [] : [{ method: r.method, amount }]
  })
}

/**
 * Même contrôle que le serveur (`sale_service::settle`) : Σ paiements ≥ dû, monnaie rendue
 * uniquement sur la part espèces, crédit réservé à un client identifié.
 */
export function settle(due: string, payments: PaymentEntry[], hasCustomer: boolean): SettleResult {
  let paid = '0'
  let cash = '0'
  let credit = '0'
  let nonCash = '0'
  let invalid = false
  for (const p of payments) {
    if (p.amount === null || compareDecimal(p.amount, '0') <= 0) {
      invalid = true
      continue
    }
    paid = addDecimal(paid, p.amount)
    if (p.method === 'cash') cash = addDecimal(cash, p.amount)
    else nonCash = addDecimal(nonCash, p.amount)
    if (p.method === 'credit') credit = addDecimal(credit, p.amount)
  }
  const diff = subtractDecimal(paid, due) ?? '0'
  const remaining = compareDecimal(diff, '0') < 0 ? (subtractDecimal(due, paid) ?? '0') : '0'
  if (invalid) return { ok: false, reason: 'invalid', paid, remaining }
  if (compareDecimal(credit, '0') > 0 && !hasCustomer) {
    return { ok: false, reason: 'credit_without_customer', paid, remaining }
  }
  if (compareDecimal(diff, '0') < 0) return { ok: false, reason: 'insufficient', paid, remaining }
  // Hors espèces = au plus le reste dû après les espèces. Sinon le trop-perçu serait une erreur de
  // saisie (ex. 2 000 000 espèces + 2 000 000 mobile money), pas de la monnaie. Une monnaie rendue
  // ne peut donc venir que de la part espèces (contrôle serveur `change_not_cash` équivalent).
  const afterCash = subtractDecimal(due, cash)
  const openForNonCash = afterCash !== null && compareDecimal(afterCash, '0') > 0 ? afterCash : '0'
  if (compareDecimal(nonCash, openForNonCash) > 0) return { ok: false, reason: 'non_cash_over_due', paid, remaining }
  return { ok: true, paid, change: diff, credit, remaining: '0' }
}

/**
 * Emballages du panier (même éclatement que le serveur : quantité × composition) et consigne
 * estimée. Le serveur reste l'autorité : la vente renvoie la consigne réellement facturée.
 */
export function containerFlows(
  lines: CartLine[],
  compositions: CompositionItem[],
  containers: Container[],
  returned: Record<string, number>,
  anonymous: boolean,
): ContainerFlow[] {
  const qtyByPackaging = new Map(lines.map((l) => [l.packagingId, l.quantity]))
  const out = new Map<string, number>()
  for (const c of compositions) {
    const q = qtyByPackaging.get(c.packaging_id)
    if (q) out.set(c.container_id, (out.get(c.container_id) ?? 0) + q * c.quantity)
  }
  const byId = new Map(containers.map((c) => [c.id, c]))
  const ids = new Set([...out.keys(), ...Object.keys(returned)])
  return [...ids]
    .flatMap((id) => {
      const c = byId.get(id)
      if (!c) return []
      const o = out.get(id) ?? 0
      const r = returned[id] ?? 0
      const charged = anonymous ? Math.max(0, o - r) : 0
      return [
        {
          containerId: id,
          code: c.code,
          name: c.name,
          depositPrice: c.deposit_price,
          out: o,
          returned: r,
          deposit: mulDecimalInt(c.deposit_price, charged),
        },
      ]
    })
    .sort((a, b) => a.code.localeCompare(b.code))
}

export function depositTotal(flows: ContainerFlow[]): string {
  return flows.reduce((acc, f) => addDecimal(acc, f.deposit), '0')
}

/** Vente anonyme : on ne peut rendre plus de vides que d'emballages partis (règle serveur). */
export function returnedExceedsOut(flows: ContainerFlow[], anonymous: boolean): boolean {
  return anonymous && flows.some((f) => f.returned > f.out)
}

export function isZero(v: string): boolean {
  return compareDecimal(v, '0') === 0
}
