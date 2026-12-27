import { describe, expect, it } from 'vitest'
import { countTotal, differenceKind, orderTotals } from './summary'

describe('synthèse de caisse', () => {
  it('ordonne les totaux serveur par type, dans un ordre fixe', () => {
    const rows = orderTotals([
      { movement_type: 'cash_out', count: 1, total: '-2000' },
      { movement_type: 'sale', count: 2, total: '16750.5' },
      { movement_type: 'opening_float', count: 1, total: '10000' },
    ])
    expect(rows).toEqual([
      { type: 'opening_float', count: 1, total: '10000' },
      { type: 'sale', count: 2, total: '16750.5' },
      { type: 'cash_out', count: 1, total: '-2000' },
    ])
  })

  it('billetage exact', () => {
    expect(countTotal({ '10000': 2, '500': 3, '25': 1, '5': 0 })).toBe('21525')
    expect(countTotal({})).toBe('0')
  })

  it('nature de l’écart', () => {
    expect(differenceKind('0')).toBe('balanced')
    expect(differenceKind('150')).toBe('surplus')
    expect(differenceKind('-0.5')).toBe('shortage')
  })
})
