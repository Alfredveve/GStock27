import { compareDecimal, parseAmountInput } from '../../lib/money'

export const EVENT_LABEL: Record<'sale' | 'cancel' | 'return', string> = {
  sale: 'Vente',
  cancel: 'Annulation',
  return: 'Retour',
}

const pad = (n: number) => String(n).padStart(2, '0')

/** Mois précédant `d` au format AAAA-MM (mois par défaut des versements). */
export function previousMonth(d: Date): string {
  const p = new Date(d.getFullYear(), d.getMonth() - 1, 1)
  return `${p.getFullYear()}-${pad(p.getMonth() + 1)}`
}

/** Mois courant de `d` au format AAAA-MM. */
export function currentMonth(d: Date): string {
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}`
}

/** « novembre 2026 ». */
export function monthLabel(month: string): string {
  const [y, m] = month.split('-').map(Number)
  return new Date(y, m - 1, 1).toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' })
}

export type RatePayload = { rate: string; effective_from?: string } | { error: string }

/** Taux (% de la marge) 0 à 100, 4 décimales au plus ; date d'effet facultative. */
export function ratePayload(rate: string, effectiveFrom: string): RatePayload {
  const r = parseAmountInput(rate, 4) // pourcentage, pas un montant de la devise
  if (r === null || compareDecimal(r, '100') > 0) {
    return { error: 'Taux entre 0 et 100 %, 4 décimales au plus.' }
  }
  return effectiveFrom ? { rate: r, effective_from: effectiveFrom } : { rate: r }
}
