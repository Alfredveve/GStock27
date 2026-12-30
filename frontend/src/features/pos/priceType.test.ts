import { beforeEach, describe, expect, it } from 'vitest'
import type { CartLine } from './cart'
import { priceTypeOf, unitPrice, useCart } from './cart'
import { cartTotal } from './totals'

const bottle = (retail: string | null = '650'): Omit<CartLine, 'quantity' | 'discount'> => ({
  productId: 'p',
  packagingId: 'btl',
  productName: 'Bière',
  packagingName: 'Bouteille',
  unitsPerPackage: 1,
  prices: { retail, wholesale: null },
})

const casier = (wholesale: string | null = '14400'): Omit<CartLine, 'quantity' | 'discount'> => ({
  productId: 'p',
  packagingId: 'cas',
  productName: 'Bière',
  packagingName: 'Casier',
  unitsPerPackage: 24,
  prices: { retail: null, wholesale },
})

describe('priceTypeOf', () => {
  it('garde le type choisi hors mode mixte', () => {
    expect(priceTypeOf(1, 'retail')).toBe('retail')
    expect(priceTypeOf(24, 'wholesale')).toBe('wholesale')
  })

  it('mixte : unité de base au détail, conditionnements au gros', () => {
    expect(priceTypeOf(1, 'mixed')).toBe('retail')
    expect(priceTypeOf(24, 'mixed')).toBe('wholesale')
  })
})

describe('mode mixte du panier', () => {
  beforeEach(() => {
    useCart.getState().clear()
    useCart.getState().setPriceType('retail')
  })

  it('accepte bouteilles et casiers dans le même panier', () => {
    useCart.getState().setPriceType('mixed')
    useCart.getState().add(bottle())
    useCart.getState().add(casier())
    expect(useCart.getState().lines.map((l) => l.packagingId)).toEqual(['btl', 'cas'])
  })

  it('prix de chaque ligne = son type réel', () => {
    expect(unitPrice({ ...bottle(), quantity: 1, discount: '0' } as CartLine, 'mixed')).toBe('650')
    expect(unitPrice({ ...casier(), quantity: 1, discount: '0' } as CartLine, 'mixed')).toBe('14400')
  })

  it('total mixte : 2 bouteilles + 1 casier = 15 700', () => {
    const lines: CartLine[] = [
      { ...bottle(), quantity: 2, discount: '0' },
      { ...casier(), quantity: 1, discount: '0' },
    ]
    expect(cartTotal(lines, 'mixed')).toBe('15700')
  })

  it('refuse le mode mixte pour un produit sans prix de son type', () => {
    useCart.getState().setPriceType('mixed')
    useCart.getState().add(bottle(null))
    expect(useCart.getState().lines).toHaveLength(0)
  })

  it('refuse de passer en gros si le panier contient une bouteille', () => {
    useCart.getState().setPriceType('mixed')
    useCart.getState().add(bottle())
    useCart.getState().setPriceType('wholesale')
    expect(useCart.getState().priceType).toBe('mixed')
  })
})
