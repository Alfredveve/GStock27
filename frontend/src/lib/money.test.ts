import { describe, expect, it } from 'vitest'
import {
  addDecimal,
  compareDecimal,
  formatAmount,
  formatMoney,
  isValidAmount,
  mulDecimalInt,
  parseAmountInput,
  subtractDecimal,
} from './money'

describe('formatMoney', () => {
  it('ajoute le libellé de la devise', () => {
    expect(formatMoney('1234.5', 'GNF')).toBe('1\u202f234,5\u00a0GNF')
    expect(formatMoney(null, 'GNF')).toBe('—')
    expect(formatAmount('1234.5')).toBe('1\u202f234,5')
  })

  it('groupe les milliers et garde les décimales exactes', () => {
    expect(formatAmount('1234567.50')).toBe('1 234 567,5')
    expect(formatAmount('-1300')).toBe('-1 300')
    expect(formatAmount('0.0001')).toBe('0,0001')
    expect(formatAmount('999.000')).toBe('999')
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

describe('arithmétique décimale exacte', () => {
  it('additionne, multiplie, compare', () => {
    expect(addDecimal('0.1', '0.2')).toBe('0.3')
    expect(mulDecimalInt('650.25', 3)).toBe('1950.75')
    expect(mulDecimalInt('0.0001', 0)).toBe('0')
    expect(compareDecimal('10.50', '10.5')).toBe(0)
    expect(compareDecimal('9.9999', '10')).toBe(-1)
  })
  it('valide et normalise les saisies', () => {
    expect(isValidAmount('12.3456')).toBe(true)
    expect(isValidAmount('12.34567')).toBe(false)
    expect(isValidAmount('-1')).toBe(false)
    expect(parseAmountInput('1 500,50', 2)).toBe('1500.5')
    expect(parseAmountInput('abc')).toBeNull()
  })
})

describe('parseAmountInput (devise)', () => {
  it('parse_amount_input_respects_currency_decimals', () => {
    expect(parseAmountInput('1 500,5', 0)).toBeNull()
    expect(parseAmountInput('1 500', 0)).toBe('1500')
    expect(parseAmountInput('1 500,00', 0)).toBe('1500')
    expect(parseAmountInput('12,34', 2)).toBe('12.34')
    expect(parseAmountInput('12,345', 2)).toBeNull()
    expect(parseAmountInput('12,5', 1)).toBe('12.5')
  })
})
