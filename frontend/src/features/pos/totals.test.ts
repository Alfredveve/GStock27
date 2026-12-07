import { describe, expect, it } from 'vitest'
import type { CartLine } from './cart'
import { cartTotal, containerFlows, depositTotal, returnedExceedsOut } from './totals'

const line = (packagingId: string, unitPrice: string, quantity: number): CartLine => ({
  productId: 'p',
  packagingId,
  productName: 'Bière',
  packagingName: packagingId,
  unitsPerPackage: 1,
  prices: { retail: unitPrice, wholesale: null },
  quantity,
})

const containers = [
  { id: 'CAS', code: 'CAS', name: 'Casier', deposit_price: '1500', is_active: true },
  { id: 'BTL', code: 'BTL', name: 'Bouteille', deposit_price: '100', is_active: true },
]
const compositions = [
  { packaging_id: 'casier', container_id: 'CAS', code: 'CAS', name: 'Casier', quantity: 1 },
  { packaging_id: 'casier', container_id: 'BTL', code: 'BTL', name: 'Bouteille', quantity: 24 },
  { packaging_id: 'btl', container_id: 'BTL', code: 'BTL', name: 'Bouteille', quantity: 1 },
]

describe('panier', () => {
  it('total exact', () => {
    expect(cartTotal([line('casier', '11000', 2), line('btl', '500.25', 3)], 'retail')).toBe('23500.75')
    expect(cartTotal([], 'retail')).toBe('0')
    expect(cartTotal([line('btl', '500', 1)], 'wholesale')).toBeNull()
  })

  it('consigne anonyme = (partis − rendus) × prix', () => {
    const lines = [line('casier', '11000', 2), line('btl', '500', 3)]
    const flows = containerFlows(lines, compositions, containers, { CAS: 1, BTL: 24 }, true)
    expect(flows.map((f) => [f.code, f.out, f.returned, f.deposit])).toEqual([
      ['BTL', 51, 24, '2700'],
      ['CAS', 2, 1, '1500'],
    ])
    expect(depositTotal(flows)).toBe('4200')
    expect(returnedExceedsOut(flows, true)).toBe(false)
  })

  it('client identifié : pas de consigne, rendus libres', () => {
    const flows = containerFlows([line('btl', '500', 1)], compositions, containers, { CAS: 3 }, false)
    expect(depositTotal(flows)).toBe('0')
    expect(returnedExceedsOut(flows, false)).toBe(false)
    expect(returnedExceedsOut(containerFlows([], compositions, containers, { CAS: 1 }, true), true)).toBe(true)
  })
})
