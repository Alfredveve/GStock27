import clsx from 'clsx'
import { ChevronRight } from 'lucide-react'
import { Link } from 'react-router'
import { usePurchaseOrders, type PurchaseOrderFilter } from '../../api/queries'
import type { PurchaseOrderStatus } from '../../api/types'
import { Button, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { dateTime } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { day, ORDER_STATUS_LABEL } from './order'

const TONE: Record<PurchaseOrderStatus, string> = {
  open: 'bg-brand-50 text-brand-700',
  partially_received: 'bg-amber-50 text-amber-800',
  received: 'bg-emerald-50 text-emerald-700',
  closed: 'bg-slate-100 text-slate-700',
  cancelled: 'bg-red-50 text-red-700',
}

export function OrderBadge({ status }: { status: PurchaseOrderStatus }) {
  return <span className={clsx('inline-flex rounded-full px-2 py-0.5 text-xs font-medium', TONE[status])}>{ORDER_STATUS_LABEL[status]}</span>
}

/** Commandes du dépôt ; « En cours » = ouvertes ou partiellement reçues. */
export function OrderList({ depotId, status, q }: { depotId: string | null; status: PurchaseOrderFilter; q: string }) {
  const list = usePurchaseOrders(depotId, status, q)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  if (list.isPending) return <Spinner />
  if (list.isError) return <ErrorBox message={errorMessage(list.error)} />
  return (
    <>
      {items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune commande.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((o) => (
            <li key={o.id}>
              <Link to={`/purchase-orders/${o.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap items-center gap-2 font-medium">
                    {o.supplier_name} <OrderBadge status={o.status} />
                  </p>
                  <p className="truncate text-xs text-slate-500">
                    {o.number} · {dateTime(o.created_at)}
                    {o.expected_date && ` · prévue le ${day(o.expected_date)}`}
                  </p>
                </div>
                <div className="text-right text-sm tabular-nums">
                  <p className="font-semibold">{formatMoney(o.total)}</p>
                  {o.status === 'partially_received' && (
                    <p className="text-xs text-amber-800">
                      {o.remaining_lines} ligne{o.remaining_lines > 1 ? 's' : ''} à livrer
                    </p>
                  )}
                </div>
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
    </>
  )
}
