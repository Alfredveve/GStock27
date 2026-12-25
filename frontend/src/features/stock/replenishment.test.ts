import { describe, expect, it } from 'vitest'
import { expandUnits, replenishmentLine, roundedOrder } from './replenishment'

// Fenêtre de 90 jours, horizon de 30 jours.
describe('replenishmentLine', () => {
  it('sans vente : ni couverture ni commande', () => {
    expect(replenishmentLine({ current_base: 10, sold_base: 0 }, 90, 30)).toEqual({ daysLeft: null, toOrder: 0 })
  })

  it('stock couvrant l’horizon : rien à commander', () => {
    // 90 vendus en 90 j = 1/j ; 60 en stock = 60 j de couverture ≥ 30.
    expect(replenishmentLine({ current_base: 60, sold_base: 90 }, 90, 30)).toEqual({ daysLeft: 60, toOrder: 0 })
  })

  it('stock insuffisant : quantité pour couvrir l’horizon, arrondie au supérieur', () => {
    // 1/j sur 30 j = 30 nécessaires ; 10 en stock ⇒ 20 à commander.
    expect(replenishmentLine({ current_base: 10, sold_base: 90 }, 90, 30)).toEqual({ daysLeft: 10, toOrder: 20 })
    // 2/j : 60 nécessaires, 13 en stock ⇒ 47 ; 47 exact.
    expect(replenishmentLine({ current_base: 13, sold_base: 180 }, 90, 30)).toEqual({ daysLeft: 6, toOrder: 47 })
  })

  it('stock nul ou négatif : rupture, commande complète', () => {
    expect(replenishmentLine({ current_base: 0, sold_base: 90 }, 90, 30)).toEqual({ daysLeft: 0, toOrder: 30 })
    expect(replenishmentLine({ current_base: -4, sold_base: 90 }, 90, 30)).toEqual({ daysLeft: 0, toOrder: 34 })
  })
})

describe('expandUnits / roundedOrder', () => {
  const packagings = [
    { name: 'carton', units_per_package: 12, is_base: false },
    { name: 'pack', units_per_package: 6, is_base: false },
    { name: 'cannette', units_per_package: 1, is_base: true },
  ]

  it('décompose du plus grand au plus petit, reste en unité de base', () => {
    expect(expandUnits(37, packagings)).toEqual([
      { name: 'carton', quantity: 3 },
      { name: 'pack', quantity: 0 },
      { name: 'cannette', quantity: 1 },
    ])
  })

  it('garde le signe pour un stock négatif', () => {
    expect(expandUnits(-13, packagings)).toEqual([
      { name: 'carton', quantity: -1 },
      { name: 'pack', quantity: 0 },
      { name: 'cannette', quantity: -1 },
    ])
  })

  it('produit sans conditionnement hors base : tout en unité de base', () => {
    expect(expandUnits(5, [{ name: 'bouteille', units_per_package: 1, is_base: true }])).toEqual([
      { name: 'bouteille', quantity: 5 },
    ])
  })

  it('commande arrondie au conditionnement le plus grand', () => {
    expect(roundedOrder(0, packagings)).toBe(0)
    expect(roundedOrder(13, packagings)).toBe(24)
    expect(roundedOrder(12, packagings)).toBe(12)
    expect(roundedOrder(7, [{ name: 'bouteille', units_per_package: 1, is_base: true }])).toBe(7)
  })
})
