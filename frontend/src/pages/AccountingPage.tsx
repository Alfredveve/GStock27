import { Tabs } from '../components/ui'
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
      <Tabs
        label="Comptabilité"
        items={TABS.map(([id, label]) => ({ id, label }))}
        value={tab}
        onChange={(id) => setParams(id === 'journal' ? {} : { tab: id }, { replace: true })}
      />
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
