import type { InventoryLine } from '../../api/types'
import { parseCount } from '../stock/stock'

export const MAX_COUNT = 10_000_000
export const MAX_COUNT_LINES = 500

export type CountDrafts = Record<string, string>

export type CountResult =
  | { ok: true; lines: { packaging_id: string; counted_quantity: number }[] }
  | { ok: false; errors: Record<string, string> }

/**
 * Comptages à envoyer : seulement les saisies non vides qui diffèrent du dernier comptage
 * enregistré (une ressaisie re-fige le théorique côté serveur). 0 est un comptage valide.
 */
export function countPayload(drafts: CountDrafts, saved: Pick<InventoryLine, 'packaging_id' | 'counted_quantity'>[]): CountResult {
  const previous = new Map(saved.map((l) => [l.packaging_id, l.counted_quantity]))
  const errors: Record<string, string> = {}
  const lines: { packaging_id: string; counted_quantity: number }[] = []
  for (const [packagingId, raw] of Object.entries(drafts)) {
    const q = parseCount(raw)
    if (q === null) continue
    if (q === undefined || q > MAX_COUNT) {
      errors[packagingId] = 'Nombre entier positif.'
      continue
    }
    if (previous.get(packagingId) !== q) lines.push({ packaging_id: packagingId, counted_quantity: q })
  }
  if (Object.keys(errors).length) return { ok: false, errors }
  if (lines.length > MAX_COUNT_LINES) return { ok: false, errors: { _: `${MAX_COUNT_LINES} comptages maximum par envoi.` } }
  return { ok: true, lines }
}

/** Synthèse avant validation : lignes en écart (surplus / manquants) et lignes conformes. */
export function diffSummary(lines: Pick<InventoryLine, 'difference'>[]) {
  let surplus = 0
  let missing = 0
  let equal = 0
  for (const l of lines) {
    if (l.difference > 0) surplus++
    else if (l.difference < 0) missing++
    else equal++
  }
  return { surplus, missing, equal, counted: lines.length }
}
