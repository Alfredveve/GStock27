import { describe, expect, it } from 'vitest'
import { walkInDigits, walkInError, walkInPayload } from './walkIn'

describe('client de passage', () => {
  it('ramène le téléphone aux chiffres', () => {
    expect(walkInDigits('+225 07 00 00 01')).toBe('22507000001')
  })

  it('refuse un téléphone absent, trop court ou avec des lettres', () => {
    expect(walkInError('')).not.toBeNull()
    expect(walkInError('12345')).not.toBeNull()
    expect(walkInError('abc123456')).not.toBeNull()
    expect(walkInError('1'.repeat(16))).not.toBeNull()
  })

  it('accepte 6 à 15 chiffres avec séparateurs usuels', () => {
    expect(walkInError('+225 07 00 00 01')).toBeNull()
    expect(walkInError('123456')).toBeNull()
  })

  it('envoie les chiffres et un nom seulement s\'il est renseigné', () => {
    expect(walkInPayload(' +225 07 00 00 01 ', '  Awa  ')).toEqual({ phone: '22507000001', name: 'Awa' })
    expect(walkInPayload('22507000001', '   ')).toEqual({ phone: '22507000001' })
  })
})
