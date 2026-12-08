import { describe, expect, it } from 'vitest'
import { changePasswordError, registerPayload, resetRequestPayload } from './account'

describe('registerPayload', () => {
  const ok = { fullName: '  Awa Diallo ', username: ' awa.d ', password: 'motdepasse1', confirm: 'motdepasse1' }

  it('nettoie les champs et ne transmet ni confirmation ni rôle', () => {
    expect(registerPayload(ok)).toEqual({
      ok: true,
      value: { username: 'awa.d', full_name: 'Awa Diallo', password: 'motdepasse1' },
    })
  })

  it('refuse identifiant invalide, nom vide et confirmation différente', () => {
    const r = registerPayload({ fullName: ' ', username: 'a b', password: 'motdepasse1', confirm: 'autre-mdp' })
    expect(r.ok).toBe(false)
    if (!r.ok) expect(Object.keys(r.errors).sort()).toEqual(['fullName', 'password', 'username'])
  })

  it('refuse un mot de passe trop court', () => {
    const r = registerPayload({ ...ok, password: 'court', confirm: 'court' })
    expect(r.ok).toBe(false)
  })
})

describe('resetRequestPayload', () => {
  it('omet un message vide', () => {
    expect(resetRequestPayload(' vendeur ', '  ')).toEqual({ ok: true, value: { username: 'vendeur' } })
  })

  it('garde le message et borne sa longueur', () => {
    expect(resetRequestPayload('v', ' urgent ')).toEqual({ ok: true, value: { username: 'v', message: 'urgent' } })
    expect(resetRequestPayload('v', 'x'.repeat(501)).ok).toBe(false)
    expect(resetRequestPayload('', '').ok).toBe(false)
  })
})

describe('changePasswordError', () => {
  it('exige un nouveau mot de passe différent', () => {
    expect(changePasswordError('temporaire1', 'temporaire1', 'temporaire1')).toMatch(/différent/)
    expect(changePasswordError('temporaire1', 'personnel99', 'personnel99')).toBeNull()
    expect(changePasswordError('temporaire1', 'personnel99', 'personnel98')).toMatch(/diffèrent/)
  })
})
