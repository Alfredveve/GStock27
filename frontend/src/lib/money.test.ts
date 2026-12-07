import { describe, expect, it } from 'vitest'
import { formatMoney, subtractDecimal } from './money'

describe('formatMoney', () => {
  it('groupe les milliers et garde les décimales exactes', () => {
    expect(formatMoney('1234567.50')).toBe('1 234 567,5')
    expect(formatMoney('-1300')).toBe('-1 300')
    expect(formatMoney('0.0001')).toBe('0,0001')
    expect(formatMoney('999.000')).toBe('999')
  })
  it('gère les valeurs absentes ou inattendues', () => {
    expect(formatMoney(null)).toBe('—')
    expect(formatMoney('abc')).toBe('abc')
  })
})

describe('subtractDecimal', () => {
  it('soustrait exactement, échelles différentes', () => {
    expect(subtractDecimal('5850', '3600')).toBe('2250')
    expect(subtractDecimal('0.1', '0.3')).toBe('-0.2')
    expect(subtractDecimal('1300.5', '400.123456')).toBe('900.376544')
    expect(subtractDecimal('10', 'x')).toBeNull()
  })
})
