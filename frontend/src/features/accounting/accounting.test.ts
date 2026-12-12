import { describe, expect, it } from 'vitest'
import { accountError, closablePeriod, currentPeriod, JOURNALS, mappingPayload, previousPeriod } from './accounting'

describe('accounting', () => {
  it('currentPeriod', () => {
    expect(currentPeriod(new Date(2026, 11, 12))).toBe('2026-12')
    expect(currentPeriod(new Date(2026, 0, 1))).toBe('2026-01')
  })
  it('previousPeriod', () => {
    expect(previousPeriod('2026-01')).toBe('2025-12')
    expect(previousPeriod('2026-12')).toBe('2026-11')
  })
  it('mappingPayload', () => {
    expect(mappingPayload('cash_register', 'd1', '')).toEqual({ role: 'cash_register', key_id: 'd1', account_number: null })
    expect(mappingPayload('sales_goods', null, ' 7011 ')).toEqual({ role: 'sales_goods', key_id: null, account_number: '7011' })
  })
  it('accountError', () => {
    expect(accountError('7A1', 'x')).toBe('Numéro : chiffres uniquement (2 à 12)')
    expect(accountError('7', 'x')).toBe('Numéro : chiffres uniquement (2 à 12)')
    expect(accountError('1234567890123', 'x')).toBe('Numéro : chiffres uniquement (2 à 12)')
    expect(accountError('701', ' ')).toBe('Intitulé requis')
    expect(accountError('701', 'Ventes')).toBeNull()
  })
  it('closablePeriod', () => {
    const today = new Date(2026, 11, 12)
    const p = (period: string, status: 'open' | 'closed') => ({ period, status })
    expect(closablePeriod([p('2026-12', 'open'), p('2026-11', 'open'), p('2026-10', 'open')], today)).toBe('2026-10')
    expect(closablePeriod([p('2026-12', 'open'), p('2026-11', 'open'), p('2026-10', 'closed')], today)).toBe('2026-11')
    expect(closablePeriod([p('2026-12', 'open')], today)).toBeNull()
  })
  it('JOURNALS', () => {
    expect(JOURNALS.map((j) => j.code)).toEqual(['VE', 'AC', 'CA', 'BQ', 'OD'])
    expect(JOURNALS[4].label).toBe('Opérations diverses')
  })
})
