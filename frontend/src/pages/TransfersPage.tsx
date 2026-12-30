import { DataTable } from '../components/DataTable'
import clsx from 'clsx'
import { ArrowRight, Plus } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useTransfers, type TransferDirection } from '../api/queries'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { useDepotLabel } from '../features/transfers/depots'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'

const TABS: { id: TransferDirection | undefined; label: string }[] = [
  { id: undefined, label: 'Tous' },
  { id: 'outgoing', label: 'Sortants' },
  { id: 'incoming', label: 'Entrants' },
]

export function TransfersPage() {
  const depotId = useAuth((s) => s.depotId)
  const [direction, setDirection] = useState<TransferDirection | undefined>()
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const list = useTransfers(depotId, direction, rangeBounds(dates))
  const label = useDepotLabel()
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Transferts</h1>
        <Link
          to="/transfers/new"
          className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-brand-600 px-4 text-sm font-medium text-white hover:bg-brand-700"
        >
          <Plus className="size-4" aria-hidden /> Transfert
        </Link>
      </div>
      <div role="tablist" aria-label="Sens" className="grid grid-cols-3 rounded-lg bg-slate-200/70 p-1">
        {TABS.map((t) => (
          <button
            key={t.label}
            type="button"
            role="tab"
            aria-selected={direction === t.id}
            onClick={() => setDirection(t.id)}
            className={clsx('min-h-10 rounded-md text-sm font-medium', direction === t.id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {t.label}
          </button>
        ))}
      </div>
      <DateRange value={dates} onChange={setDates} />
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun transfert.</p>
      ) : (
        <DataTable
          label="Transferts"
          rows={items}
          rowKey={(t) => t.id}
          rowLink={(t) => `/transfers/${t.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (t) => <span className="font-medium">{t.number}</span> },
            { key: 'date', header: 'Date', cell: (t) => <span className="whitespace-nowrap">{dateTime(t.created_at)}</span> },
            {
              key: 'route',
              header: 'Trajet',
              cell: (t) => (
                <span className="flex flex-wrap items-center gap-1">
                  {label(t.source_depot_id, true)}
                  <ArrowRight className="size-4 text-slate-400" aria-label="vers" />
                  {label(t.dest_depot_id, true)}
                </span>
              ),
            },
            {
              key: 'direction',
              header: 'Sens',
              cell: (t) =>
                t.dest_depot_id === depotId ? (
                  <span className="rounded-full bg-emerald-50 px-2 py-0.5 text-xs text-emerald-700">entrant</span>
                ) : (
                  <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs text-slate-600">sortant</span>
                ),
            },
            { key: 'user', header: 'Par', hideOnMobile: true, cell: (t) => t.user_name },
            {
              key: 'value',
              header: 'Valeur',
              align: 'right',
              cell: (t) => <span className="font-semibold">{formatMoney(t.total_value)}</span>,
            },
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
