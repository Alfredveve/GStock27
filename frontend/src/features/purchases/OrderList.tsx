import { DataTable } from '../../components/DataTable'
import clsx from 'clsx'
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
export function OrderList({
  depotId,
  status,
  q,
  range,
}: {
  depotId: string | null
  status: PurchaseOrderFilter
  q: string
  range: { from?: string; to?: string }
}) {
  const list = usePurchaseOrders(depotId, status, q, range)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  if (list.isPending) return <Spinner />
  if (list.isError) return <ErrorBox message={errorMessage(list.error)} />
  return (
    <>
      {items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune commande.</p>
      ) : (
        <DataTable
          label="Commandes fournisseurs"
          rows={items}
          rowKey={(o) => o.id}
          rowLink={(o) => `/purchase-orders/${o.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (o) => <span className="font-medium">{o.number}</span> },
            { key: 'date', header: 'Date', cell: (o) => <span className="whitespace-nowrap">{dateTime(o.created_at)}</span> },
            { key: 'supplier', header: 'Fournisseur', cell: (o) => o.supplier_name },
            {
              key: 'expected',
              header: 'Livraison prévue',
              hideOnMobile: true,
              cell: (o) => (o.expected_date ? day(o.expected_date) : '—'),
            },
            {
              key: 'status',
              header: 'Statut',
              cell: (o) => (
                <span className="flex flex-wrap items-center gap-1">
                  <OrderBadge status={o.status} />
                  {o.status === 'partially_received' && (
                    <span className="text-xs text-amber-800">
                      {o.remaining_lines} ligne{o.remaining_lines > 1 ? 's' : ''} à livrer
                    </span>
                  )}
                </span>
              ),
            },
            { key: 'total', header: 'Total', align: 'right', cell: (o) => <span className="font-semibold">{formatMoney(o.total)}</span> },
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
