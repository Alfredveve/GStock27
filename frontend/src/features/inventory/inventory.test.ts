import { describe, expect, it } from 'vitest'
import { countPayload, diffSummary } from './inventory'

describe('countPayload', () => {
  it('envoie les saisies nouvelles ou modifiées, 0 compris', () => {
    const r = countPayload({ a: '12', b: '0', c: '', d: '5' }, [{ packaging_id: 'd', counted_quantity: 5 }, { packaging_id: 'b', counted_quantity: 3 }])
    expect(r).toEqual({ ok: true, lines: [{ packaging_id: 'a', counted_quantity: 12 }, { packaging_id: 'b', counted_quantity: 0 }] })
  })
  it('refuse les saisies invalides', () => {
    expect(countPayload({ a: '1,5', b: '-2', c: '7' }, [])).toEqual({ ok: false, errors: { a: 'Nombre entier positif.', b: 'Nombre entier positif.' } })
  })
})

describe('diffSummary', () => {
  it('compte surplus, manquants, conformes', () => {
    expect(diffSummary([{ difference: 2 }, { difference: -1 }, { difference: 0 }, { difference: -3 }])).toEqual({ surplus: 1, missing: 2, equal: 1, counted: 4 })
  })
})
