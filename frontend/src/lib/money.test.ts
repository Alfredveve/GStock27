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

describe('formatMoney (montants : 2 décimales, libellé collé)', () => {
  it('au moins 2 décimales, libellé collé, arrondi à 2 décimales', () => {
    expect(formatMoney('5000', 'GNF')).toBe('5\u202f000,00GNF')
    expect(formatMoney('5000.0000', 'GNF')).toBe('5\u202f000,00GNF')
    expect(formatMoney('5000.5', 'GNF')).toBe('5\u202f000,50GNF')
    expect(formatMoney('12.345', 'GNF')).toBe('12,35GNF')
    expect(formatMoney('12.344', 'GNF')).toBe('12,34GNF')
    expect(formatMoney('999.999', 'GNF')).toBe('1\u202f000,00GNF')
    expect(formatMoney('43257292.81767955801104972375', 'GNF')).toBe('43\u202f257\u202f292,82GNF')
    expect(formatMoney('-2500', 'GNF')).toBe('-2\u202f500,00GNF')
    expect(formatMoney('-0.001', 'GNF')).toBe('0,00GNF')
  })
  it('valeur absente ou sans libellé : repli sur formatMoney', () => {
    expect(formatMoney(null, 'GNF')).toBe('—')
    expect(formatMoney('5000', '')).toBe('5\u202f000,00')
  })
})

describe('formatMoney', () => {
  it('ajoute le libellé de la devise', () => {
    expect(formatMoney('1234.5', 'GNF')).toBe('1\u202f234,50GNF')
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
