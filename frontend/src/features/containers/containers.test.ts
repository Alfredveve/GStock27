import { describe, expect, it } from 'vitest'
import type { Container } from '../../api/types'
import { containerPayload, operationPayload, parseSigned, refundAmount, type OperationForm } from './containers'

const cs = [{ id: 'cas', deposit_price: '1500' }, { id: 'btl', deposit_price: '100.5' }]
const form = (o: Partial<OperationForm>): OperationForm => ({ type: 'deposit_refund', partyId: '', reason: '', reference: '', lines: [], ...o })

describe('consigne', () => {
  it('remboursement exact', () => {
    expect(refundAmount([{ containerId: 'cas', quantity: '2' }, { containerId: 'btl', quantity: '3' }, { containerId: 'btl', quantity: '' }], cs)).toBe('3301.5')
  })
  it('entier signé', () => {
    expect([parseSigned('-3'), parseSigned('+2'), parseSigned('− 4'), parseSigned(''), parseSigned('1.5')]).toEqual([-3, 2, -4, null, undefined])
  })
})

describe('operationPayload', () => {
  it('retour client', () => {
    const r = operationPayload(form({ type: 'customer_return', partyId: 'c1', lines: [{ containerId: 'cas', quantity: '2' }] }), cs)
    expect(r).toEqual({ ok: true, refund: '0', value: { movement_type: 'customer_return', customer_id: 'c1', lines: [{ container_id: 'cas', quantity: 2 }] } })
  })
  it('ajustement signé avec motif, erreurs sinon', () => {
    const ok = operationPayload(form({ type: 'adjustment', reason: ' casse ', lines: [{ containerId: 'btl', quantity: '-4' }] }), cs)
    expect(ok.ok && ok.value).toEqual({ movement_type: 'adjustment', reason: 'casse', lines: [{ container_id: 'btl', quantity: -4 }] })
    const ko = operationPayload(form({ type: 'supplier_return', lines: [{ containerId: 'cas', quantity: '-1' }, { containerId: 'cas', quantity: '1' }, { containerId: 'cas', quantity: '2' }] }), cs)
    expect(!ko.ok && Object.keys(ko.errors).sort()).toEqual(['party', 'qty-0', 'qty-1', 'qty-2'])
    const noReason = operationPayload(form({ type: 'adjustment', lines: [{ containerId: 'cas', quantity: '1' }] }), cs)
    expect(!noReason.ok && noReason.errors.reason).toBeTruthy()
  })
})

describe('containerPayload', () => {
  const c: Container = { id: 'x', code: 'CAS', name: 'Casier 24', deposit_price: '1500', is_active: true }
  it('création et correctif minimal', () => {
    expect(containerPayload({ code: 'BTL', name: 'Bouteille', price: '', isActive: true })).toEqual({ ok: true, value: { code: 'BTL', name: 'Bouteille', deposit_price: '0' } })
    expect(containerPayload({ code: 'CAS', name: 'Casier 24', price: '1 500,00', isActive: true }, c)).toEqual({ ok: true, value: {} })
    expect(containerPayload({ code: 'CAS', name: 'Casier 24', price: '1600', isActive: false }, c)).toEqual({ ok: true, value: { deposit_price: '1600', is_active: false } })
  })
})
