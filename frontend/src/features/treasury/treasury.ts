import { addDecimal, compareDecimal, parseAmountInput } from '../../lib/money'

export const MOVEMENT_LABEL: Record<string, string> = {
  session_open: 'Fond de caisse',
  session_close: 'Clôture de caisse',
  cash_in: 'Apport en caisse',
  cash_out: 'Retrait de caisse',
  transfer_out: 'Versement sortant',
  transfer_in: 'Versement entrant',
  expense: 'Dépense',
  expense_reversal: 'Dépense annulée',
  bank_in: 'Entrée bancaire',
  bank_out: 'Sortie bancaire',
  adjustment: 'Ajustement',
}

export type Result<T> = { value: T } | { error: string }

const AMOUNT_ERROR = 'Montant supérieur à 0, 4 décimales au plus.'

/** Montant strictement positif, normalisé (espaces ignorés, virgule acceptée). */
function positive(v: string): string | null {
  const a = parseAmountInput(v)
  return a !== null && compareDecimal(a, '0') > 0 ? a : null
}

export interface TransferForm {
  from: string
  to: string
  amount: string
  reference: string
  notes: string
}

export function transferPayload(f: TransferForm, key: string): Result<Record<string, string>> {
  if (!f.from || !f.to || f.from === f.to) return { error: 'Choisissez deux comptes différents.' }
  const amount = positive(f.amount)
  if (!amount) return { error: AMOUNT_ERROR }
  const value: Record<string, string> = { idempotency_key: key, from_account_id: f.from, to_account_id: f.to, amount }
  if (f.reference.trim()) value.reference = f.reference.trim()
  if (f.notes.trim()) value.notes = f.notes.trim()
  return { value }
}

export interface ExpenseForm {
  categoryId: string
  amount: string
  payee: string
  reason: string
  receiptRef: string
  /** Vide = coffre du dépôt. */
  accountId: string
}

export function expensePayload(f: ExpenseForm, key: string): Result<Record<string, string>> {
  if (!f.categoryId) return { error: 'Choisissez une catégorie.' }
  const amount = positive(f.amount)
  if (!amount) return { error: AMOUNT_ERROR }
  if (!f.payee.trim()) return { error: 'Bénéficiaire requis.' }
  if (!f.reason.trim()) return { error: 'Motif requis.' }
  const value: Record<string, string> = {
    idempotency_key: key,
    category_id: f.categoryId,
    amount,
    payee: f.payee.trim(),
    reason: f.reason.trim(),
  }
  if (f.receiptRef.trim()) value.receipt_ref = f.receiptRef.trim()
  if (f.accountId) value.account_id = f.accountId
  return { value }
}

/** `opening` : solde d'ouverture d'un compte sans aucun mouvement (journal AN). */
export type EntryKind = 'bank_in' | 'bank_out' | 'adjustment' | 'opening'

export interface EntryForm {
  kind: EntryKind
  amount: string
  reason: string
}

/**
 * Banque : montant > 0 ; ajustement : signé (préfixe « - » pour diminuer), non nul ;
 * solde d'ouverture : > 0, motif facultatif.
 */
export function entryPayload(
  f: EntryForm,
  key: string,
): Result<{ idempotency_key: string; kind: EntryKind; amount: string; reason?: string }> {
  const raw = f.amount.replace(/[\s  ]/g, '')
  const negative = f.kind === 'adjustment' && raw.startsWith('-')
  const amount = positive(negative ? raw.slice(1) : raw)
  if (!amount) return { error: AMOUNT_ERROR }
  if (f.kind === 'opening') {
    const value: { idempotency_key: string; kind: EntryKind; amount: string; reason?: string } = { idempotency_key: key, kind: f.kind, amount }
    if (f.reason.trim()) value.reason = f.reason.trim()
    return { value }
  }
  if (!f.reason.trim()) return { error: 'Motif requis.' }
  return { value: { idempotency_key: key, kind: f.kind, amount: negative ? `-${amount}` : amount, reason: f.reason.trim() } }
}

export function totalBalance(accounts: { balance: string }[]): string {
  return accounts.reduce((t, a) => addDecimal(t, a.balance), '0')
}
