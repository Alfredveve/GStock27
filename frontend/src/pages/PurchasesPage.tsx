import { DataTable } from '../components/DataTable'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useSearchParams } from 'react-router'
import { usePurchases, type PurchaseOrderFilter } from '../api/queries'
import { Button, ErrorBox, Spinner, Tabs } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { ORDER_FILTERS } from '../features/purchases/order'
import { OrderList } from '../features/purchases/OrderList'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney, subtractDecimal } from '../lib/money'
import { useAuth } from '../stores/auth'

const TABS = [
  { id: 'purchases', label: 'Réceptions' },
  { id: 'orders', label: 'Commandes' },
] as const

const action =
  'inline-flex min-h-10 items-center gap-2 rounded-lg bg-brand-600 px-4 text-sm font-medium text-white hover:bg-brand-700'

function PurchaseList({ depotId, q, range }: { depotId: string | null; q: string; range: { from?: string; to?: string } }) {
  const list = usePurchases(depotId, q, undefined, range)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  if (list.isPending) return <Spinner />
  if (list.isError) return <ErrorBox message={errorMessage(list.error)} />
  return (
    <>
      {items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun achat.</p>
      ) : (
        <DataTable
          label="Réceptions"
          rows={items}
          rowKey={(p) => p.id}
          rowLink={(p) => `/purchases/${p.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (p) => <span className="font-medium">{p.number}</span> },
            { key: 'date', header: 'Date', cell: (p) => <span className="whitespace-nowrap">{dateTime(p.created_at)}</span> },
            { key: 'supplier', header: 'Fournisseur', cell: (p) => p.supplier_name },
            {
              key: 'ref',
              header: 'Référence',
              hideOnMobile: true,
              cell: (p) =>
                [p.supplier_reference, p.purchase_order_number && `cde ${p.purchase_order_number}`].filter(Boolean).join(' · ') ||
                '—',
            },
            { key: 'total', header: 'Total', align: 'right', cell: (p) => <span className="font-semibold">{formatMoney(p.total)}</span> },
            {
              key: 'due',
              header: 'Reste dû',
              align: 'right',
              cell: (p) => {
                const due = subtractDecimal(p.total, p.paid_total) ?? '0'
                return isZero(due) ? (
                  <span className="text-emerald-700">Payé</span>
                ) : (
                  <span className="text-red-700">{formatMoney(due)}</span>
                )
              },
            },
          ]}
        />
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </>
  )
}

export function PurchasesPage() {
  const depotId = useAuth((s) => s.depotId)
  const [params, setParams] = useSearchParams()
  const tab = params.get('tab') === 'orders' ? 'orders' : 'purchases'
  const [status, setStatus] = useState<PurchaseOrderFilter>('pending')
  const [q, setQ] = useState('')
  const query = useDeferredValue(q.trim())
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const range = rangeBounds(dates)
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Achats</h1>
        {tab === 'orders' ? (
          <Link to="/purchase-orders/new" className={action}>
            <Plus className="size-4" aria-hidden /> Commande
          </Link>
        ) : (
          <Link to="/purchases/new" className={action}>
            <Plus className="size-4" aria-hidden /> Achat
          </Link>
        )}
      </div>
      <Tabs
        label="Achats"
        items={TABS}
        value={tab}
        onChange={(id) => {
          setQ('')
          setParams(id === 'purchases' ? {} : { tab: id }, { replace: true })
        }}
      />
      <div className="flex flex-col gap-2 sm:flex-row">
        <label className="relative block flex-1">
          <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
          <input
            type="search"
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder={tab === 'orders' ? 'N° de commande' : "N° d'achat ou référence fournisseur"}
            aria-label={tab === 'orders' ? 'Rechercher une commande' : 'Rechercher un achat'}
            className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
          />
        </label>
        {tab === 'orders' && (
          <select
            aria-label="Statut"
            value={status}
            onChange={(e) => setStatus(e.target.value as PurchaseOrderFilter)}
            className="min-h-11 rounded-lg border border-slate-300 bg-white px-3 outline-brand-500"
          >
            {ORDER_FILTERS.map((s) => (
              <option key={s.id} value={s.id}>
                {s.label}
              </option>
            ))}
          </select>
        )}
      </div>
      <DateRange value={dates} onChange={setDates} />
      {tab === 'orders' ? (
        <OrderList depotId={depotId} status={status} q={query} range={range} />
      ) : (
        <PurchaseList depotId={depotId} q={query} range={range} />
      )}
    </div>
  )
}
