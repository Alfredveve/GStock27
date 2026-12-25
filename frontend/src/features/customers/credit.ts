import type { Customer } from '../../api/types'
import { compareDecimal, parseAmountInput, subtractDecimal } from '../../lib/money'

/** Encours : dû (> 0), avoir (solde négatif), crédit encore disponible sous le plafond. */
export function creditStatus(c: Pick<Customer, 'balance' | 'credit_limit'>) {
  const due = compareDecimal(c.balance, '0') > 0 ? c.balance : '0'
  const advance = compareDecimal(c.balance, '0') < 0 ? (subtractDecimal('0', c.balance) ?? '0') : '0'
  const left = subtractDecimal(c.credit_limit, due) ?? '0'
  const available = compareDecimal(left, '0') > 0 ? left : '0'
  return { due, advance, available, overLimit: compareDecimal(due, c.credit_limit) > 0 }
}

export type PaymentCheck =
  | { ok: true; amount: string; remaining: string }
  | { ok: false; reason: 'invalid' | 'zero' | 'exceeds' }

/** Règlement : montant > 0, 4 décimales max, ≤ solde dû (règle serveur). */
export function checkPayment(input: string, balance: string): PaymentCheck {
  const amount = parseAmountInput(input)
  if (amount === null) return { ok: false, reason: 'invalid' }
  if (compareDecimal(amount, '0') <= 0) return { ok: false, reason: 'zero' }
  if (compareDecimal(amount, balance) > 0) return { ok: false, reason: 'exceeds' }
  return { ok: true, amount, remaining: subtractDecimal(balance, amount) ?? '0' }
}

export interface CustomerForm {
  code: string
  name: string
  phone: string
  address: string
  creditLimit: string
  isActive: boolean
}

export const customerForm = (c?: Customer): CustomerForm => ({
  code: c?.code ?? '',
  name: c?.name ?? '',
  phone: c?.phone ?? '',
  address: c?.address ?? '',
  creditLimit: c?.credit_limit ?? '0',
  isActive: c?.is_active ?? true,
})

type Result = { ok: true; value: Record<string, unknown> } | { ok: false; errors: Record<string, string> }

/**
 * Création (`orig` absent) ou correctif minimal. Plafond, activation et changement de code
 * (auxiliaire comptable) réservés aux Admin/Superuser (le serveur renvoie 403 sinon) ;
 * téléphone/adresse vides = effacés.
 */
export function customerPayload(f: CustomerForm, manager: boolean, orig?: Customer): Result {
  const errors: Record<string, string> = {}
  if (!f.code.trim()) errors.code = 'Code requis'
  if (!f.name.trim()) errors.name = 'Nom requis'
  if (!f.phone.trim()) errors.phone = 'Téléphone requis (traçabilité des ventes)'
  const limit = parseAmountInput(f.creditLimit || '0')
  if (manager && limit === null) errors.creditLimit = 'Montant invalide (≥ 0, 4 décimales max)'
  if (Object.keys(errors).length) return { ok: false, errors }

  const out: Record<string, unknown> = {}
  const text = (key: string, v: string, before: string | null | undefined) => {
    const t = v.trim()
    if (orig ? t !== (before ?? '') : t !== '') out[key] = t
  }
  if (manager || !orig) text('code', f.code, orig?.code)
  text('name', f.name, orig?.name)
  text('phone', f.phone, orig?.phone)
  text('address', f.address, orig?.address)
  if (manager && limit !== null) {
    if (orig ? compareDecimal(limit, orig.credit_limit) !== 0 : compareDecimal(limit, '0') !== 0) {
      out.credit_limit = limit
    }
    if (orig && f.isActive !== orig.is_active) out.is_active = f.isActive
  }
  return { ok: true, value: out }
}
