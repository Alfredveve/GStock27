import type { WalkIn } from '../../api/types'

/** Chiffres du téléphone : même clé que le serveur (fiche de passage retrouvée par numéro). */
export function walkInDigits(phone: string): string {
  return phone.replace(/\D/g, '')
}

/** Message d'erreur du téléphone d'un client de passage, `null` si valide (6 à 15 chiffres). */
export function walkInError(phone: string): string | null {
  const t = phone.trim()
  if (t === '') return 'Téléphone obligatoire pour un client de passage.'
  const digits = walkInDigits(t)
  if (!/^[0-9 +().-]*$/.test(t) || digits.length < 6 || digits.length > 15) {
    return 'Téléphone : 6 à 15 chiffres.'
  }
  return null
}

/** Corps `walk_in` envoyé avec la vente ; le nom est facultatif. */
export function walkInPayload(phone: string, name: string): WalkIn {
  const n = name.trim().slice(0, 200)
  return { phone: walkInDigits(phone), ...(n ? { name: n } : {}) }
}
