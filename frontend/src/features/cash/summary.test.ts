import { describe, expect, it } from 'vitest'
import type { CashMovement } from '../../api/types'
import { countTotal, differenceKind, summarize } from './summary'

const mv = (movement_type: CashMovement['movement_type'], amount: string): CashMovement => ({
  id: 1,
  movement_type,
  amount,
  reference_type: null,
  reference_id: null,
  user_id: 'u',
  reason: null,
  created_at: '2026-12-07T10:00:00Z',
})

describe('synthèse de caisse', () => {
  it('totalise par type, dans un ordre fixe', () => {
    const rows = summarize([
      mv('cash_out', '-2000'),
      mv('sale', '16000'),
      mv('opening_float', '10000'),
      mv('sale', '750.5'),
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
