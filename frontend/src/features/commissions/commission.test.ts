import { describe, expect, it } from 'vitest'
import { monthLabel, previousMonth, ratePayload } from './commission'

describe('commissions', () => {
  it('previousMonth', () => {
    expect(previousMonth(new Date(2026, 0, 5))).toBe('2025-12')
    expect(previousMonth(new Date(2026, 11, 31))).toBe('2026-11')
  })
  it('monthLabel', () => {
    expect(monthLabel('2026-11')).toBe('novembre 2026')
  })
  it('ratePayload', () => {
    expect(ratePayload('5,25', '')).toEqual({ rate: '5.25' })
    expect(ratePayload('10', '2026-12-15')).toEqual({ rate: '10', effective_from: '2026-12-15' })
    expect(ratePayload('100,5', '')).toEqual({ error: 'Taux entre 0 et 100 %, 4 décimales au plus.' })
    expect(ratePayload('', '')).toEqual({ error: 'Taux entre 0 et 100 %, 4 décimales au plus.' })
  })
})
