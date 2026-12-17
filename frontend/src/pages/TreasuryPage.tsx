import { DataTable } from '../components/DataTable'
import clsx from 'clsx'
import { Plus } from 'lucide-react'
import { useState } from 'react'
import { useNavigate, useSearchParams } from 'react-router'
import { useExpenses, useExpenseSummary, useTreasuryAccounts, useTreasuryMovements } from '../api/queries'
import type { TreasuryAccount } from '../api/types'
import { Sheet } from '../components/Sheet'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Button, Card, ErrorBox, KpiCard, Spinner, Tabs } from '../components/ui'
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
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4">
        <KpiCard label="Coffres" value={formatMoney(totalBalance(safes))} />
        <KpiCard label="Banques" value={formatMoney(totalBalance(banks))} />
        <KpiCard label="Total" value={formatMoney(totalBalance([...safes, ...banks]))} />
      </div>
      {current && (
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => onAction({ kind: 'to-bank', account: current })}>Verser à la banque</Button>
          <Button variant="secondary" onClick={() => onAction({ kind: 'from-bank', account: current })}>
            Retirer de la banque
          </Button>
        </div>
      )}
      <DataTable
        label="Comptes de trésorerie"
        rows={[...safes, ...banks]}
        rowKey={(a) => a.id}
        columns={[
          { key: 'name', header: 'Compte', primary: true, cell: (a) => <span className="font-medium">{a.name}</span> },
          {
            key: 'kind',
            header: 'Type',
            cell: (a) =>
              a.kind === 'safe' ? 'Coffre du dépôt' : [a.bank_name, a.account_number].filter(Boolean).join(' · ') || 'Compte bancaire',
          },
          { key: 'balance', header: 'Solde', align: 'right', cell: (a) => <span className="font-semibold">{formatMoney(a.balance)}</span> },
          ...(admin
            ? [
                {
                  key: 'action',
                  header: 'Action',
                  align: 'center' as const,
                  cell: (a: TreasuryAccount) => (
                    <Button variant="ghost" onClick={() => onAction({ kind: 'entry', account: a })}>
                      Ajuster
                    </Button>
                  ),
                },
              ]
            : []),
        ]}
      />
    </div>
  )
}

function Expenses({ onNew }: { onNew: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const [status, setStatus] = useState<'' | 'active' | 'cancelled'>('')
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const summary = useExpenseSummary(depotId)
  const list = useExpenses(depotId, { status: status || undefined, ...rangeBounds(dates) })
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
      <div className="flex flex-wrap items-center gap-2">
        <select aria-label="Statut" value={status} onChange={(e) => setStatus(e.target.value as typeof status)} className={clsx(input, 'max-w-xs')}>
          <option value="">Toutes</option>
          <option value="active">Validées</option>
          <option value="cancelled">Annulées</option>
        </select>
        <DateRange value={dates} onChange={setDates} label="Dates des dépenses" />
      </div>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune dépense.</p>
      ) : (
        <DataTable
          label="Dépenses"
          rows={items}
          rowKey={(e) => e.id}
          rowLink={(e) => `/expenses/${e.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (e) => <span className="font-medium">{e.number}</span> },
            { key: 'date', header: 'Date', cell: (e) => <span className="whitespace-nowrap">{dateTime(e.created_at)}</span> },
            { key: 'category', header: 'Catégorie', cell: (e) => e.category_name },
            { key: 'payee', header: 'Bénéficiaire', cell: (e) => e.payee },
            { key: 'account', header: 'Payée depuis', hideOnMobile: true, cell: (e) => e.account_name },
            {
              key: 'amount',
              header: 'Montant',
              align: 'right',
              cell: (e) => (
                <span className={clsx('font-semibold', e.status === 'cancelled' && 'text-slate-400 line-through')}>
                  {formatMoney(e.amount)}
                </span>
              ),
            },
          ]}
        />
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
        <DataTable
          label="Journal du compte"
          rows={items}
          rowKey={(m) => String(m.id)}
          columns={[
            { key: 'date', header: 'Date', cell: (m) => <span className="whitespace-nowrap">{dateTime(m.created_at)}</span> },
            {
              key: 'type',
              header: 'Opération',
              primary: true,
              cell: (m) => <span className="font-medium">{MOVEMENT_LABEL[m.movement_type] ?? m.movement_type}</span>,
            },
            { key: 'user', header: 'Par', cell: (m) => m.user_name },
            { key: 'reason', header: 'Motif', hideOnMobile: true, cell: (m) => m.reason || '—' },
            {
              key: 'amount',
              header: 'Montant',
              align: 'right',
              cell: (m) => (
                <span className={clsx('font-semibold', m.amount.startsWith('-') ? 'text-red-700' : 'text-emerald-700')}>
                  {formatMoney(m.amount)}
                </span>
              ),
            },
            { key: 'balance', header: 'Solde', align: 'right', cell: (m) => formatMoney(m.balance_after) },
          ]}
        />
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
      <Tabs
        label="Trésorerie"
        items={tabs.map(([id, label]) => ({ id, label }))}
        value={tab}
        onChange={(id) => setParams(id === 'balances' ? {} : { tab: id }, { replace: true })}
      />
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
