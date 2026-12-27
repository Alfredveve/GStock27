import { useState } from 'react'
import { useTreasuryEntry, useTreasuryMovements } from '../../api/queries'
import type { TreasuryAccount } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { Field, input } from './fields'
import { entryPayload, type EntryForm as Form, type EntryKind } from './treasury'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const newKey = () => `tresorerie-${newUuid()}`

/** Admin : ajustement (solde initial, écart) ou opération bancaire manuelle. */
export function EntryForm({ account, onDone }: { account: TreasuryAccount; onDone: () => void }) {
  const entry = useTreasuryEntry(account.id)
  // Solde d'ouverture (journal AN) proposé tant que le compte n'a aucun mouvement.
  const movements = useTreasuryMovements(account.id)
  const fresh = movements.data?.pages[0]?.items.length === 0
  const kinds: [EntryKind, string][] = [
    ...(fresh ? ([['opening', "Solde d'ouverture (reprise)"]] as [EntryKind, string][]) : []),
    ...((account.kind === 'bank'
      ? [
          ['bank_in', 'Entrée (virement reçu…)'],
          ['bank_out', 'Sortie (frais, prélèvement…)'],
          ['adjustment', 'Ajustement'],
        ]
      : [['adjustment', 'Ajustement (écart de comptage)']]) as [EntryKind, string][]),
  ]
  const [key, setKey] = useState(newKey)
  const [f, setF] = useState<Form>({ kind: kinds[0][0], amount: '', reason: '' })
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
        const r = entryPayload(f, key)
        if ('error' in r) return setError(r.error)
        setError('')
        entry.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <p className="text-sm text-slate-600">
        {account.name} : solde actuel {formatMoney(account.balance)}.
      </p>
      <Field label="Opération">
        <select value={f.kind} onChange={(e) => set({ kind: e.target.value as EntryKind })} className={input}>
          {kinds.map(([k, l]) => (
            <option key={k} value={k}>
              {l}
            </option>
          ))}
        </select>
      </Field>
      <Field label={f.kind === 'adjustment' ? 'Montant (préfixe « - » pour diminuer)' : 'Montant'}>
        <MoneyInput value={f.amount} inputMode="decimal" onChange={(e) => set({ amount: e.target.value })} className={input} />
      </Field>
      <Field label={f.kind === 'opening' ? 'Motif (facultatif)' : 'Motif'}>
        <input value={f.reason} maxLength={255} onChange={(e) => set({ reason: e.target.value })} className={input} />
      </Field>
      {error && <p className="text-sm text-red-700">{error}</p>}
      {entry.isError && <ErrorBox message={errorMessage(entry.error)} />}
      <FormActions>
        <Button type="submit" loading={entry.isPending} className="min-h-12 sm:min-h-10">
          Enregistrer
        </Button>
      </FormActions>
    </form>
  )
}
