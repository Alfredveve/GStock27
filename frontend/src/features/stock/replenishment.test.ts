import { describe, expect, it } from 'vitest'
import { replenishmentLine } from './replenishment'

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
