import { useState } from 'react'
import { useExpenseCategories, useSaveBankAccount, useSaveExpenseCategory } from '../../api/queries'
import type { ExpenseCategory, TreasuryAccount } from '../../api/types'
import { Button, Card, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { input } from './fields'

function NewBank() {
  const save = useSaveBankAccount()
  const [f, setF] = useState({ name: '', bank_name: '', account_number: '' })
  return (
    <form
      className="grid gap-2 sm:grid-cols-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!f.name.trim()) return
        const body: Record<string, string> = { name: f.name.trim() }
        if (f.bank_name.trim()) body.bank_name = f.bank_name.trim()
        if (f.account_number.trim()) body.account_number = f.account_number.trim()
        save.mutate(body, { onSuccess: () => setF({ name: '', bank_name: '', account_number: '' }) })
      }}
    >
      <input aria-label="Nom du compte" placeholder="Nom du compte" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} className={input} />
      <input aria-label="Banque" placeholder="Banque" value={f.bank_name} onChange={(e) => setF({ ...f, bank_name: e.target.value })} className={input} />
      <input aria-label="Numéro" placeholder="Numéro" value={f.account_number} onChange={(e) => setF({ ...f, account_number: e.target.value })} className={input} />
      <Button type="submit" variant="secondary" loading={save.isPending} className="mt-1 min-h-11">
        Ajouter
      </Button>
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
    </form>
  )
}

function BankToggle({ account }: { account: TreasuryAccount }) {
  const save = useSaveBankAccount(account.id)
  return (
    <div className="flex items-center gap-2">
      <Button variant="ghost" loading={save.isPending} onClick={() => save.mutate({ is_active: !account.is_active })}>
        {account.is_active ? 'Désactiver' : 'Réactiver'}
      </Button>
      {save.isError && <span className="text-xs text-red-700">{errorMessage(save.error)}</span>}
    </div>
  )
}

function CategoryToggle({ c }: { c: ExpenseCategory }) {
  const save = useSaveExpenseCategory(c.id)
  return (
    <Button variant="ghost" loading={save.isPending} onClick={() => save.mutate({ is_active: !c.is_active })}>
      {c.is_active ? 'Désactiver' : 'Réactiver'}
    </Button>
  )
}

function NewCategory() {
  const save = useSaveExpenseCategory()
  const [name, setName] = useState('')
  return (
    <form
      className="flex gap-2"
      onSubmit={(e) => {
        e.preventDefault()
        if (name.trim()) save.mutate({ name: name.trim() }, { onSuccess: () => setName('') })
      }}
    >
      <input aria-label="Nouvelle catégorie" placeholder="Nouvelle catégorie" value={name} onChange={(e) => setName(e.target.value)} className={input} />
      <Button type="submit" variant="secondary" loading={save.isPending} className="mt-1 min-h-11">
        Ajouter
      </Button>
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
    </form>
  )
}

/** Admin : comptes bancaires et catégories de dépenses. */
export function SettingsPanel({ banks }: { banks: TreasuryAccount[] }) {
  const categories = useExpenseCategories().data ?? []
  return (
    <div className="space-y-3">
      <Card title="Comptes bancaires">
        <ul className="mb-3 divide-y divide-slate-100 text-sm">
          {banks.map((b) => (
            <li key={b.id} className="flex items-center justify-between py-2">
              <span className={b.is_active ? '' : 'text-slate-400'}>
                {b.name}
                {b.bank_name && ` · ${b.bank_name}`}
                {b.account_number && ` · ${b.account_number}`}
              </span>
              <BankToggle account={b} />
            </li>
          ))}
        </ul>
        <NewBank />
      </Card>
      <Card title="Catégories de dépenses">
        <ul className="mb-3 divide-y divide-slate-100 text-sm">
          {categories.map((c) => (
            <li key={c.id} className="flex items-center justify-between py-2">
              <span className={c.is_active ? '' : 'text-slate-400'}>{c.name}</span>
              <CategoryToggle c={c} />
            </li>
          ))}
        </ul>
        <NewCategory />
      </Card>
    </div>
  )
}
