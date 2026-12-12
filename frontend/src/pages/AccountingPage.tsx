import clsx from 'clsx'
import { useSearchParams } from 'react-router'
import { BalanceTab } from '../features/accounting/BalanceTab'
import { JournalTab } from '../features/accounting/JournalTab'
import { LedgerTab } from '../features/accounting/LedgerTab'
import { PeriodsTab } from '../features/accounting/PeriodsTab'
import { SettingsTab } from '../features/accounting/SettingsTab'

type Tab = 'journal' | 'ledger' | 'balance' | 'periods' | 'settings'

const TABS: [Tab, string][] = [
  ['journal', 'Journal'],
  ['ledger', 'Grand livre'],
  ['balance', 'Balance'],
  ['periods', 'Clôtures'],
  ['settings', 'Paramètres'],
]

export function AccountingPage() {
  const [params, setParams] = useSearchParams()
  const raw = params.get('tab')
  const tab: Tab = TABS.some(([id]) => id === raw) ? (raw as Tab) : 'journal'
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Comptabilité</h1>
      <div role="tablist" aria-label="Comptabilité" className="grid grid-cols-5 rounded-lg bg-slate-200/70 p-1">
        {TABS.map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            onClick={() => setParams(id === 'journal' ? {} : { tab: id }, { replace: true })}
            className={clsx('min-h-10 rounded-md px-1 text-xs font-medium sm:text-sm', tab === id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {label}
          </button>
        ))}
      </div>
      {tab === 'ledger' ? (
        <LedgerTab />
      ) : tab === 'balance' ? (
        <BalanceTab />
      ) : tab === 'periods' ? (
        <PeriodsTab />
      ) : tab === 'settings' ? (
        <SettingsTab />
      ) : (
        <JournalTab />
      )}
    </div>
  )
}
