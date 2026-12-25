import type { ReplenishmentItem } from '../../api/types'

export interface ReplenishmentLine {
  /** Jours avant rupture au rythme moyen de la fenêtre ; `null` sans vente ; 0 si déjà en rupture. */
  daysLeft: number | null
  /** Quantité à commander pour couvrir l'horizon, unité de base (0 si le stock suffit). */
  toOrder: number
}

/**
 * Calcul affiché, à partir des sommes exactes du serveur : moyenne = vendu / fenêtre.
 * Couverture : stock × fenêtre / vendu. À commander : vendu × horizon / fenêtre − stock, arrondi
 * au supérieur. Mêmes seuils que `needs_reorder` (stock × fenêtre < vendu × horizon).
 */
export function replenishmentLine(
  item: Pick<ReplenishmentItem, 'current_base' | 'sold_base'>,
  windowDays: number,
  horizonDays: number,
): ReplenishmentLine {
  const { current_base: current, sold_base: sold } = item
  if (sold <= 0) return { daysLeft: null, toOrder: 0 }
  const daysLeft = current <= 0 ? 0 : Math.floor((current * windowDays) / sold)
  const needed = sold * horizonDays - current * windowDays
  const toOrder = needed > 0 ? Math.ceil(needed / windowDays) : 0
  return { daysLeft, toOrder }
}
