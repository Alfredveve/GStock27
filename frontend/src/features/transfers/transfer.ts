import type { CreateTransferInput } from '../../api/queries'
import type { Packaging } from '../../api/types'
import { parseCount } from '../stock/stock'

export const MAX_LINES = 200
export const MAX_LINE_QTY = 1_000_000

export interface TransferLineForm {
  key: string
  productId: string
  productName: string
  packagings: Packaging[]
  packagingId: string
  quantity: string
}

export type TransferResult =
  | { ok: true; value: Omit<CreateTransferInput, 'idempotency_key'> }
  | { ok: false; errors: Record<string, string> }

/** Mêmes règles que le serveur : destination ≠ source, 1..200 lignes, quantités 1..1 000 000. */
export function transferPayload(sourceId: string, destId: string, lines: TransferLineForm[], notes: string): TransferResult {
  const errors: Record<string, string> = {}
  if (!destId) errors.dest = 'Dépôt de destination requis.'
  else if (destId === sourceId) errors.dest = 'La destination doit différer du dépôt courant.'
  if (lines.length === 0) errors.lines = 'Ajoutez au moins un produit.'
  else if (lines.length > MAX_LINES) errors.lines = `${MAX_LINES} lignes maximum.`
  const out: CreateTransferInput['lines'] = []
  lines.forEach((l, i) => {
    const q = parseCount(l.quantity)
    if (q == null || q === 0 || q > MAX_LINE_QTY) errors[`qty-${i}`] = 'Quantité entière de 1 à 1 000 000.'
    else out.push({ packaging_id: l.packagingId, quantity: q })
  })
  if (Object.keys(errors).length) return { ok: false, errors }
  const n = notes.trim()
  return { ok: true, value: { dest_depot_id: destId, lines: out, ...(n ? { notes: n } : {}) } }
}
