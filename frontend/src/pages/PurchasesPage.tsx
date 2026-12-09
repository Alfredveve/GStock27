import clsx from 'clsx'
import { ChevronRight, Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useSearchParams } from 'react-router'
import { usePurchases, type PurchaseOrderFilter } from '../api/queries'
import { Button, ErrorBox, Spinner } from '../components/ui'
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

function PurchaseList({ depotId, q }: { depotId: string | null; q: string }) {
  const list = usePurchases(depotId, q)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  if (list.isPending) return <Spinner />
  if (list.isError) return <ErrorBox message={errorMessage(list.error)} />
  return (
    <>
      {items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun achat.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((p) => {
            const due = subtractDecimal(p.total, p.paid_total) ?? '0'
            return (
              <li key={p.id}>
                <Link to={`/purchases/${p.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                  <div className="min-w-0 flex-1">
                    <p className="font-medium">{p.supplier_name}</p>
                    <p className="truncate text-xs text-slate-500">
                      {p.number} · {dateTime(p.created_at)}
                      {p.supplier_reference && ` · ${p.supplier_reference}`}
                      {p.purchase_order_number && ` · cde ${p.purchase_order_number}`}
                    </p>
                  </div>
                  <div className="text-right text-sm tabular-nums">
                    <p className="font-semibold">{formatMoney(p.total)}</p>
                    {isZero(due) ? (
                      <p className="text-xs text-emerald-700">Payé</p>
                    ) : (
                      <p className="text-xs text-red-700">à crédit {formatMoney(due)}</p>
                    )}
                  </div>
                  <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
                </Link>
              </li>
            )
          })}
        </ul>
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
      <div role="tablist" aria-label="Achats" className="grid grid-cols-2 rounded-lg bg-slate-200/70 p-1">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={tab === t.id}
            onClick={() => {
              setQ('')
              setParams(t.id === 'purchases' ? {} : { tab: t.id }, { replace: true })
            }}
            className={clsx('min-h-10 rounded-md text-sm font-medium', tab === t.id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {t.label}
          </button>
        ))}
      </div>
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
      {tab === 'orders' ? <OrderList depotId={depotId} status={status} q={query} /> : <PurchaseList depotId={depotId} q={query} />}
    </div>
  )
}
