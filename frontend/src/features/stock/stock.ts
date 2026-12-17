import type { AdjustmentInput } from '../../api/queries'
import type { SoldBalance, StockBalance, StockMovementType } from '../../api/types'
import { formatInt, parseAmountInput } from '../../lib/money'

export const MAX_LINE_QTY = 1_000_000

/** Colonne « Unité » : toutes les unités de base (facteur 1) partagent la même colonne. */
export const UNIT_GROUP = 'unit'

export interface PackGroup {
  key: string
  label: string
}

type Qty = { name: string; units_per_package: number; quantity: number }

export function groupOf(row: { name: string; units_per_package: number }): PackGroup {
  return row.units_per_package === 1 ? { key: UNIT_GROUP, label: 'Unité' } : { key: row.name, label: row.name }
}

/** Colonnes par type de conditionnement : du plus grand au plus petit, l'unité en dernier. */
export function packGroups(items: { balances: StockBalance[]; sold: SoldBalance[] }[]): PackGroup[] {
  const found = new Map<string, { label: string; upp: number }>()
  for (const row of items.flatMap((s) => [...s.balances, ...s.sold])) {
    const g = groupOf(row)
    const cur = found.get(g.key)
    if (!cur || row.units_per_package > cur.upp) found.set(g.key, { label: g.label, upp: row.units_per_package })
  }
  return [...found.entries()]
    .sort((a, b) => b[1].upp - a[1].upp || a[1].label.localeCompare(b[1].label, 'fr'))
    .map(([key, v]) => ({ key, label: v.label }))
}

/** Somme d'un groupe ; `null` si le produit n'a aucune ligne dans ce groupe (conditionnement absent). */
export function groupSum(rows: Qty[], key: string): number | null {
  let total: number | null = null
  for (const r of rows) if (groupOf(r).key === key) total = (total ?? 0) + r.quantity
  return total
}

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

/** Pluriel simple du nom d'un conditionnement (« carton » → « cartons », « bouteille » → « bouteilles »). */
export function plural(name: string, n: number): string {
  return n === 1 || /[sxz]$/.test(name) ? name : `${name}s`
}

/** « 2 cartons, 1 casier et 9 bouteilles » (soldes non nuls) ; « Rupture » sinon. */
export function remainingText(balances: StockBalance[]): string {
  const parts = balances
    .filter((b) => b.quantity !== 0)
    .map((b) => {
      const abs = Math.abs(b.quantity)
      const label = `${formatInt(abs)} ${plural(b.name, abs)}`
      return b.quantity < 0 ? `\u2212${label}` : label
    })
  if (parts.length === 0) return 'Rupture'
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
