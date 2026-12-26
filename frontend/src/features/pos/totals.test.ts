import { describe, expect, it } from 'vitest'
import type { CartLine } from './cart'
import { cartTotal, containerFlows, depositTotal, discountValid, paymentEntries, returnedExceedsOut, settle } from './totals'

const line = (packagingId: string, unitPrice: string, quantity: number): CartLine => ({
  productId: 'p',
  packagingId,
  productName: 'Bière',
  packagingName: packagingId,
  unitsPerPackage: 1,
  prices: { retail: unitPrice, wholesale: null },
  quantity,
  discount: '0',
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

describe('remises', () => {
  it('déduites du total, plafonnées au brut de la ligne', () => {
    const l = { ...line('casier', '14500', 2), discount: '1000.5' }
    expect(cartTotal([l, line('btl', '650', 1)], 'retail')).toBe('28649.5')
    expect(discountValid({ ...l, discount: '29000' }, 'retail')).toBe(true)
    expect(discountValid({ ...l, discount: '29000.01' }, 'retail')).toBe(false)
    expect(discountValid({ ...l, discount: '1.23456' }, 'retail')).toBe(false)
    expect(cartTotal([{ ...l, discount: '30000' }], 'retail')).toBeNull()
  })
})

describe('règlement mixte (règles serveur)', () => {
  it('espèces + mobile money dans le reste dû, sans monnaie', () => {
    const r = settle('16000', [
      { method: 'mobile_money', amount: '9000' },
      { method: 'cash', amount: '7000' },
    ], false)
    expect(r).toEqual({ ok: true, paid: '16000', change: '0', credit: '0', remaining: '0' })
  })
  it('refuse un hors espèces qui dépasse le reste dû après les espèces', () => {
    const r = settle('16000', [
      { method: 'mobile_money', amount: '10000' },
      { method: 'cash', amount: '7000' },
    ], false)
    expect(r.ok === false && r.reason).toBe('non_cash_over_due')
  })
  it('refuse le cas du paiement 2 215 000 espèces + 2 215 000 mobile money', () => {
    const r = settle('2215000', [
      { method: 'cash', amount: '2215000' },
      { method: 'mobile_money', amount: '2215000' },
    ], false)
    expect(r.ok === false && r.reason).toBe('non_cash_over_due')
  })
  it('monnaie rendue uniquement sur les espèces : espèces seules en trop-perçu', () => {
    expect(settle('1900', [{ method: 'cash', amount: '2000' }], false))
      .toEqual({ ok: true, paid: '2000', change: '100', credit: '0', remaining: '0' })
  })
  it('refuse un hors espèces seul au-delà du dû', () => {
    const r = settle('1900', [{ method: 'card', amount: '2000' }], false)
    expect(r.ok === false && r.reason).toBe('non_cash_over_due')
  })
  it('reste à payer, crédit partiel et crédit sans client', () => {
    const short = settle('5600', [{ method: 'cash', amount: '2000' }], true)
    expect(short.ok === false && short.reason).toBe('insufficient')
    expect(short.remaining).toBe('3600')
    expect(settle('5600', [{ method: 'cash', amount: '2000' }, { method: 'credit', amount: '3600' }], true))
      .toEqual({ ok: true, paid: '5600', change: '0', credit: '3600', remaining: '0' })
    const anon = settle('5600', [{ method: 'credit', amount: '5600' }], false)
    expect(anon.ok === false && anon.reason).toBe('credit_without_customer')
    const bad = settle('100', [{ method: 'cash', amount: null }], false)
    expect(bad.ok === false && bad.reason).toBe('invalid')
  })
  it('lignes vides ou à 0 ignorées, saisie illisible signalée', () => {
    const rows = [
      { method: 'cash' as const, input: '0' },
      { method: 'card' as const, input: '  ' },
      { method: 'mobile_money' as const, input: '145 000' },
    ]
    expect(paymentEntries(rows)).toEqual([{ method: 'mobile_money', amount: '145000' }])
    expect(settle('145000', paymentEntries(rows), false).ok).toBe(true)
    expect(paymentEntries([{ method: 'cash', input: 'abc' }])).toEqual([{ method: 'cash', amount: null }])
    expect(settle('100', paymentEntries([{ method: 'cash', input: '' }]), false)).toMatchObject({ ok: false, reason: 'insufficient' })
  })
})
