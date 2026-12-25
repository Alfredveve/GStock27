import { describe, expect, it } from 'vitest'
import type { Customer } from '../../api/types'
import { checkPayment, creditStatus, customerForm, customerPayload } from './credit'

const c: Customer = {
  id: 'c1', code: 'C001', name: 'Maquis', phone: '0700', address: null,
  credit_limit: '50000', balance: '12500.5', is_active: true,
}

describe('creditStatus', () => {
  it('dû, disponible, avoir', () => {
    expect(creditStatus(c)).toEqual({ due: '12500.5', advance: '0', available: '37499.5', overLimit: false })
    expect(creditStatus({ balance: '-600', credit_limit: '0' })).toEqual({ due: '0', advance: '600', available: '0', overLimit: false })
    expect(creditStatus({ balance: '7000', credit_limit: '5000' }).overLimit).toBe(true)
  })
})

describe('checkPayment', () => {
  it('borne au solde dû', () => {
    expect(checkPayment('2 500,5', '12500.5')).toEqual({ ok: true, amount: '2500.5', remaining: '10000' })
    expect(checkPayment('12500.6', '12500.5')).toEqual({ ok: false, reason: 'exceeds' })
    expect(checkPayment('0', '100')).toEqual({ ok: false, reason: 'zero' })
    expect(checkPayment('abc', '100')).toEqual({ ok: false, reason: 'invalid' })
  })
})

describe('customerPayload', () => {
  it('correctif minimal ; vendeur sans plafond ni activation', () => {
    const f = { ...customerForm(c), phone: ' 0701 ', address: ' Rue 12 ', creditLimit: '60000', isActive: false }
    expect(customerPayload(f, true, c)).toEqual({
      ok: true,
      value: { phone: '0701', address: 'Rue 12', credit_limit: '60000', is_active: false },
    })
    expect(customerPayload(f, false, c)).toEqual({ ok: true, value: { phone: '0701', address: 'Rue 12' } })
    expect(customerPayload({ ...customerForm(c), phone: '' }, false, c)).toEqual({
      ok: false,
      errors: { phone: 'Téléphone requis (traçabilité des ventes)' },
    })
    expect(customerPayload({ ...customerForm(c), creditLimit: '50000.00' }, true, c)).toEqual({ ok: true, value: {} })
  })
  it('code : modifiable par un gérant seulement (auxiliaire comptable)', () => {
    const f = { ...customerForm(c), code: 'C9', name: 'Maquis 2' }
    expect(customerPayload(f, true, c)).toEqual({ ok: true, value: { code: 'C9', name: 'Maquis 2' } })
    expect(customerPayload(f, false, c)).toEqual({ ok: true, value: { name: 'Maquis 2' } })
    expect(customerPayload({ ...customerForm(), code: 'C2', name: 'Bar', phone: '622000000' }, false)).toEqual({
      ok: true,
      value: { code: 'C2', name: 'Bar', phone: '622000000' },
    })
  })
  it('création : champs vides omis, plafond 0 omis', () => {
    expect(customerPayload({ ...customerForm(), code: 'C2', name: 'Bar', phone: '622000000' }, true)).toEqual({
      ok: true,
      value: { code: 'C2', name: 'Bar', phone: '622000000' },
    })
    const r = customerPayload({ ...customerForm(), creditLimit: '-5' }, true)
    expect(r.ok === false && Object.keys(r.errors).sort()).toEqual(['code', 'creditLimit', 'name', 'phone'])
  })
  it('téléphone obligatoire, à la création comme à la modification', () => {
    const r = customerPayload({ ...customerForm(), code: 'C3', name: 'Bar', phone: '  ' }, true)
    expect(r.ok === false && r.errors.phone).toBeTruthy()
    const c = { id: 'x', code: 'C1', name: 'Maquis', phone: null } as Parameters<typeof customerPayload>[2]
    const m = customerPayload({ ...customerForm(c), name: 'Maquis 2' }, false, c)
    expect(m.ok === false && m.errors.phone).toBeTruthy()
  })
})
