import clsx from 'clsx'
import { Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link } from 'react-router'
import { type SalesFilter, useSalesHistory } from '../api/queries'
import type { SaleStatus } from '../api/types'
import { DataTable } from '../components/DataTable'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { StatusBadge } from '../features/sales/StatusBadge'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { isZero } from '../features/pos/totals'
import { useAuth } from '../stores/auth'

type Period = 'today' | '7d' | '30d' | 'all'
const PERIODS: { id: Period; label: string }[] = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
  { id: 'all', label: 'Tout' },
]
const STATUSES: { id: SaleStatus | 'all'; label: string }[] = [
  { id: 'all', label: 'Toutes' },
  { id: 'completed', label: 'Validées' },
  { id: 'cancelled', label: 'Annulées' },
]

/** Début de période à minuit local (clé de requête stable dans la journée). */
function periodStart(p: Period): string | undefined {
  if (p === 'all') return undefined
  const d = new Date()
  d.setHours(0, 0, 0, 0)
  d.setDate(d.getDate() - (p === '7d' ? 6 : p === '30d' ? 29 : 0))
  return d.toISOString()
}

export function Chips<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string
  value: T
  options: { id: T; label: string }[]
  onChange: (v: T) => void
}) {
  return (
    <div role="radiogroup" aria-label={label} className="flex flex-wrap gap-1">
      {options.map((o) => (
        <button
          key={o.id}
          type="button"
          role="radio"
          aria-checked={value === o.id}
          onClick={() => onChange(o.id)}
          className={clsx(
            'min-h-10 rounded-lg px-3 text-sm',
            value === o.id ? 'bg-brand-600 text-white' : 'border border-slate-300 bg-white text-slate-700 hover:bg-slate-50',
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  )
}

export function SalesPage() {
  const depotId = useAuth((s) => s.depotId)
  const [search, setSearch] = useState('')
  const [status, setStatus] = useState<SaleStatus | 'all'>('all')
  const [period, setPeriod] = useState<Period>('today')
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const q = useDeferredValue(search.trim())
  // Dates saisies : elles remplacent les raccourcis de période. Recherche par numéro : toute la période.
  const custom = dates.from !== '' || dates.to !== ''
  const bounds = rangeBounds(dates)
  const filter: SalesFilter = {
    status: status === 'all' ? undefined : status,
    q: q || undefined,
    from: q ? undefined : custom ? bounds.from : periodStart(period),
    to: q ? undefined : bounds.to,
  }
  const list = useSalesHistory(depotId, filter)
  const sales = list.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Ventes</h1>
        <Link to="/invoices" className="text-sm font-medium text-brand-700 hover:underline">
          Factures
        </Link>
      </div>
      <div className="space-y-2">
        <label className="relative block">
          <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
          <input
            type="search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Numéro de vente ou ticket hors ligne (ex. 000123, HL-…)"
            aria-label="Rechercher par numéro"
            className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
          />
        </label>
        <div className="flex flex-wrap gap-2">
          {!q && (
            <Chips
              label="Période"
              value={period}
              options={PERIODS}
              onChange={(p) => {
                setPeriod(p)
                setDates(NO_RANGE)
              }}
            />
          )}
          {!q && <DateRange value={dates} onChange={setDates} />}
          <Chips label="Statut" value={status} options={STATUSES} onChange={setStatus} />
        </div>
      </div>

      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : sales.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune vente.</p>
      ) : (
        <DataTable
          label="Ventes"
          rows={sales}
          rowKey={(s) => s.id}
          rowLink={(s) => `/sales/${s.id}`}
          columns={[
            {
              key: 'number',
              header: 'Numéro',
              primary: true,
              cell: (s) => (
                <span className="flex flex-wrap items-center gap-2">
                  <span className="font-medium">{s.number}</span>
                  {s.offline_ref && <span className="text-xs text-amber-800">hors ligne {s.offline_ref}</span>}
                </span>
              ),
            },
            { key: 'date', header: 'Date', cell: (s) => <span className="whitespace-nowrap">{dateTime(s.created_at)}</span> },
            {
              key: 'customer',
              header: 'Client',
              cell: (s) => (s.customer_name ? (s.walk_in ? `${s.customer_name} (passage)` : s.customer_name) : 'Client anonyme'),
            },
            { key: 'seller', header: 'Vendeur', hideOnMobile: true, cell: (s) => s.seller_name },
            {
              key: 'status',
              header: 'Statut',
              cell: (s) => <StatusBadge status={s.status} />,
            },
            {
              key: 'deposit',
              header: 'Consigne',
              align: 'right',
              hideOnMobile: true,
              cell: (s) => (isZero(s.deposit_total) ? '—' : formatMoney(s.deposit_total)),
            },
            {
              key: 'total',
              header: 'Total',
              align: 'right',
              cell: (s) => (
                <span className={clsx('font-semibold', s.status === 'cancelled' && 'text-slate-400 line-through')}>
                  {formatMoney(s.total)}
                </span>
              ),
            },
          ]}
        />
      )}
      {list.hasNextPage && (
        <Button
          variant="secondary"
          className="w-full"
          loading={list.isFetchingNextPage}
          onClick={() => list.fetchNextPage()}
        >
          Charger plus
        </Button>
      )}
    </div>
  )
}
