import type { CashMovement, CashMovementType } from '../../api/types'
import { addDecimal, compareDecimal, mulDecimalInt } from '../../lib/money'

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

/** Totaux exacts par type de mouvement (ordre fixe : entrées puis sorties). */
export function summarize(movements: CashMovement[]): SummaryRow[] {
  const acc = new Map<CashMovementType, SummaryRow>()
  for (const m of movements) {
    const row = acc.get(m.movement_type) ?? { type: m.movement_type, count: 0, total: '0' }
    acc.set(m.movement_type, { ...row, count: row.count + 1, total: addDecimal(row.total, m.amount) })
  }
  return ORDER.flatMap((t) => acc.get(t) ?? [])
}

/** Coupures FCFA (billets puis pièces). */
export const DENOMINATIONS = [
  '10000', '5000', '2000', '1000', '500', '250', '200', '100', '50', '25', '10', '5',
] as const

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
