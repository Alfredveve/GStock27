import { describe, expect, it } from 'vitest'
import type { Supplier } from '../../api/types'
import { lineTotal, purchasePayload, supplierForm, supplierPayload, totals, type PurchaseForm } from './purchase'

const line = (quantity: string, unitCost: string, packagingId = 'pk') => ({
  key: packagingId + quantity, productName: 'Bière', packagings: [], packagingId, quantity, unitCost,
})
const form = (o: Partial<PurchaseForm> = {}): PurchaseForm => ({
  supplierId: 's1', supplierReference: '', notes: '', lines: [], payments: [], returns: [], ...o,
})

describe('totaux', () => {
  it('exacts, sans flottant', () => {
    expect(lineTotal({ quantity: '3', unitCost: '0,1' })).toBe('0.3')
    expect(lineTotal({ quantity: '', unitCost: '5' })).toBeNull()
    const t = totals(form({
      lines: [line('10', '14 400,5'), line('3', '0.1', 'b')],
      payments: [{ key: 'p', method: 'cash', amount: '50000', reference: '' }],
    }))
    expect(t).toEqual({ total: '144005.3', paid: '50000', due: '94005.3' })
  })
})

describe('purchasePayload', () => {
  it('charge utile minimale', () => {
    const r = purchasePayload(form({
      supplierReference: ' BL-42 ',
      lines: [line('10', '460')],
      payments: [{ key: 'p', method: 'mobile_money', amount: '1 000', reference: ' OM-1 ' }],
      returns: [{ containerId: 'cas', quantity: '2' }],
    }))
    expect(r.ok && r.value).toEqual({
      supplier_id: 's1',
      supplier_reference: 'BL-42',
      lines: [{ packaging_id: 'pk', quantity: 10, unit_cost: '460' }],
      payments: [{ method: 'mobile_money', amount: '1000', reference: 'OM-1' }],
      containers_returned: [{ container_id: 'cas', quantity: 2 }],
    })
  })
  it('coût nul accepté (gratuité), erreurs sinon', () => {
    expect(purchasePayload(form({ lines: [line('1', '0')] })).ok).toBe(true)
    const r = purchasePayload(form({
      supplierId: '',
      lines: [line('0', ''), line('2', '100')],
      payments: [{ key: 'p', method: 'cash', amount: '500', reference: '' }, { key: 'q', method: 'card', amount: '0', reference: '' }],
      returns: [{ containerId: 'c', quantity: '' }],
    }))
    expect(r.ok).toBe(false)
    if (!r.ok) expect(Object.keys(r.errors).sort()).toEqual(['cost-0', 'pay-1', 'payments', 'qty-0', 'ret-0', 'supplier'])
  })
})

describe('supplierPayload', () => {
  const s: Supplier = { id: 's', code: 'F01', name: 'Brasserie', phone: '07', address: null, balance: '0', is_active: true }
  it('création puis correctif minimal', () => {
    expect(supplierPayload({ ...supplierForm(), code: ' F02 ', name: 'Distrib' })).toEqual({ ok: true, value: { code: 'F02', name: 'Distrib' } })
    expect(supplierPayload({ ...supplierForm(s), phone: '', isActive: false }, s)).toEqual({ ok: true, value: { phone: '', is_active: false } })
    expect(supplierPayload(supplierForm(s), s)).toEqual({ ok: true, value: {} })
  })
})
