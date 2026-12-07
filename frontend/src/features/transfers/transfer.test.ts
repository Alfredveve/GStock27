import { describe, expect, it } from 'vitest'
import { transferPayload, type TransferLineForm } from './transfer'

const line = (quantity: string, packagingId = 'pk'): TransferLineForm => ({
  key: packagingId, productId: 'p', productName: 'Bière', packagings: [], packagingId, quantity,
})

describe('transferPayload', () => {
  it('charge utile', () => {
    expect(transferPayload('d1', 'd2', [line('3'), line('12', 'b')], ' urgent ')).toEqual({
      ok: true,
      value: { dest_depot_id: 'd2', lines: [{ packaging_id: 'pk', quantity: 3 }, { packaging_id: 'b', quantity: 12 }], notes: 'urgent' },
    })
  })
  it('erreurs', () => {
    const r = transferPayload('d1', 'd1', [line('0'), line('x')], '')
    expect(r.ok).toBe(false)
    if (!r.ok) expect(Object.keys(r.errors).sort()).toEqual(['dest', 'qty-0', 'qty-1'])
    const e = transferPayload('d1', '', [], '')
    expect(!e.ok && Object.keys(e.errors).sort()).toEqual(['dest', 'lines'])
  })
})
