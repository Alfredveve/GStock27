import clsx from 'clsx'
import { ChevronRight, Plus } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { useExpenses, useExpenseSummary, useTreasuryAccounts, useTreasuryMovements } from '../api/queries'
import type { TreasuryAccount } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { EntryForm } from '../features/treasury/EntryForm'
import { ExpenseForm } from '../features/treasury/ExpenseForm'
import { input } from '../features/treasury/fields'
import { SettingsPanel } from '../features/treasury/SettingsPanel'
import { TransferForm } from '../features/treasury/TransferForm'
import { MOVEMENT_LABEL, totalBalance } from '../features/treasury/treasury'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { isAdmin, useAuth } from '../stores/auth'

type Tab = 'balances' | 'expenses' | 'journal' | 'settings'
type Action = { kind: 'to-bank' | 'from-bank' | 'entry'; account: TreasuryAccount } | { kind: 'expense' }

function Balances({ accounts, onAction, admin }: { accounts: TreasuryAccount[]; onAction: (a: Action) => void; admin: boolean }) {
  const depotId = useAuth((s) => s.depotId)
  const safes = accounts.filter((a) => a.kind === 'safe')
  const banks = accounts.filter((a) => a.kind === 'bank' && a.is_active)
  const current = safes.find((s) => s.depot_id === depotId)
  return (
    <div className="space-y-3">
      <dl className="grid grid-cols-2 gap-2 text-sm sm:grid-cols-3">
        <div className="rounded-xl border border-slate-200 bg-white p-4">
          <dt className="text-slate-500">Coffres</dt>
          <dd className="text-xl font-extrabold tabular-nums">{formatMoney(totalBalance(safes))}</dd>
        </div>
        <div className="rounded-xl border border-slate-200 bg-white p-4">
          <dt className="text-slate-500">Banques</dt>
          <dd className="text-xl font-extrabold tabular-nums">{formatMoney(totalBalance(banks))}</dd>
        </div>
        <div className="rounded-xl border border-slate-200 bg-white p-4">
          <dt className="text-slate-500">Total</dt>
          <dd className="text-xl font-extrabold tabular-nums">{formatMoney(totalBalance([...safes, ...banks]))}</dd>
        </div>
      </dl>
      {current && (
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => onAction({ kind: 'to-bank', account: current })}>Verser à la banque</Button>
          <Button variant="secondary" onClick={() => onAction({ kind: 'from-bank', account: current })}>
            Retirer de la banque
          </Button>
        </div>
      )}
      <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
        {[...safes, ...banks].map((a) => (
          <li key={a.id} className="flex items-center gap-3 px-4 py-3">
            <div className="min-w-0 flex-1">
              <p className="font-medium">{a.name}</p>
              <p className="text-xs text-slate-500">
                {a.kind === 'safe' ? 'Coffre du dépôt' : [a.bank_name, a.account_number].filter(Boolean).join(' · ') || 'Compte bancaire'}
              </p>
            </div>
            <p className="font-semibold tabular-nums">{formatMoney(a.balance)}</p>
            {admin && (
              <Button variant="ghost" onClick={() => onAction({ kind: 'entry', account: a })}>
                Ajuster
              </Button>
            )}
          </li>
        ))}
      </ul>
    </div>
  )
}

function Expenses({ onNew }: { onNew: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const [status, setStatus] = useState<'' | 'active' | 'cancelled'>('')
  const summary = useExpenseSummary(depotId)
  const list = useExpenses(depotId, { status: status || undefined })
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <Card title="Dépenses du mois" action={<Button onClick={onNew}><Plus className="size-4" aria-hidden /> Dépense</Button>}>
        {summary.data && summary.data.categories.length > 0 ? (
          <ul className="space-y-1 text-sm">
            {summary.data.categories.map((c) => (
              <li key={c.category_id} className="flex justify-between">
                <span>
                  {c.category_name} <span className="text-slate-400">({c.count})</span>
                </span>
                <span className="tabular-nums">{formatMoney(c.total)}</span>
              </li>
            ))}
            <li className="flex justify-between border-t border-slate-100 pt-1 font-bold">
              <span>Total</span>
              <span className="tabular-nums">{formatMoney(summary.data.total)}</span>
            </li>
          </ul>
        ) : (
          <p className="text-sm text-slate-500">Aucune dépense ce mois-ci.</p>
        )}
      </Card>
      <select aria-label="Statut" value={status} onChange={(e) => setStatus(e.target.value as typeof status)} className={clsx(input, 'max-w-xs')}>
        <option value="">Toutes</option>
        <option value="active">Validées</option>
        <option value="cancelled">Annulées</option>
      </select>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune dépense.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((e) => (
            <li key={e.id}>
              <Link to={`/expenses/${e.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                <div className="min-w-0 flex-1">
                  <p className="font-medium">
                    {e.category_name} · {e.payee}
                  </p>
                  <p className="truncate text-xs text-slate-500">
                    {e.number} · {dateTime(e.created_at)} · {e.account_name}
                  </p>
                </div>
                <p className={clsx('font-semibold tabular-nums', e.status === 'cancelled' && 'text-slate-400 line-through')}>
                  {formatMoney(e.amount)}
                </p>
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </Link>
            </li>
          ))}
        </ul>
      )}
      {list.hasNextPage && (
        <Button variant="secondary" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()} className="w-full">
          Charger plus
        </Button>
      )}
    </div>
  )
}

function Journal({ accounts }: { accounts: TreasuryAccount[] }) {
  const depotId = useAuth((s) => s.depotId)
  const [accountId, setAccountId] = useState(
    () => accounts.find((a) => a.kind === 'safe' && a.depot_id === depotId)?.id ?? accounts[0]?.id ?? '',
  )
  const list = useTreasuryMovements(accountId || undefined)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <select aria-label="Compte" value={accountId} onChange={(e) => setAccountId(e.target.value)} className={clsx(input, 'max-w-sm')}>
        {accounts.map((a) => (
          <option key={a.id} value={a.id}>
            {a.name}
          </option>
        ))}
      </select>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun mouvement.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((m) => (
            <li key={m.id} className="flex items-center gap-3 px-4 py-3 text-sm">
              <div className="min-w-0 flex-1">
                <p className="font-medium">{MOVEMENT_LABEL[m.movement_type] ?? m.movement_type}</p>
                <p className="truncate text-xs text-slate-500">
                  {dateTime(m.created_at)} · {m.user_name}
                  {m.reason && ` · ${m.reason}`}
                </p>
              </div>
              <div className="text-right tabular-nums">
                <p className={clsx('font-semibold', m.amount.startsWith('-') ? 'text-red-700' : 'text-emerald-700')}>
                  {formatMoney(m.amount)}
                </p>
                <p className="text-xs text-slate-500">solde {formatMoney(m.balance_after)}</p>
              </div>
            </li>
          ))}
        </ul>
      )}
      {list.hasNextPage && (
        <Button variant="secondary" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()} className="w-full">
          Charger plus
        </Button>
      )}
    </div>
  )
}

export function TreasuryPage() {
  const admin = isAdmin(useAuth((s) => s.user))
  const navigate = useNavigate()
  const [params, setParams] = useSearchParams()
  const tab = (params.get('tab') as Tab) ?? 'balances'
  const accounts = useTreasuryAccounts()
  const [action, setAction] = useState<Action | null>(null)
  const tabs: [Tab, string][] = [
    ['balances', 'Soldes'],
    ['expenses', 'Dépenses'],
    ['journal', 'Journal'],
    ...(admin ? ([['settings', 'Réglages']] as [Tab, string][]) : []),
  ]
  const close = () => setAction(null)
  const title =
    action?.kind === 'to-bank'
      ? 'Verser à la banque'
      : action?.kind === 'from-bank'
        ? 'Retirer de la banque'
        : action?.kind === 'entry'
          ? 'Ajuster le compte'
          : 'Nouvelle dépense'
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Trésorerie</h1>
      <div role="tablist" aria-label="Trésorerie" className={clsx('grid rounded-lg bg-slate-200/70 p-1', admin ? 'grid-cols-4' : 'grid-cols-3')}>
        {tabs.map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            onClick={() => setParams(id === 'balances' ? {} : { tab: id }, { replace: true })}
            className={clsx('min-h-10 rounded-md text-sm font-medium', tab === id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {label}
          </button>
        ))}
      </div>
      {accounts.isPending ? (
        <Spinner />
      ) : accounts.isError ? (
        <ErrorBox message={errorMessage(accounts.error)} />
      ) : tab === 'expenses' ? (
        <Expenses onNew={() => setAction({ kind: 'expense' })} />
      ) : tab === 'journal' ? (
        <Journal accounts={accounts.data} />
      ) : tab === 'settings' && admin ? (
        <SettingsPanel banks={accounts.data.filter((a) => a.kind === 'bank')} />
      ) : (
        <Balances accounts={accounts.data} onAction={setAction} admin={admin} />
      )}
      <Sheet open={action !== null} onOpenChange={(o) => !o && close()} title={title}>
        {action?.kind === 'expense' && <ExpenseForm onDone={(id) => navigate(`/expenses/${id}`)} />}
        {(action?.kind === 'to-bank' || action?.kind === 'from-bank') && accounts.data && (
          <TransferForm accounts={accounts.data} safe={action.account} toBank={action.kind === 'to-bank'} onDone={close} />
        )}
        {action?.kind === 'entry' && <EntryForm account={action.account} onDone={close} />}
      </Sheet>
    </div>
  )
}
