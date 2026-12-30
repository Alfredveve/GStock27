import { chartNumber } from '../../lib/money'

export type Preset = 'today' | '7d' | '30d' | 'month'

export const PRESETS: { id: Preset; label: string }[] = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
  { id: 'month', label: 'Ce mois' },
]

export const PERIOD_TEXT: Record<Preset, string> = {
  today: "aujourd'hui",
  '7d': '7 derniers jours',
  '30d': '30 derniers jours',
  month: 'mois en cours',
}

export const PREVIOUS_TEXT: Record<Preset, string> = {
  today: 'hier',
  '7d': 'les 7 jours précédents',
  '30d': 'les 30 jours précédents',
  month: 'la même période du mois dernier',
}

/** Période locale `[from, to[` (minuit local), en ISO UTC pour l'API. */
export interface Range {
  from: string
  to: string
}

function startOfDay(d: Date): Date {
  const x = new Date(d)
  x.setHours(0, 0, 0, 0)
  return x
}

function addDays(d: Date, n: number): Date {
  const x = new Date(d)
  x.setDate(x.getDate() + n)
  return x
}

function iso(from: Date, to: Date): Range {
  return { from: from.toISOString(), to: to.toISOString() }
}

/** Période affichée pour un préréglage, jusqu'à la fin du jour courant. */
export function rangeFor(preset: Preset, now = new Date()): Range {
  const today = startOfDay(now)
  const tomorrow = addDays(today, 1)
  switch (preset) {
    case 'today':
      return iso(today, tomorrow)
    case '7d':
      return iso(addDays(today, -6), tomorrow)
    case '30d':
      return iso(addDays(today, -29), tomorrow)
    case 'month':
      return iso(new Date(today.getFullYear(), today.getMonth(), 1), tomorrow)
  }
}

/**
 * Période de comparaison de même longueur, juste avant. Mois en cours : du 1er au même
 * quantième du mois précédent (borné à sa fin), pour comparer des durées équivalentes.
 */
export function previousRange(preset: Preset, now = new Date()): Range {
  const today = startOfDay(now)
  switch (preset) {
    case 'today':
      return iso(addDays(today, -1), today)
    case '7d':
      return iso(addDays(today, -13), addDays(today, -6))
    case '30d':
      return iso(addDays(today, -59), addDays(today, -29))
    case 'month': {
      const start = new Date(today.getFullYear(), today.getMonth() - 1, 1)
      const lastDay = new Date(today.getFullYear(), today.getMonth(), 0).getDate()
      const end = new Date(today.getFullYear(), today.getMonth() - 1, Math.min(today.getDate(), lastDay) + 1)
      return iso(start, end)
    }
  }
}

/** Période du graphique par jour : au moins 7 jours, pour qu'« aujourd'hui » ait un contexte. */
export function chartRange(preset: Preset, now = new Date()): Range {
  return preset === 'today' ? rangeFor('7d', now) : rangeFor(preset, now)
}

/** Jours locaux `AAAA-MM-JJ` de la période, dans l'ordre (les jours sans vente y figurent). */
export function daysOf(r: Range): string[] {
  const out: string[] = []
  const end = new Date(r.to)
  for (let d = new Date(r.from); d < end; d = addDays(d, 1)) {
    const m = String(d.getMonth() + 1).padStart(2, '0')
    const day = String(d.getDate()).padStart(2, '0')
    out.push(`${d.getFullYear()}-${m}-${day}`)
  }
  return out
}

/**
 * Évolution en % arrondie à l'unité, pour l'affichage seulement. `null` si la période
 * précédente est nulle (pas de base de comparaison).
 */
export function change(current: string, previous: string): number | null {
  const p = chartNumber(previous)
  if (p === 0) return null
  return Math.round(((chartNumber(current) - p) / Math.abs(p)) * 100)
}
