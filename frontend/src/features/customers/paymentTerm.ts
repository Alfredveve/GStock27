export type TermCheck = { ok: true; days: number | null } | { ok: false; reason: 'invalid' }

/**
 * Délai de paiement saisi en jours : entier 0 à 3650 (règle serveur). Vide = aucun suivi d'échéance.
 */
export function termPayload(input: string): TermCheck {
  const t = input.trim()
  if (t === '') return { ok: true, days: null }
  if (!/^\d{1,4}$/.test(t)) return { ok: false, reason: 'invalid' }
  const days = Number(t)
  if (days > 3650) return { ok: false, reason: 'invalid' }
  return { ok: true, days }
}
