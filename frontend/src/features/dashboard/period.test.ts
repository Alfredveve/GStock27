import { describe, expect, it } from 'vitest'
import { change, chartRange, daysOf, previousRange, rangeFor } from './period'

// Dates locales : les assertions comparent des dates locales, quel que soit le fuseau de la machine.
const now = new Date(2026, 2, 31, 15, 30) // 31 mars 2026, 15 h 30
const local = (iso: string) => {
  const d = new Date(iso)
  return [d.getFullYear(), d.getMonth() + 1, d.getDate(), d.getHours()]
}

describe('rangeFor', () => {
  it("aujourd'hui = minuit à minuit", () => {
    const r = rangeFor('today', now)
    expect(local(r.from)).toEqual([2026, 3, 31, 0])
    expect(local(r.to)).toEqual([2026, 4, 1, 0])
  })
  it('7 jours = aujourd’hui compris', () => {
    expect(local(rangeFor('7d', now).from)).toEqual([2026, 3, 25, 0])
  })
  it('mois en cours = depuis le 1er', () => {
    expect(local(rangeFor('month', now).from)).toEqual([2026, 3, 1, 0])
  })
})

describe('previousRange', () => {
  it('hier pour aujourd’hui', () => {
    const r = previousRange('today', now)
    expect(local(r.from)).toEqual([2026, 3, 30, 0])
    expect(local(r.to)).toEqual([2026, 3, 31, 0])
  })
  it('7 jours précédents, contigus et de même longueur', () => {
    const cur = rangeFor('7d', now)
    const prev = previousRange('7d', now)
    expect(prev.to).toBe(cur.from)
    expect(daysOf(prev)).toHaveLength(7)
  })
  it('30 jours précédents, contigus', () => {
    expect(previousRange('30d', now).to).toBe(rangeFor('30d', now).from)
    expect(daysOf(previousRange('30d', now))).toHaveLength(30)
  })
  it('mois : du 1er au même quantième, borné à la fin du mois précédent', () => {
    const r = previousRange('month', now) // 31 mars → 1er au 28 février inclus
    expect(local(r.from)).toEqual([2026, 2, 1, 0])
    expect(local(r.to)).toEqual([2026, 3, 1, 0])
    const mid = previousRange('month', new Date(2026, 2, 10)) // 10 mars → 1er au 10 février
    expect(local(mid.to)).toEqual([2026, 2, 11, 0])
  })
})

describe('chartRange et daysOf', () => {
  it("aujourd'hui → 7 jours de contexte", () => {
    expect(daysOf(chartRange('today', now))).toHaveLength(7)
  })
  it('jours locaux dans l’ordre, sans trou', () => {
    expect(daysOf(rangeFor('7d', now))).toEqual([
      '2026-03-25',
      '2026-03-26',
      '2026-03-27',
      '2026-03-28',
      '2026-03-29',
      '2026-03-30',
      '2026-03-31',
    ])
  })
})

describe('change', () => {
  it('hausse, baisse, arrondi', () => {
    expect(change('150', '100')).toBe(50)
    expect(change('75', '100')).toBe(-25)
    expect(change('100.4', '100')).toBe(0)
  })
  it('pas de base de comparaison', () => {
    expect(change('100', '0')).toBeNull()
  })
  it('base négative (marge) : sens lu sur la valeur absolue', () => {
    expect(change('-50', '-100')).toBe(50)
  })
})
