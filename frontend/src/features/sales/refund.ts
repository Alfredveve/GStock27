import type { SaleResponse } from '../../api/types'
import { addDecimal, subtractDecimal } from '../../lib/money'

/**
 * Effets financiers d'une annulation (indicatifs, le serveur fait foi) :
 * espèces rendues = espèces encaissées − monnaie (consigne comprise), crédit = dette annulée.
 */
export function cancellationEffects(sale: SaleResponse): { cash: string; credit: string; other: string } {
  let cash = '0'
  let credit = '0'
  let other = '0'
  for (const p of sale.payments) {
    if (p.method === 'cash') cash = addDecimal(cash, p.amount)
    else if (p.method === 'credit') credit = addDecimal(credit, p.amount)
    else other = addDecimal(other, p.amount)
  }
  return { cash: subtractDecimal(cash, sale.change_due) ?? '0', credit, other }
}
