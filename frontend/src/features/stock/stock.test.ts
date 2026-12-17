import { describe, expect, it } from 'vitest'
import {
  adjustPayload, breakdown, groupSum, packGroups, parseCount, plural, remainingText, type AdjustLineForm,
} from './stock'

describe('remainingText', () => {
  const b = (name: string, quantity: number) => ({ packaging_id: name, name, units_per_package: 1, quantity })
  it('phrase en français, pluriels et conjonction « et »', () => {
    expect(remainingText([b('carton', 2), b('bouteille', 9)])).toBe('2 cartons et 9 bouteilles')
    expect(remainingText([b('carton', 1), b('casier', 2), b('bouteille', 1)])).toBe('1 carton, 2 casiers et 1 bouteille')
    expect(remainingText([b('pack', 3)])).toBe('3 packs')
  })
  it('soldes négatifs signés, zéros ignorés, rupture sinon', () => {
    expect(remainingText([b('carton', -2), b('bouteille', 0)])).toBe('\u22122 cartons')
    expect(remainingText([])).toBe('Rupture')
    expect(plural('casier', 1)).toBe('casier')
    expect(plural('bouteille', 2)).toBe('bouteilles')
    expect(plural('pack', 2)).toBe('packs')
  })
})

const line = (o: Partial<AdjustLineForm>): AdjustLineForm => ({
  key: 'k', productName: 'Bière', packagingId: 'pk', direction: 'in', quantity: '1', unitCost: '', ...o,
})

describe('colonnes par conditionnement', () => {
  const row = (name: string, units_per_package: number, quantity: number) => ({
    packaging_id: name, name, units_per_package, quantity,
  })
  const items = [
    { balances: [row('bouteille', 1, 30), row('casier', 24, 2)], sold: [row('bouteille', 1, 5)] },
    { balances: [row('carton', 12, 4), row('bouteille', 1, 0)], sold: [row('carton', 12, 1)] },
  ]
  it('unité en colonne unique, puis du plus grand conditionnement au plus petit', () => {
    expect(packGroups(items).map((g) => g.label)).toEqual(['casier', 'carton', 'Unité'])
    expect(packGroups(items)[2].key).toBe('unit')
  })
  it('somme par groupe, tiret si le conditionnement est absent du produit', () => {
    expect(groupSum(items[0].balances, 'unit')).toBe(30)
    expect(groupSum(items[0].sold, 'unit')).toBe(5)
    expect(groupSum(items[1].balances, 'casier')).toBeNull()
    expect(groupSum(items[1].sold, 'carton')).toBe(1)
  })
})

describe('breakdown', () => {
  const b = (name: string, quantity: number) => ({ packaging_id: name, name, units_per_package: 1, quantity })
  it('soldes non nuls, rupture sinon', () => {
    expect(breakdown([b('casier', 9), b('pack', 0), b('bouteille', 1200)])).toBe('9 × casier · 1 200 × bouteille')
    expect(breakdown([])).toBe('Rupture')
  })

  it('breakdown_formats_negative_balances', () => {
    // Vendu hors ligne sans stock : solde négatif affiché avec un vrai signe moins.
    expect(breakdown([b('casier', 0), b('bouteille', -6)])).toBe('−6 × bouteille')
    expect(breakdown([b('casier', 1), b('bouteille', -1234)])).toBe('1 × casier · \u22121\u202f234 × bouteille')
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
