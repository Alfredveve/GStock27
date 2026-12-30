import type { AdjustmentInput, StockSort } from '../../api/queries'
import type { StockBalance, StockMovementType } from '../../api/types'
import { formatInt, parseAmountInput } from '../../lib/money'

export const MAX_LINE_QTY = 1_000_000

export const MOVEMENT_LABEL: Record<StockMovementType, string> = {
  adjustment: 'Ajustement',
  unpack: 'Déconditionnement',
  receipt: 'Réception',
  sale: 'Vente',
  sale_cancel: 'Annulation de vente',
  sale_return: 'Retour de vente',
  transfer_out: 'Transfert sortant',
  transfer_in: 'Transfert entrant',
  inventory: 'Inventaire',
}

/** « 9 × casier · 12 × bouteille » (soldes non nuls, du plus grand au plus petit). */
export function breakdown(balances: StockBalance[]): string {
  // Solde négatif (vendu hors ligne sans stock) : vrai signe moins.
  const qty = (n: number) => (n < 0 ? `\u2212${formatInt(-n)}` : formatInt(n))
  const parts = balances.filter((b) => b.quantity !== 0).map((b) => `${qty(b.quantity)} × ${b.name}`)
  return parts.length ? parts.join(' · ') : 'Rupture'
}

/** Clic sur l'en-tête de date : récent d'abord, puis ancien d'abord, puis retour au tri par nom. */
export function nextSort(s: StockSort): StockSort {
  return s === 'name' ? 'updated_desc' : s === 'updated_desc' ? 'updated_asc' : 'name'
}

/** Pluriel simple du nom d'un conditionnement (« carton » → « cartons », « bouteille » → « bouteilles »). */
export function plural(name: string, n: number): string {
  return n === 1 || /[sxz]$/.test(name) ? name : `${name}s`
}

/** « 2 cartons, 1 casier et 9 bouteilles » (quantités non nulles) ; `empty` sinon. */
export function quantityText(rows: Pick<StockBalance, 'name' | 'quantity'>[], empty = 'Rupture'): string {
  const parts = rows
    .filter((b) => b.quantity !== 0)
    .map((b) => {
      const abs = Math.abs(b.quantity)
      const label = `${formatInt(abs)} ${plural(b.name, abs)}`
      return b.quantity < 0 ? `\u2212${label}` : label
    })
  if (parts.length === 0) return empty
  if (parts.length === 1) return parts[0]
  return `${parts.slice(0, -1).join(', ')} et ${parts[parts.length - 1]}`
}

/** Entier ≥ 0 saisi (espaces tolérés) ; `''` = null ; invalide = undefined. */
export function parseCount(v: string): number | null | undefined {
  const s = v.replace(/[\s ]/g, '')
  if (s === '') return null
  if (!/^\d{1,9}$/.test(s)) return undefined
  return Number(s)
}

export interface AdjustLineForm {
  /** Clé React stable. */
  key: string
  productName: string
  packagingId: string
  direction: 'in' | 'out'
  quantity: string
  /** Coût d'un conditionnement (entrées seulement) ; vide = CUMP courant. */
  unitCost: string
}

export type AdjustResult =
  | { ok: true; value: Omit<AdjustmentInput, 'idempotency_key'> }
  | { ok: false; errors: Record<string, string> }

/** Contrôles identiques au serveur : motif requis, quantité 1..1 000 000, coût ≥ 0 (4 déc.) sur entrée. */
export function adjustPayload(lines: AdjustLineForm[], reason: string): AdjustResult {
  const errors: Record<string, string> = {}
  const r = reason.trim()
  if (!r) errors.reason = 'Motif requis.'
  else if (r.length > 255) errors.reason = '255 caractères maximum.'
  if (lines.length === 0) errors.lines = 'Ajoutez au moins un produit.'
  const out: AdjustmentInput['lines'] = []
  lines.forEach((l, i) => {
    const q = parseCount(l.quantity)
    if (q == null || q === 0 || q > MAX_LINE_QTY) {
      errors[`qty-${i}`] = `Quantité entière de 1 à ${formatInt(MAX_LINE_QTY)}.`
      return
    }
    const line: AdjustmentInput['lines'][number] = {
      packaging_id: l.packagingId,
      quantity: l.direction === 'in' ? q : -q,
    }
    if (l.direction === 'in' && l.unitCost.trim()) {
      const c = parseAmountInput(l.unitCost, 4) // coût de valorisation unitaire
      if (c == null) {
        errors[`cost-${i}`] = 'Coût invalide (4 décimales max).'
        return
      }
      line.unit_cost = c
    }
    out.push(line)
  })
  return Object.keys(errors).length ? { ok: false, errors } : { ok: true, value: { reason: r, lines: out } }
}
