import { describe, expect, it } from 'vitest'
import type { AdminUser, DepotDetail } from '../../api/types'
import { depotPayload, generateTemporaryPassword, passwordError, userPayload, type UserForm } from './admin'

const form = (o: Partial<UserForm>): UserForm => ({
  username: 'awa.k', fullName: ' Awa Koné ', password: 'secret-123', confirm: 'secret-123', role: 'staff', isActive: true, depotIds: ['d2', 'd1'], ...o,
})
const user: AdminUser = {
  id: 'u', username: 'awa.k', full_name: 'Awa Koné', role: 'staff', is_active: true, pending_approval: false, must_change_password: false, depot_ids: ['d1', 'd2'],
  last_login_at: null, created_at: '', updated_at: '',
}

describe('passwordError', () => {
  it('longueur et confirmation', () => {
    expect(passwordError('court', 'court')).toMatch(/8/)
    expect(passwordError('assez-long', 'autre-chose')).toMatch(/diffèrent/)
    expect(passwordError('assez-long', 'assez-long')).toBeNull()
  })
})

describe('userPayload', () => {
  it('création complète, admin sans dépôts', () => {
    expect(userPayload(form({}))).toEqual({
      ok: true,
      value: { username: 'awa.k', full_name: 'Awa Koné', password: 'secret-123', role: 'staff', depot_ids: ['d1', 'd2'] },
    })
    const a = userPayload(form({ role: 'admin', depotIds: [] }))
    expect(a.ok && a.value.depot_ids).toEqual([])
  })
  it('erreurs', () => {
    const r = userPayload(form({ username: 'a b', fullName: ' ', password: 'x', depotIds: [] }))
    expect(!r.ok && Object.keys(r.errors).sort()).toEqual(['depots', 'fullName', 'password', 'username'])
  })
  it('correctif minimal', () => {
    expect(userPayload(form({}), user)).toEqual({ ok: true, value: {} })
    expect(userPayload(form({ depotIds: ['d1'], isActive: false }), user)).toEqual({ ok: true, value: { is_active: false, depot_ids: ['d1'] } })
    expect(userPayload(form({ role: 'admin', depotIds: [] }), user)).toEqual({ ok: true, value: { role: 'admin' } })
    expect(userPayload(form({ role: 'superuser' }), user)).toEqual({ ok: true, value: { role: 'superuser', depot_ids: ['d1', 'd2'] } })
  })
})

describe('depotPayload', () => {
  const d: DepotDetail = { id: 'x', code: 'D1', name: 'Central', kind: 'depot', is_active: true, address: 'Rue 1', phone: null, created_at: '', updated_at: '' }
  it('création sans champs vides, correctif avec effacement', () => {
    expect(depotPayload({ code: ' D2 ', name: 'Marché', kind: 'magasin', address: '', phone: ' 0700 ', isActive: true })).toEqual({
      ok: true, value: { code: 'D2', name: 'Marché', kind: 'magasin', phone: '0700' },
    })
    expect(depotPayload({ code: 'D1', name: 'Central', kind: 'depot', address: 'Rue 1', phone: '', isActive: true }, d)).toEqual({ ok: true, value: {} })
    expect(depotPayload({ code: 'D1', name: 'Central', kind: 'depot', address: '', phone: '', isActive: false }, d)).toEqual({ ok: true, value: { address: '', is_active: false } })
    const ko = depotPayload({ code: '', name: '', kind: 'depot', address: '', phone: '', isActive: true })
    expect(!ko.ok && Object.keys(ko.errors).sort()).toEqual(['code', 'name'])
  })
})

describe('generateTemporaryPassword', () => {
  it('respecte la politique et évite les caractères ambigus', () => {
    for (let i = 0; i < 50; i++) {
      const pw = generateTemporaryPassword()
      expect(pw).toHaveLength(10)
      expect(passwordError(pw, pw)).toBeNull()
      expect(pw).not.toMatch(/[0O1lI]/)
    }
  })
})
