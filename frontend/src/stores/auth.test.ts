import { beforeEach, describe, expect, it } from 'vitest'
import type { Me } from '../api/types'
import { setCashierDevice } from '../features/offline/device'
import { applyCashierDevice, useAuth } from './auth'

const me: Me = {
  id: 'u1',
  username: 'caisse',
  full_name: 'Caissier',
  role: 'staff',
  depot_ids: ['d1'],
  must_change_password: false,
}

beforeEach(() => {
  localStorage.clear()
  sessionStorage.clear()
  useAuth.getState().logout()
})

describe('auth storage', () => {
  it('cashier_device_persists_session_in_local_storage', () => {
    setCashierDevice('C1')
    useAuth.getState().login('jeton', 3600, me)
    expect(localStorage.getItem('gstock27-auth')).toContain('jeton')
    expect(sessionStorage.getItem('gstock27-auth') ?? '').not.toContain('jeton')
  })

  it('regular_device_uses_session_storage', () => {
    useAuth.getState().login('jeton', 3600, me)
    expect(sessionStorage.getItem('gstock27-auth')).toContain('jeton')
    expect(localStorage.getItem('gstock27-auth') ?? '').not.toContain('jeton')
  })

  it('toggling the cashier device migrates the session', () => {
    useAuth.getState().login('jeton', 3600, me)
    applyCashierDevice('C1')
    expect(localStorage.getItem('gstock27-auth')).toContain('jeton')
    expect(sessionStorage.getItem('gstock27-auth')).toBeNull()
    applyCashierDevice(null)
    expect(sessionStorage.getItem('gstock27-auth')).toContain('jeton')
    expect(localStorage.getItem('gstock27-auth')).toBeNull()
  })
})
