/** Dates saisies au format `YYYY-MM-DD` (jours inclus), vides = non borné. */
export interface DateRangeValue {
  from: string
  to: string
}

export const NO_RANGE: DateRangeValue = { from: '', to: '' }

/** Début et fin invalides : début après fin (le serveur exige from < to). */
export const isBadRange = (r: DateRangeValue) => r.from !== '' && r.to !== '' && r.from > r.to

/** Début (minuit local) du jour `YYYY-MM-DD`, décalé de `plusDays` jours. */
function dayStart(ymd: string, plusDays = 0): string {
  const [y, m, d] = ymd.split('-').map(Number)
  return new Date(y, m - 1, d + plusDays).toISOString()
}

/**
 * Bornes ISO à envoyer au serveur : `from` inclus, `to` exclusif (lendemain du dernier jour).
 * Période invalide = aucune borne (le message d'erreur du filtre explique pourquoi).
 */
export function rangeBounds(r: DateRangeValue): { from?: string; to?: string } {
  if (isBadRange(r)) return {}
  return {
    from: r.from ? dayStart(r.from) : undefined,
    to: r.to ? dayStart(r.to, 1) : undefined,
  }
}
