import { describe, expect, it } from 'vitest'
import type { CartLine } from '../pos/cart'
import { localDate, quotePayload, quoteState } from './quotes'

const line: CartLine = {
  productId: 'p', packagingId: 'k', productName: 'Soda', packagingName: 'bouteille', unitsPerPackage: 1,
  prices: { retail: '650', wholesale: null }, quantity: 3, discount: '0',
}

describe('quotes', () => {
  it('date locale décalée', () => {
    expect(localDate(1, new Date(2026, 11, 31, 10))).toBe('2027-01-01')
  })
  it('état affiché', () => {
    expect([quoteState({ status: 'open', expired: true }), quoteState({ status: 'converted', expired: false })]).toEqual(['expired', 'converted'])
  })
  it('corps de création : remise seulement si non nulle, client et notes facultatifs', () => {
    const r = quotePayload({ lines: [line, { ...line, packagingId: 'k2', discount: '50' }], priceType: 'retail', idempotencyKey: 'devis-1234' }, '2026-12-31', ' ', '2026-12-07')
    expect(r).toEqual({
      ok: true,
      value: {
        idempotency_key: 'devis-1234', price_type: 'retail', valid_until: '2026-12-31',
        lines: [{ packaging_id: 'k', quantity: 3 }, { packaging_id: 'k2', quantity: 3, discount: '50' }],
      },
    })
  })
  it('validité bornée', () => {
    const cart = { lines: [line], priceType: 'retail' as const, idempotencyKey: 'k' }
    const past = quotePayload(cart, '2026-12-06', '', '2026-12-07')
    const far = quotePayload(cart, '2028-01-01', '', '2026-12-07')
    expect(!past.ok && past.errors.valid_until && !far.ok && far.errors.valid_until).toBeTruthy()
  })
})
