import { describe, expect, it } from 'vitest'
import type { PurchaseOrderDetail } from '../../api/types'
import { orderPayload, receiptForm, receiptPayload, type OrderForm } from './order'

const line = (packagingId: string, quantity: string, unitCost: string) => ({
  key: packagingId, productName: 'Bière', packagings: [], packagingId, quantity, unitCost,
})
const form = (o: Partial<OrderForm> = {}): OrderForm => ({
  supplierId: 's1', expectedDate: '', notes: '', lines: [line('pk1', '10', '400')], ...o,
})

const detail = {
  supplier_id: 's1',
  lines: [
    { id: 'l1', product_name: 'Bière', packaging_name: 'bouteille', quantity: 10, received_quantity: 4, remaining_quantity: 6, unit_cost: '400' },
    { id: 'l2', product_name: 'Bière', packaging_name: 'casier', quantity: 5, received_quantity: 5, remaining_quantity: 0, unit_cost: '1000' },
  ],
} as unknown as PurchaseOrderDetail

describe('orderPayload', () => {
  it('charge utile minimale et total exact', () => {
    const r = orderPayload(form({ expectedDate: '2030-01-15', notes: ' urgent ', lines: [line('pk1', '10', '400'), line('pk2', '3', '0,1')] }))
    expect(r.ok && r.value).toEqual({
      supplier_id: 's1', expected_date: '2030-01-15', notes: 'urgent',
      lines: [{ packaging_id: 'pk1', quantity: 10, unit_cost: '400' }, { packaging_id: 'pk2', quantity: 3, unit_cost: '0.1' }],
    })
    expect(r.total).toBe('4000.3')
  })
  it('refuse un conditionnement en double, sans fournisseur ou sans ligne', () => {
    const r = orderPayload(form({ supplierId: '', lines: [line('pk1', '1', '1'), line('pk1', '2', '1')] }))
    expect(!r.ok && Object.keys(r.errors).sort()).toEqual(['dup-1', 'supplier'])
    expect(orderPayload(form({ lines: [] })).ok).toBe(false)
  })
})

describe('réception', () => {
  it('préremplit le reliquat au coût de commande, sans les lignes soldées', () => {
    const f = receiptForm(detail)
    expect(f.lines).toEqual([{ orderLineId: 'l1', label: 'Bière · bouteille', remaining: 6, quantity: '6', unitCost: '400' }])
  })
  it('ignore les lignes vides ou à 0, total exact', () => {
    const f = receiptForm(detail)
    f.lines[0].quantity = '4'
    f.lines[0].unitCost = '450'
    f.lines.push({ orderLineId: 'l3', label: 'x', remaining: 2, quantity: '', unitCost: '1' })
    f.lines.push({ orderLineId: 'l4', label: 'y', remaining: 2, quantity: '0', unitCost: '1' })
    const r = receiptPayload(f, 's1')
    expect(r.ok && r.value.lines).toEqual([{ order_line_id: 'l1', quantity: 4, unit_cost: '450' }])
    expect(r.totals.total).toBe('1800')
  })
  it('refuse plus que le reste à livrer, aucune ligne, ou des paiements > total', () => {
    const f = receiptForm(detail)
    f.lines[0].quantity = '7'
    expect(!receiptPayload(f, 's1').ok && receiptPayload(f, 's1')).toMatchObject({ errors: { 'qty-0': expect.any(String) } })
    f.lines[0].quantity = ''
    expect(receiptPayload(f, 's1')).toMatchObject({ ok: false, errors: { lines: expect.any(String) } })
    f.lines[0].quantity = '1'
    f.payments = [{ key: 'p', method: 'cash', amount: '401', reference: '' }]
    expect(receiptPayload(f, 's1')).toMatchObject({ ok: false, errors: { payments: expect.any(String) } })
  })
})
