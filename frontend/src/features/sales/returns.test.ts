import { describe, expect, it } from 'vitest'
import type { SaleResponse } from '../../api/types'
import { prorata4 } from '../../lib/money'
import { refundedByLine, refundShare, returnPayload, type SaleReturn } from './returns'

const line = (o: Partial<SaleResponse['lines'][number]> = {}) => ({
  id: 'l1', packaging_id: 'p', product_name: 'Bière', packaging_name: 'bouteille',
  quantity: 3, unit_price: '650', discount: '950', line_total: '1000', returned_quantity: 0, ...o,
})
const sale = (o: Partial<SaleResponse> = {}) => ({ id: 's', customer_id: null, lines: [line()], ...o }) as unknown as SaleResponse

describe('prorata4', () => {
  it('arrondi demi loin de zéro à 4 décimales', () => {
    expect([prorata4('1000', 1, 3), prorata4('1000', 2, 3), prorata4('0.00005', 1, 1), prorata4('4200', 1, 2)]).toEqual(['333.3333', '666.6667', '0.0001', '2100'])
  })
})

describe('refundShare', () => {
  it('prorata puis reliquat exact (même règle que le serveur)', () => {
    expect(refundShare(line(), '0', 1)).toBe('333.3333')
    expect(refundShare(line({ returned_quantity: 1 }), '333.3333', 1)).toBe('333.3333')
    expect(refundShare(line({ returned_quantity: 2 }), '666.6666', 1)).toBe('333.3334')
    expect(refundShare(line(), '0', 3)).toBe('1000')
  })
  it('cumul par ligne', () => {
    const r = [{ lines: [{ sale_line_id: 'l1', refund_amount: '333.3333' }] }, { lines: [{ sale_line_id: 'l1', refund_amount: '0.5' }] }] as SaleReturn[]
    expect(refundedByLine(r).get('l1')).toBe('333.8333')
  })
})

describe('returnPayload', () => {
  it('lignes saisies seulement, estimation exacte', () => {
    const r = returnPayload(sale(), { l1: { qty: '2', restock: false } }, new Map(), 'cash', ' casse ')
    expect(r).toEqual({ ok: true, estimate: '666.6667', value: { reason: 'casse', refund_method: 'cash', lines: [{ sale_line_id: 'l1', quantity: 2, restock: false }] } })
  })
  it('erreurs : trop, vide, motif, avoir sans client', () => {
    const r = returnPayload(sale({ lines: [line({ returned_quantity: 2 })] }), { l1: { qty: '2', restock: true } }, new Map(), 'credit', '')
    expect(!r.ok && Object.keys(r.errors).sort()).toEqual(['l1', 'method', 'reason'])
    const e = returnPayload(sale(), {}, new Map(), 'other', 'x')
    expect(!e.ok && e.errors.lines).toBeTruthy()
  })
})
