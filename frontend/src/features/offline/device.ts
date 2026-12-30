import { newUuid } from '../../lib/uuid'
/**
 * Identité locale de l'appareil : identifiant, libellé de poste de caisse (ex. `CAISSE2`) et
 * séquence des tickets hors ligne. Réglage propre à l'appareil (localStorage).
 */
const KEY = 'gstock27-device'
const LABEL = /^[A-Z0-9-]{1,12}$/

interface DeviceState {
  id: string
  label: string | null
  seq: number
}

export interface Device {
  id: string
  label: string | null
  /** Poste de caisse déclaré : session conservée entre deux ouvertures du navigateur. */
  isCashier: boolean
}

function read(): DeviceState {
  try {
    const raw = localStorage.getItem(KEY)
    if (raw) {
      const s = JSON.parse(raw) as Partial<DeviceState>
      if (typeof s.id === 'string' && s.id) {
        return {
          id: s.id,
          label: typeof s.label === 'string' && LABEL.test(s.label) ? s.label : null,
          seq: Number.isInteger(s.seq) && (s.seq ?? 0) >= 0 ? (s.seq as number) : 0,
        }
      }
    }
  } catch {
    // Stockage illisible : nouvel identifiant.
  }
  const fresh: DeviceState = { id: newUuid().replaceAll('-', ''), label: null, seq: 0 }
  write(fresh)
  return fresh
}

function write(s: DeviceState): void {
  localStorage.setItem(KEY, JSON.stringify(s))
}

export function getDevice(): Device {
  const s = read()
  return { id: s.id, label: s.label, isCashier: s.label !== null }
}

export function isValidCashierLabel(label: string): boolean {
  return LABEL.test(label)
}

/** Déclare (libellé) ou retire (`null`) le poste de caisse. */
export function setCashierDevice(label: string | null): void {
  if (label !== null && !LABEL.test(label)) {
    throw new Error('Libellé : 1 à 12 caractères A-Z, 0-9 ou tiret')
  }
  write({ ...read(), label })
}

/**
 * Prochaine référence de ticket hors ligne (séquence persistée) : `HL-<poste>-<appareil>-0001`
 * sur un poste déclaré, sinon `HL-<appareil>-0001`. Le fragment d'identifiant d'appareil évite
 * qu'un libellé partagé ou redéclaré après effacement des données reproduise une référence
 * déjà connue du serveur (unique par dépôt), ce qui ferait refuser une vente encaissée.
 */
export function nextOfflineRef(): string {
  const s = read()
  const seq = s.seq + 1
  write({ ...s, seq })
  const tag = s.id.slice(0, s.label ? 4 : 6).toUpperCase()
  const who = s.label ? `${s.label}-${tag}` : tag
  return `HL-${who}-${String(seq).padStart(4, '0')}`
}
