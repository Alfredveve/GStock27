import { AlertTriangle } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useCashSession, useCustomerPayment } from '../../api/queries'
import type { Customer, PaymentMethod } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { PAYMENT_LABEL } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { checkPayment } from './credit'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

type Method = Exclude<PaymentMethod, 'credit'>
const METHODS: Method[] = ['cash', 'mobile_money', 'card', 'bank_transfer']
const newKey = () => `reglement-${newUuid()}`

const REASON = {
  invalid: 'Montant invalide (4 décimales max).',
  zero: 'Le montant doit être positif.',
  exceeds: 'Supérieur au solde dû.',
} as const

/**
 * Règlement d'une créance. Clé d'idempotence créée à l'ouverture et renouvelée seulement si
 * la saisie change : un nouvel essai après une erreur réseau ne double pas le règlement.
 */
export function PaymentForm({ customer, onDone }: { customer: Customer; onDone: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const pay = useCustomerPayment(customer.id)
  const session = useCashSession()
  const [amount, setAmount] = useState(customer.balance)
  const [method, setMethod] = useState<Method>('cash')
  const [reference, setReference] = useState('')
  const [key, setKey] = useState(newKey)
  const check = checkPayment(amount, customer.balance)
  const noSession = method === 'cash' && session.data === null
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
        if (!check.ok || noSession || !depotId) return
        pay.mutate(
          {
            idempotency_key: key,
            depot_id: depotId,
            method,
            amount: check.amount,
            reference: reference.trim() || undefined,
          },
          { onSuccess: onDone },
        )
      }}
    >
      <p className="text-sm text-slate-600">
        Solde dû : <strong className="tabular-nums">{formatMoney(customer.balance)}</strong>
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
      {noSession && (
        <p role="alert" className="flex gap-2 text-sm text-red-700">
          <AlertTriangle className="size-4 shrink-0" aria-hidden />
          <span>
            Un règlement en espèces entre dans votre caisse : ouvrez-la d'abord.{' '}
            <Link to="/pos" className="underline">
              Point de vente
            </Link>
          </span>
        </p>
      )}
      {pay.isError && <ErrorBox message={errorMessage(pay.error)} />}
      <FormActions>
        <Button type="submit" loading={pay.isPending} disabled={!check.ok || noSession} className="min-h-12 sm:min-h-10">
          Enregistrer le règlement
        </Button>
      </FormActions>
    </form>
  )
}
