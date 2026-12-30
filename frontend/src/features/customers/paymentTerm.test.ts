import { describe, expect, it } from 'vitest'
import { termPayload } from './paymentTerm'

describe('termPayload', () => {
  it('vide = aucun suivi d’échéance', () => {
    expect(termPayload('')).toEqual({ ok: true, days: null })
    expect(termPayload('  ')).toEqual({ ok: true, days: null })
  })

  it('accepte les entiers de 0 à 3650 jours', () => {
    expect(termPayload('0')).toEqual({ ok: true, days: 0 })
    expect(termPayload(' 30 ')).toEqual({ ok: true, days: 30 })
    expect(termPayload('3650')).toEqual({ ok: true, days: 3650 })
  })

  it('refuse les décimaux, négatifs, texte et hors bornes', () => {
    for (const bad of ['1.5', '-3', 'dix', '3651', '99999']) {
      expect(termPayload(bad)).toEqual({ ok: false, reason: 'invalid' })
    }
  })
})
