import { DataTable } from '../components/DataTable'
import { Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link } from 'react-router'
import { type QuoteFilterStatus, useQuotes } from '../api/queries'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { QuoteBadge } from '../features/quotes/QuoteBadge'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'
import { Chips } from './SalesPage'

const STATUSES: { id: QuoteFilterStatus | 'all'; label: string }[] = [
  { id: 'open', label: 'Ouverts' },
  { id: 'expired', label: 'Expirés' },
  { id: 'converted', label: 'Transformés' },
  { id: 'cancelled', label: 'Annulés' },
  { id: 'all', label: 'Tous' },
]

export function QuotesPage() {
  const depotId = useAuth((s) => s.depotId)
  const [search, setSearch] = useState('')
  const [status, setStatus] = useState<QuoteFilterStatus | 'all'>('open')
  const q = useDeferredValue(search.trim())
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const list = useQuotes(depotId, { status: status === 'all' ? undefined : status, q, ...rangeBounds(dates) })
  const quotes = list.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Devis</h1>
        <Link
          to="/quotes/new"
          className="inline-flex min-h-10 items-center gap-1 rounded-lg bg-brand-600 px-3 text-sm font-medium text-white hover:bg-brand-700"
        >
          <Plus className="size-4" aria-hidden /> Nouveau devis
        </Link>
      </div>
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Numéro de devis"
          aria-label="Rechercher par numéro"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      <div className="flex flex-wrap items-end gap-2">
        <Chips label="Statut" value={status} options={STATUSES} onChange={setStatus} />
        <DateRange value={dates} onChange={setDates} />
      </div>

      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : quotes.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun devis.</p>
      ) : (
        <DataTable
          label="Devis"
          rows={quotes}
          rowKey={(d) => d.id}
          rowLink={(d) => `/quotes/${d.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (d) => <span className="font-medium">{d.number}</span> },
            { key: 'date', header: 'Date', cell: (d) => <span className="whitespace-nowrap">{dateTime(d.created_at)}</span> },
            { key: 'customer', header: 'Client', cell: (d) => d.customer_name ?? 'Sans client' },
            { key: 'user', header: 'Auteur', hideOnMobile: true, cell: (d) => d.user_name },
            {
              key: 'valid',
              header: 'Valable jusqu’au',
              cell: (d) => <span className="whitespace-nowrap">{d.valid_until.split('-').reverse().join('/')}</span>,
            },
            { key: 'status', header: 'Statut', cell: (d) => <QuoteBadge quote={d} /> },
            { key: 'total', header: 'Total', align: 'right', cell: (d) => <span className="font-semibold">{formatMoney(d.total)}</span> },
          ]}
        />
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
