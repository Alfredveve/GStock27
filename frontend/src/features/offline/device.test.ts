import { beforeEach, describe, expect, it } from 'vitest'
import { getDevice, nextOfflineRef, setCashierDevice } from './device'

beforeEach(() => {
  localStorage.clear()
})

describe('device', () => {
  it('offline_ref_increments_and_persists', () => {
    setCashierDevice('CAISSE2')
    const tag = getDevice().id.slice(0, 4).toUpperCase()
    expect(nextOfflineRef()).toBe(`HL-CAISSE2-${tag}-0001`)
    expect(nextOfflineRef()).toBe(`HL-CAISSE2-${tag}-0002`)
    // Relecture depuis le stockage (rechargement de page).
    expect(getDevice().label).toBe('CAISSE2')
    expect(nextOfflineRef()).toBe(`HL-CAISSE2-${tag}-0003`)
  })

  it('offline_ref_never_repeats_after_site_data_wipe', () => {
    // Même libellé redéclaré après effacement des données : séquence repartie à 1, mais
    // nouvel identifiant d'appareil → référence différente (pas de collision serveur).
    setCashierDevice('CAISSE2')
    const first = nextOfflineRef()
    localStorage.clear()
    setCashierDevice('CAISSE2')
    expect(nextOfflineRef()).not.toBe(first)
  })

  it('uses device id prefix without label', () => {
    const ref = nextOfflineRef()
    expect(ref).toMatch(/^HL-[A-Z0-9]{6}-0001$/)
    expect(getDevice().isCashier).toBe(false)
  })

  it('cashier_label_validated', () => {
    expect(() => setCashierDevice('caisse 2')).toThrow()
    expect(() => setCashierDevice('TROP-LONG-LIBELLE')).toThrow()
    setCashierDevice('C1')
    expect(getDevice()).toMatchObject({ label: 'C1', isCashier: true })
    setCashierDevice(null)
    expect(getDevice()).toMatchObject({ label: null, isCashier: false })
  })
})
