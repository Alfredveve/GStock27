import { beforeEach, describe, expect, it } from 'vitest'
import { type CartLine, repriceLines, useCart } from './cart'

const line = (packagingId: string, retail: string): Omit<CartLine, 'quantity' | 'discount'> => ({
  productId: 'p1',
  packagingId,
  productName: 'Bière',
  packagingName: 'bouteille',
  unitsPerPackage: 1,
  prices: { retail, wholesale: null },
})

beforeEach(() => {
  useCart.getState().clear()
})

describe('repriceLines', () => {
  it('cart_lines_follow_current_catalog_prices', () => {
    const lines: CartLine[] = [{ ...line('k1', '650'), quantity: 2, discount: '0' }]
    const catalog = new Map([['k1', { retail: '700', wholesale: '640' }]])
    expect(repriceLines(lines, catalog)?.[0].prices).toEqual({ retail: '700', wholesale: '640' })
    // Prix égaux en décimal (650 = 650.00) ou conditionnement absent du catalogue : inchangé.
    expect(repriceLines(lines, new Map([['k1', { retail: '650.00', wholesale: null }]]))).toBeNull()
    expect(repriceLines(lines, new Map())).toBeNull()
  })
})

describe('cart.reprice', () => {
  it('renews the idempotency key only when a price changed', () => {
    useCart.getState().add(line('k1', '650'))
    const key = useCart.getState().idempotencyKey
    useCart.getState().reprice(new Map([['k1', { retail: '650', wholesale: null }]]))
    expect(useCart.getState().idempotencyKey).toBe(key)
    useCart.getState().reprice(new Map([['k1', { retail: '700', wholesale: null }]]))
    expect(useCart.getState().lines[0].prices.retail).toBe('700')
    expect(useCart.getState().idempotencyKey).not.toBe(key)
  })
})
