import { describe, expect, it } from 'vitest'
import { CURRENCY_PRESETS, currencyForm, currencyPayload } from './currency'

const gnfForm = () => currencyForm(CURRENCY_PRESETS.GNF)

describe('currency settings', () => {
  it('presets_match_spec', () => {
    expect(CURRENCY_PRESETS.GNF).toMatchObject({ code: 'GNF', label: 'GNF', decimals: 0 })
    expect(CURRENCY_PRESETS.GNF.denominations).toHaveLength(12)
    expect(CURRENCY_PRESETS.GNF.denominations[0]).toBe('20000')
    expect(CURRENCY_PRESETS.XOF).toMatchObject({ code: 'XOF', label: 'FCFA', decimals: 0 })
    expect(CURRENCY_PRESETS.USD).toMatchObject({ code: 'USD', label: '$', decimals: 2 })
    expect(CURRENCY_PRESETS.USD.denominations.at(-1)).toBe('0.01')
    expect(CURRENCY_PRESETS.EUR).toMatchObject({ code: 'EUR', label: '€', decimals: 2 })
    expect(CURRENCY_PRESETS.EUR.denominations[0]).toBe('500')
  })

  it('currency_payload_validates_like_server', () => {
    expect(currencyPayload(gnfForm())).toEqual({ value: CURRENCY_PRESETS.GNF })
    // Coupures une par ligne, virgule décimale acceptée.
    expect(currencyPayload({ code: 'usd', label: ' $ ', decimals: '2', denominations: '100\n0,25\n\n0.01' })).toEqual({
      value: { code: 'USD', label: '$', decimals: 2, denominations: ['100', '0.25', '0.01'] },
    })
    const bad = [
      { ...gnfForm(), denominations: '500\n1000' },
      { ...gnfForm(), denominations: '1000\n1000' },
      { ...gnfForm(), denominations: '0' },
      { ...gnfForm(), denominations: '0,5' },
      { ...gnfForm(), denominations: '' },
      { ...gnfForm(), code: 'GN' },
      { ...gnfForm(), label: '  ' },
      { ...gnfForm(), label: '123456789' },
      { ...gnfForm(), decimals: '5' },
    ]
    for (const f of bad) expect(currencyPayload(f)).toHaveProperty('error')
  })
})
