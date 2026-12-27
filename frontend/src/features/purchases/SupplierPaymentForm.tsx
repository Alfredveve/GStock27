import { useState } from 'react'
import { useSupplierPayment, type NonCreditMethod } from '../../api/queries'
import type { Supplier } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { PAYMENT_LABEL } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { CashOutAlert } from '../cash/CashOutAlert'
import { useCashOut } from '../cash/useCashOut'
import { checkPayment } from '../customers/credit'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const METHODS: NonCreditMethod[] = ['cash', 'mobile_money', 'card', 'bank_transfer']
const newKey = () => `reglement-fournisseur-${newUuid()}`
const REASON = {
  invalid: 'Montant invalide (4 décimales max).',
  zero: 'Le montant doit être positif.',
  exceeds: 'Supérieur au solde dû.',
} as const

/** Règlement d'une dette fournisseur ; clé d'idempotence renouvelée à chaque modification. */
export function SupplierPaymentForm({ supplier, onDone }: { supplier: Supplier; onDone: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const pay = useSupplierPayment(supplier.id)
  const [amount, setAmount] = useState(supplier.balance)
  const [method, setMethod] = useState<NonCreditMethod>('cash')
  const [reference, setReference] = useState('')
  const [key, setKey] = useState(newKey)
  const check = checkPayment(amount, supplier.balance)
  const cash = useCashOut(method === 'cash' && check.ok ? check.amount : '0')
  const change = <T,>(set: (v: T) => void) => (v: T) => {
    set(v)
    setKey(newKey())
    pay.reset()
  }
  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!check.ok || cash.blocked || !depotId) return
        pay.mutate(
          { idempotency_key: key, depot_id: depotId, method, amount: check.amount, reference: reference.trim() || undefined },
          { onSuccess: onDone },
        )
      }}
    >
      <p className="text-sm text-slate-600">
        Dû au fournisseur : <strong className="tabular-nums">{formatMoney(supplier.balance)}</strong>
      </p>
      <label className="block text-sm font-medium">
        Montant
        <MoneyInput
          inputMode="decimal"
          value={amount}
          onChange={(e) => change(setAmount)(e.target.value)}
          aria-invalid={!check.ok}
          className="mt-1 block min-h-12 w-full rounded-lg border border-slate-300 px-3 text-right text-xl tabular-nums outline-brand-500 aria-invalid:border-red-400"
        />
      </label>
      {check.ok ? (
        <p className="text-sm text-slate-600">
          Reste dû après règlement : <span className="tabular-nums">{formatMoney(check.remaining)}</span>
        </p>
      ) : (
        <p className="text-sm text-red-600">{REASON[check.reason]}</p>
      )}
      <div role="radiogroup" aria-label="Moyen de paiement" className="grid grid-cols-2 gap-2">
        {METHODS.map((m) => (
          <button
            key={m}
            type="button"
            role="radio"
            aria-checked={method === m}
            onClick={() => change(setMethod)(m)}
            className={
              method === m
                ? 'min-h-11 rounded-lg bg-brand-600 px-3 text-sm text-white'
                : 'min-h-11 rounded-lg border border-slate-300 px-3 text-sm'
            }
          >
            {PAYMENT_LABEL[m]}
          </button>
        ))}
      </div>
      {method !== 'cash' && (
        <label className="block text-sm font-medium">
          Référence (transaction, chèque…)
          <input
            value={reference}
            maxLength={100}
            onChange={(e) => change(setReference)(e.target.value)}
            className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
          />
        </label>
      )}
      <CashOutAlert amount={check.ok ? check.amount : '0'} check={cash} />
      {pay.isError && <ErrorBox message={errorMessage(pay.error)} />}
      <FormActions>
        <Button type="submit" loading={pay.isPending} disabled={!check.ok || cash.blocked} className="min-h-12 sm:min-h-10">
          Enregistrer le règlement
        </Button>
      </FormActions>
    </form>
  )
}
