import { ChevronRight, Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link } from 'react-router'
import { type QuoteFilterStatus, useQuotes } from '../api/queries'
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
  const list = useQuotes(depotId, { status: status === 'all' ? undefined : status, q })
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
      <Chips label="Statut" value={status} options={STATUSES} onChange={setStatus} />

      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : quotes.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun devis.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {quotes.map((d) => (
            <li key={d.id}>
              <Link to={`/quotes/${d.id}`} className="flex min-h-14 items-center gap-3 px-4 py-3 hover:bg-slate-50">
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap items-center gap-2">
                    <span className="font-medium">{d.number}</span>
                    <QuoteBadge quote={d} />
                  </p>
                  <p className="truncate text-sm text-slate-700">{d.customer_name ?? 'Sans client'}</p>
                  <p className="truncate text-xs text-slate-500">
                    {dateTime(d.created_at)} · {d.user_name} · valable jusqu'au {d.valid_until.split('-').reverse().join('/')}
                  </p>
                </div>
                <p className="font-semibold tabular-nums">{formatMoney(d.total)}</p>
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </Link>
            </li>
          ))}
        </ul>
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
