import { describe, expect, it } from 'vitest'
import { isBadRange, NO_RANGE, rangeBounds } from './dateRange'

describe('rangeBounds', () => {
  it('début inclus au minuit local, fin exclusive au lendemain du dernier jour', () => {
    expect(rangeBounds({ from: '2026-01-05', to: '2026-01-07' })).toEqual({
      from: new Date(2026, 0, 5).toISOString(),
      to: new Date(2026, 0, 8).toISOString(),
    })
  })
  it('un seul jour : début du jour à début du lendemain', () => {
    const r = rangeBounds({ from: '2026-03-01', to: '2026-03-01' })
    expect(r.from).toBe(new Date(2026, 2, 1).toISOString())
    expect(r.to).toBe(new Date(2026, 2, 2).toISOString())
  })
  it('bornes vides : aucune borne', () => {
    expect(rangeBounds(NO_RANGE)).toEqual({})
    expect(rangeBounds({ from: '2026-01-05', to: '' })).toEqual({ from: new Date(2026, 0, 5).toISOString(), to: undefined })
  })
  it('période invalide (début après fin) : aucune borne, signalée', () => {
    const bad = { from: '2026-02-10', to: '2026-02-01' }
    expect(isBadRange(bad)).toBe(true)
    expect(rangeBounds(bad)).toEqual({})
    expect(isBadRange(NO_RANGE)).toBe(false)
  })
})
