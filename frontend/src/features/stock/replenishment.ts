import type { ReplenishmentItem, ReplenishmentPackaging, StockBalance } from '../../api/types'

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

/**
 * Décompose une quantité en unités de base en conditionnements du produit, du plus grand au plus
 * petit (entiers exacts). Le reste part en unité de base. Signe conservé (stock négatif).
 */
export function expandUnits(
  units: number,
  packagings: ReplenishmentPackaging[],
): Pick<StockBalance, 'name' | 'quantity'>[] {
  const sign = units < 0 ? -1 : 1
  let rest = Math.abs(units)
  const sorted = [...packagings].sort((a, b) => b.units_per_package - a.units_per_package)
  const parts: Pick<StockBalance, 'name' | 'quantity'>[] = []
  for (const pk of sorted.filter((k) => !k.is_base && k.units_per_package > 1)) {
    const count = Math.floor(rest / pk.units_per_package)
    rest -= count * pk.units_per_package
    parts.push({ name: pk.name, quantity: count === 0 ? 0 : sign * count })
  }
  const base = sorted.find((k) => k.is_base)
  parts.push({ name: base?.name ?? 'unité', quantity: rest === 0 ? 0 : sign * rest })
  return parts
}

/** Quantité à commander arrondie au conditionnement le plus grand (0 si rien à commander). */
export function roundedOrder(toOrder: number, packagings: ReplenishmentPackaging[]): number {
  if (toOrder <= 0) return 0
  const largest = Math.max(1, ...packagings.filter((k) => !k.is_base).map((k) => k.units_per_package))
  return Math.ceil(toOrder / largest) * largest
}
