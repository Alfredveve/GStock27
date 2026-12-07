import type { ContainerOperationInput } from '../../api/queries'
import type { Container, ContainerMovementType } from '../../api/types'
import { addDecimal, compareDecimal, mulDecimalInt, parseAmountInput } from '../../lib/money'
import { parseCount } from '../stock/stock'

export type OperationType = ContainerOperationInput['movement_type']

export const OPERATION: Record<OperationType, { label: string; hint: string; party?: 'customer' | 'supplier'; manager?: boolean }> = {
  deposit_refund: { label: 'Remboursement de consigne', hint: 'Vides rapportés sans achat : consigne rendue en espèces depuis votre caisse.' },
  customer_out: { label: 'Prêt à un client', hint: 'Emballages confiés au client (ajoutés à ses emballages détenus).', party: 'customer' },
  customer_return: { label: 'Retour client', hint: 'Vides rendus par le client : sortis de son solde, ajoutés aux vides du dépôt.', party: 'customer' },
  supplier_in: { label: 'Réception fournisseur', hint: 'Emballages reçus hors achat (dus au fournisseur).', party: 'supplier', manager: true },
  supplier_return: { label: 'Retour au fournisseur', hint: 'Vides rendus au fournisseur : sortis du dépôt et de la dette en emballages.', party: 'supplier', manager: true },
  adjustment: { label: 'Ajustement', hint: 'Correction des vides du dépôt (quantité signée, motif obligatoire, journalisé).', manager: true },
}

export const MOVEMENT_LABEL: Record<ContainerMovementType, string> = {
  ...Object.fromEntries(Object.entries(OPERATION).map(([k, v]) => [k, v.label])),
  exchange: 'Échange en vente',
  sale_cancel: 'Annulation de vente',
} as Record<ContainerMovementType, string>

/** Entier signé (ajustement) : « -3 », « +2 », « 5 » ; vide = null ; invalide = undefined. */
export function parseSigned(v: string): number | null | undefined {
  const s = v.replace(/[\s ]/g, '').replace('−', '-')
  if (s === '') return null
  if (!/^[+-]?\d{1,9}$/.test(s)) return undefined
  return Number(s)
}

export interface OpLineForm {
  containerId: string
  quantity: string
}

export interface OperationForm {
  type: OperationType
  partyId: string
  reason: string
  reference: string
  lines: OpLineForm[]
}

export type OperationResult =
  | { ok: true; value: Omit<ContainerOperationInput, 'idempotency_key'>; refund: string }
  | { ok: false; errors: Record<string, string>; refund: string }

/** Consigne remboursée estimée : Σ quantité × prix de consigne courant (le serveur fait foi). */
export function refundAmount(lines: OpLineForm[], containers: Pick<Container, 'id' | 'deposit_price'>[]): string {
  const price = new Map(containers.map((c) => [c.id, c.deposit_price]))
  let total = '0'
  for (const l of lines) {
    const q = parseCount(l.quantity)
    const p = price.get(l.containerId)
    if (q && p) total = addDecimal(total, mulDecimalInt(p, q))
  }
  return total
}

export function operationPayload(f: OperationForm, containers: Pick<Container, 'id' | 'deposit_price'>[]): OperationResult {
  const meta = OPERATION[f.type]
  const refund = f.type === 'deposit_refund' ? refundAmount(f.lines, containers) : '0'
  const errors: Record<string, string> = {}
  if (meta.party && !f.partyId) errors.party = meta.party === 'customer' ? 'Client requis.' : 'Fournisseur requis.'
  const reason = f.reason.trim()
  if (f.type === 'adjustment' && !reason) errors.reason = 'Motif requis.'
  if (f.lines.length === 0) errors.lines = 'Au moins une ligne.'
  const seen = new Set<string>()
  const lines: ContainerOperationInput['lines'] = []
  f.lines.forEach((l, i) => {
    const q = f.type === 'adjustment' ? parseSigned(l.quantity) : parseCount(l.quantity)
    if (q == null || q === 0) errors[`qty-${i}`] = f.type === 'adjustment' ? 'Entier non nul (ex. -3).' : 'Entier positif.'
    else if (seen.has(l.containerId)) errors[`qty-${i}`] = 'Emballage en double.'
    else lines.push({ container_id: l.containerId, quantity: q })
    seen.add(l.containerId)
  })
  if (Object.keys(errors).length) return { ok: false, errors, refund }
  const reference = f.reference.trim()
  return {
    ok: true,
    refund,
    value: {
      movement_type: f.type,
      ...(meta.party === 'customer' ? { customer_id: f.partyId } : {}),
      ...(meta.party === 'supplier' ? { supplier_id: f.partyId } : {}),
      ...(reason ? { reason } : {}),
      ...(reference ? { reference } : {}),
      lines,
    },
  }
}

/** Fiche emballage : création ou correctif minimal (prix comparé en décimal exact). */
export function containerPayload(
  f: { code: string; name: string; price: string; isActive: boolean },
  orig?: Container,
): { ok: true; value: Record<string, unknown> } | { ok: false; errors: Record<string, string> } {
  const errors: Record<string, string> = {}
  if (!f.code.trim()) errors.code = 'Code requis'
  if (!f.name.trim()) errors.name = 'Nom requis'
  const price = parseAmountInput(f.price || '0')
  if (price === null) errors.price = 'Prix invalide (≥ 0, 4 décimales max)'
  if (Object.keys(errors).length || price === null) return { ok: false, errors }
  const out: Record<string, unknown> = {}
  if (!orig || f.code.trim() !== orig.code) out.code = f.code.trim()
  if (!orig || f.name.trim() !== orig.name) out.name = f.name.trim()
  if (orig ? compareDecimal(price, orig.deposit_price) !== 0 : true) out.deposit_price = price
  if (orig && f.isActive !== orig.is_active) out.is_active = f.isActive
  return { ok: true, value: out }
}
