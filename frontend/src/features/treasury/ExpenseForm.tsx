import { useState } from 'react'
import { useCreateExpense, useExpenseCategories, useTreasuryAccounts } from '../../api/queries'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { Field, input } from './fields'
import { expensePayload, type ExpenseForm as Form } from './treasury'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const newKey = () => `depense-${newUuid()}`

export function ExpenseForm({ onDone }: { onDone: (id: string) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const categories = useExpenseCategories().data?.filter((c) => c.is_active) ?? []
  const accounts = useTreasuryAccounts().data ?? []
  const safe = accounts.find((a) => a.kind === 'safe' && a.depot_id === depotId)
  const banks = accounts.filter((a) => a.kind === 'bank' && a.is_active)
  const create = useCreateExpense(depotId)
  const [key, setKey] = useState(newKey)
  const [f, setF] = useState<Form>({ categoryId: '', amount: '', payee: '', reason: '', receiptRef: '', accountId: '' })
  const [error, setError] = useState('')
  const set = (p: Partial<Form>) => {
    setF({ ...f, ...p })
    setKey(newKey())
  }
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        const r = expensePayload(f, key)
        if ('error' in r) return setError(r.error)
        setError('')
        create.mutate(r.value, { onSuccess: (x) => onDone(x.id) })
      }}
    >
      <Field label="Catégorie">
        <select value={f.categoryId} onChange={(e) => set({ categoryId: e.target.value })} className={input}>
          <option value="">Choisir…</option>
          {categories.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </select>
      </Field>
      <Field label="Montant">
        <MoneyInput value={f.amount} inputMode="decimal" onChange={(e) => set({ amount: e.target.value })} className={input} />
      </Field>
      <Field label="Bénéficiaire">
        <input value={f.payee} maxLength={120} onChange={(e) => set({ payee: e.target.value })} className={input} />
      </Field>
      <Field label="Motif">
        <input value={f.reason} maxLength={255} onChange={(e) => set({ reason: e.target.value })} className={input} />
      </Field>
      <Field label="N° de reçu (facultatif)">
        <input value={f.receiptRef} maxLength={60} onChange={(e) => set({ receiptRef: e.target.value })} className={input} />
      </Field>
      <Field label="Payé depuis">
        <select value={f.accountId} onChange={(e) => set({ accountId: e.target.value })} className={input}>
          <option value="">{safe ? `${safe.name} (${formatMoney(safe.balance)})` : 'Coffre du dépôt'}</option>
          {banks.map((b) => (
            <option key={b.id} value={b.id}>
              {b.name} ({formatMoney(b.balance)})
            </option>
          ))}
        </select>
      </Field>
      {error && <p className="text-sm text-red-700">{error}</p>}
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} className="min-h-12 sm:min-h-10">
          Enregistrer la dépense
        </Button>
      </FormActions>
    </form>
  )
}
