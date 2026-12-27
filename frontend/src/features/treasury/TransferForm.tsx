import { useState } from 'react'
import { useTreasuryTransfer } from '../../api/queries'
import type { TreasuryAccount } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { Field, input } from './fields'
import { transferPayload, type TransferForm as Form } from './treasury'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const newKey = () => `versement-${newUuid()}`
const label = (a: TreasuryAccount) => `${a.name} (${formatMoney(a.balance)})`

/** Versement coffre → banque (`toBank`) ou banque → coffre. */
export function TransferForm({
  accounts,
  safe,
  toBank,
  onDone,
}: {
  accounts: TreasuryAccount[]
  safe: TreasuryAccount
  toBank: boolean
  onDone: () => void
}) {
  const banks = accounts.filter((a) => a.kind === 'bank' && a.is_active)
  const transfer = useTreasuryTransfer()
  const [key, setKey] = useState(newKey)
  const [bank, setBank] = useState(banks[0]?.id ?? '')
  const [f, setF] = useState({ amount: '', reference: '', notes: '' })
  const [error, setError] = useState('')
  const set = (p: Partial<typeof f>) => {
    setF({ ...f, ...p })
    setKey(newKey())
  }
  if (banks.length === 0) return <p className="text-sm text-slate-600">Aucun compte bancaire actif : l'Admin doit en créer un.</p>
  const form: Form = { from: toBank ? safe.id : bank, to: toBank ? bank : safe.id, ...f }
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        const r = transferPayload(form, key)
        if ('error' in r) return setError(r.error)
        setError('')
        transfer.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <p className="text-sm text-slate-600">
        {toBank ? `Depuis ${label(safe)} vers le compte choisi.` : `Vers ${label(safe)} depuis le compte choisi.`}
      </p>
      <Field label="Compte bancaire">
        <select value={bank} onChange={(e) => (setBank(e.target.value), setKey(newKey()))} className={input}>
          {banks.map((b) => (
            <option key={b.id} value={b.id}>
              {label(b)}
            </option>
          ))}
        </select>
      </Field>
      <Field label="Montant">
        <MoneyInput value={f.amount} inputMode="decimal" onChange={(e) => set({ amount: e.target.value })} className={input} />
      </Field>
      <Field label="Référence du bordereau (facultatif)">
        <input value={f.reference} maxLength={100} onChange={(e) => set({ reference: e.target.value })} className={input} />
      </Field>
      <Field label="Notes (facultatif)">
        <input value={f.notes} maxLength={500} onChange={(e) => set({ notes: e.target.value })} className={input} />
      </Field>
      {error && <p className="text-sm text-red-700">{error}</p>}
      {transfer.isError && <ErrorBox message={errorMessage(transfer.error)} />}
      <FormActions>
        <Button type="submit" loading={transfer.isPending} className="min-h-12 sm:min-h-10">
          {toBank ? 'Verser à la banque' : 'Retirer de la banque'}
        </Button>
      </FormActions>
    </form>
  )
}
