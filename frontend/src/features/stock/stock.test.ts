import { describe, expect, it } from 'vitest'
import { adjustPayload, breakdown, parseCount, type AdjustLineForm } from './stock'

const line = (o: Partial<AdjustLineForm>): AdjustLineForm => ({
  key: 'k', productName: 'Bière', packagingId: 'pk', direction: 'in', quantity: '1', unitCost: '', ...o,
})

describe('breakdown', () => {
  it('soldes non nuls, rupture sinon', () => {
    const b = (name: string, quantity: number) => ({ packaging_id: name, name, units_per_package: 1, quantity })
    expect(breakdown([b('casier', 9), b('pack', 0), b('bouteille', 1200)])).toBe('9 × casier · 1 200 × bouteille')
    expect(breakdown([])).toBe('Rupture')
  })
})

describe('parseCount', () => {
  it('entiers, vide, invalide', () => {
    expect(parseCount(' 1 200 ')).toBe(1200)
    expect(parseCount('')).toBeNull()
    expect(parseCount('1,5')).toBeUndefined()
    expect(parseCount('-3')).toBeUndefined()
  })
})

describe('adjustPayload', () => {
  it('entrée avec coût, sortie signée, coût vide omis', () => {
    const r = adjustPayload(
      [line({ quantity: '10', unitCost: '14 400,5' }), line({ packagingId: 'b', direction: 'out', quantity: '3', unitCost: '99' }), line({ quantity: '2' })],
      '  casse ',
    )
    expect(r).toEqual({
      ok: true,
      value: {
        reason: 'casse',
        lines: [
          { packaging_id: 'pk', quantity: 10, unit_cost: '14400.5' },
          { packaging_id: 'b', quantity: -3 },
          { packaging_id: 'pk', quantity: 2 },
        ],
      },
    })
  })
  it('erreurs par champ', () => {
    const r = adjustPayload([line({ quantity: '0' }), line({ unitCost: '1.23456' }), line({ quantity: '1000001' })], ' ')
    expect(r.ok).toBe(false)
    if (!r.ok) expect(Object.keys(r.errors).sort()).toEqual(['cost-1', 'qty-0', 'qty-2', 'reason'])
    const empty = adjustPayload([], 'x')
    expect(!empty.ok && empty.errors.lines).toBeTruthy()
  })
})
