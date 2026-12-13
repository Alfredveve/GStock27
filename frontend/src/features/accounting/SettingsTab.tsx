import clsx from 'clsx'
import { Trash2 } from 'lucide-react'
import { useState, type FormEvent } from 'react'
import { useAccountMutations, useAccounts, useMappings, useSetMapping } from '../../api/queries'
import type { AccountingAccount, AccountMapping } from '../../api/types'
import { Button, Card, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field, input } from '../treasury/fields'
import { accountError, mappingPayload, ROLE_LABEL } from './accounting'

function AccountRow({ account }: { account: AccountingAccount }) {
  const { update, remove } = useAccountMutations()
  const [label, setLabel] = useState(account.label)
  const changed = label.trim() !== account.label && label.trim() !== ''
  const error = update.error ?? remove.error
  return (
    <li className="space-y-2 px-4 py-3 md:px-6">
      <div className="flex flex-wrap items-center gap-2">
        <span className="w-24 font-semibold tabular-nums">{account.number}</span>
        <input
          aria-label={`Intitulé du compte ${account.number}`}
          value={label}
          onChange={(e) => setLabel(e.target.value)}
          className={clsx(input, 'mt-0 min-w-48 flex-1')}
        />
        {changed && (
          <Button loading={update.isPending} onClick={() => update.mutate({ number: account.number, label: label.trim() })}>
            Enregistrer
          </Button>
        )}
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={account.is_active}
            disabled={update.isPending}
            onChange={(e) => update.mutate({ number: account.number, is_active: e.target.checked })}
            className="size-4"
          />
          Actif
        </label>
        {!account.used && (
          <Button
            variant="ghost"
            aria-label={`Supprimer le compte ${account.number}`}
            loading={remove.isPending}
            onClick={() => remove.mutate(account.number)}
          >
            <Trash2 className="size-4" aria-hidden />
          </Button>
        )}
      </div>
      {error && <ErrorBox message={errorMessage(error)} />}
    </li>
  )
}

function NewAccount() {
  const { create } = useAccountMutations()
  const [number, setNumber] = useState('')
  const [label, setLabel] = useState('')
  const [error, setError] = useState<string | null>(null)
  const submit = (e: FormEvent) => {
    e.preventDefault()
    const err = accountError(number, label)
    setError(err)
    if (err) return
    create.mutate(
      { number: number.trim(), label: label.trim() },
      {
        onSuccess: () => {
          setNumber('')
          setLabel('')
        },
      },
    )
  }
  return (
    <form onSubmit={submit} className="space-y-2">
      <div className="flex flex-wrap items-end gap-2">
        <Field label="Numéro">
          <input inputMode="numeric" value={number} onChange={(e) => setNumber(e.target.value)} className={clsx(input, 'w-36')} />
        </Field>
        <div className="min-w-48 flex-1">
          <Field label="Intitulé">
            <input value={label} onChange={(e) => setLabel(e.target.value)} className={input} />
          </Field>
        </div>
        <Button type="submit" loading={create.isPending}>
          Ajouter
        </Button>
      </div>
      {error && <p className="text-sm text-red-700">{error}</p>}
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
    </form>
  )
}

function MappingRow({ mapping, accounts }: { mapping: AccountMapping; accounts: AccountingAccount[] }) {
  const set = useSetMapping()
  const value = mapping.is_default ? '' : mapping.account_number
  const options = accounts.filter((a) => a.is_active || a.number === mapping.account_number)
  return (
    <li className="space-y-1 px-4 py-3 md:px-6">
      <div className="flex flex-wrap items-center gap-3">
        <div className="min-w-0 flex-1">
          <p className="font-medium">
            {ROLE_LABEL[mapping.role]}
            {mapping.key_label && <span className="text-slate-500"> · {mapping.key_label}</span>}
          </p>
          <p className="text-xs text-slate-500">
            {mapping.account_number} — {mapping.account_label}
            {mapping.is_default && ' (par défaut)'}
          </p>
        </div>
        <select
          aria-label={`Compte pour ${ROLE_LABEL[mapping.role]}${mapping.key_label ? ` ${mapping.key_label}` : ''}`}
          value={value}
          disabled={set.isPending}
          onChange={(e) => set.mutate(mappingPayload(mapping.role, mapping.key_id, e.target.value))}
          className={clsx(input, 'mt-0 max-w-72')}
        >
          <option value="">Par défaut</option>
          {options.map((a) => (
            <option key={a.number} value={a.number}>
              {a.number} — {a.label}
            </option>
          ))}
        </select>
      </div>
      {set.isError && <ErrorBox message={errorMessage(set.error)} />}
    </li>
  )
}

export function SettingsTab() {
  const accounts = useAccounts()
  const mappings = useMappings()
  if (accounts.isPending || mappings.isPending) return <Spinner />
  if (accounts.isError) return <ErrorBox message={errorMessage(accounts.error)} />
  if (mappings.isError) return <ErrorBox message={errorMessage(mappings.error)} />
  return (
    <div className="space-y-3">
      <Card title="Affectations">
        <p className="mb-3 text-sm text-slate-500">
          Compte utilisé pour chaque rôle. Un changement s'applique aux périodes ouvertes ; les périodes closes gardent leurs comptes.
        </p>
        <ul className="-mx-4 divide-y divide-slate-100 md:-mx-6">
          {mappings.data.map((m) => (
            <MappingRow key={`${m.role}-${m.key_id ?? ''}`} mapping={m} accounts={accounts.data} />
          ))}
        </ul>
      </Card>
      <Card title="Plan de comptes">
        <NewAccount />
        <ul className="-mx-4 mt-3 divide-y divide-slate-100 md:-mx-6">
          {accounts.data.map((a) => (
            <AccountRow key={`${a.number}-${a.label}`} account={a} />
          ))}
        </ul>
      </Card>
    </div>
  )
}
