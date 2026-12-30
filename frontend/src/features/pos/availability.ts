import type { CartLine } from './cart'

/** Ligne du panier vue par le calcul de disponibilité. */
export type AvailabilityLine = Pick<CartLine, 'productId' | 'packagingId' | 'quantity' | 'unitsPerPackage'>

/**
 * Stock vendable : le seuil est une réserve (les ventes ne le franchissent pas, Admin compris).
 * Sans seuil, tout le stock est vendable. Négatif compris (ventes hors ligne).
 */
export function sellableStock(quantityBase: number, minQuantityBase: number | null): number {
  return quantityBase - (minQuantityBase ?? 0)
}

/**
 * Unités de base engagées par produit dans le panier : Σ quantité × facteur, tous conditionnements
 * confondus (ex. 2 cartons de 12 + 3 bouteilles = 27).
 */
export function engagedUnits(lines: AvailabilityLine[]): Map<string, number> {
  const out = new Map<string, number>()
  for (const l of lines) {
    out.set(l.productId, (out.get(l.productId) ?? 0) + l.quantity * l.unitsPerPackage)
  }
  return out
}

/**
 * Nombre maximal de conditionnements `target` ajoutables sans dépasser le stock du produit,
 * compte tenu des autres lignes du même produit. `null` = pas de plafond (stock non suivi).
 * Stock inconnu ou nul = 0.
 */
export function packagingCap(
  lines: AvailabilityLine[],
  stock: Map<string, number> | undefined,
  target: AvailabilityLine,
  trackStock: boolean,
): number | null {
  if (!trackStock) return null
  const available = stock?.get(target.productId) ?? 0
  const engaged = engagedUnits(lines).get(target.productId) ?? 0
  const ownLine = lines.find((l) => l.packagingId === target.packagingId)
  const ownUnits = ownLine ? ownLine.quantity * ownLine.unitsPerPackage : 0
  const othersUnits = engaged - ownUnits
  const free = available - othersUnits
  if (free <= 0 || target.unitsPerPackage <= 0) return 0
  return Math.floor(free / target.unitsPerPackage)
}
