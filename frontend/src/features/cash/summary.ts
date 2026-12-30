import type { CashMovementType, CashTotal } from '../../api/types'
import { compareDecimal, mulDecimalInt, addDecimal } from '../../lib/money'

export const MOVEMENT_LABEL: Record<CashMovementType, string> = {
  opening_float: 'Fonds de caisse',
  sale: 'Ventes (espèces nettes)',
  customer_payment: 'Règlements clients',
  cash_in: 'Apports',
  refund: 'Remboursements de ventes',
  deposit_refund: 'Remboursements de consigne',
  supplier_payment: 'Paiements fournisseurs',
  commission_payout: 'Commissions vendeurs',
  cash_out: 'Retraits',
}

const ORDER = Object.keys(MOVEMENT_LABEL) as CashMovementType[]

export interface SummaryRow {
  type: CashMovementType
  count: number
  total: string
}

/** Totaux serveur par type de mouvement, dans un ordre fixe (entrées puis sorties). */
export function orderTotals(totals: CashTotal[]): SummaryRow[] {
  const byType = new Map(totals.map((t) => [t.movement_type, t]))
  return ORDER.flatMap((type) => {
    const t = byType.get(type)
    return t ? [{ type, count: t.count, total: t.total }] : []
  })
}

/** Total du billetage (coupure × nombre), exact. */
export function countTotal(counts: Record<string, number>): string {
  return Object.entries(counts).reduce(
    (acc, [denom, n]) => (n > 0 ? addDecimal(acc, mulDecimalInt(denom, n)) : acc),
    '0',
  )
}

export type DifferenceKind = 'balanced' | 'surplus' | 'shortage'

export function differenceKind(difference: string): DifferenceKind {
  const c = compareDecimal(difference, '0')
  return c === 0 ? 'balanced' : c > 0 ? 'surplus' : 'shortage'
}
