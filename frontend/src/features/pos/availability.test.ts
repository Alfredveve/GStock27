import { describe, expect, it } from 'vitest'
import { engagedUnits, packagingCap, type AvailabilityLine } from './availability'

const line = (packagingId: string, quantity: number, unitsPerPackage: number, productId = 'p'): AvailabilityLine => ({
  productId,
  packagingId,
  quantity,
  unitsPerPackage,
})

describe('engagedUnits', () => {
  it('additionne les formats d un même produit en unités de base', () => {
    const lines = [line('carton', 2, 12), line('btl', 3, 1), line('autre', 1, 6, 'q')]
    expect(engagedUnits(lines).get('p')).toBe(27)
    expect(engagedUnits(lines).get('q')).toBe(6)
  })
})

describe('packagingCap', () => {
  const stock = new Map([['p', 30]])

  it('plafonne un format selon le stock restant après les autres formats', () => {
    const lines = [line('carton', 2, 12)] // 24 engagées sur 30
    expect(packagingCap(lines, stock, line('carton', 0, 12), true)).toBe(2) // 30 / 12
    expect(packagingCap(lines, stock, line('btl', 0, 1), true)).toBe(6) // 30 − 24 restantes
  })

  it('ne compte pas la ligne elle-même', () => {
    const lines = [line('carton', 2, 12)]
    expect(packagingCap(lines, stock, line('carton', 0, 12), true)).toBe(2)
  })

  it('pas de plafond si le stock n est pas suivi', () => {
    expect(packagingCap([], undefined, line('btl', 0, 1), false)).toBeNull()
  })

  it('stock inconnu ou nul = 0', () => {
    expect(packagingCap([], undefined, line('btl', 0, 1), true)).toBe(0)
    expect(packagingCap([], new Map([['p', 0]]), line('btl', 0, 1), true)).toBe(0)
  })

  it('ne devient jamais négatif quand le panier dépasse déjà le stock', () => {
    const lines = [line('btl', 40, 1)]
    expect(packagingCap(lines, stock, line('carton', 0, 12), true)).toBe(0)
  })
})
