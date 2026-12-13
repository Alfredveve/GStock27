import { DataTable } from '../components/DataTable'
import { ArrowLeft, ArrowRight } from 'lucide-react'
import { Link, useParams } from 'react-router'
import { useTransfer } from '../api/queries'
import { Card, ErrorBox, Spinner } from '../components/ui'
import { useDepotLabel } from '../features/transfers/depots'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'

export function TransferDetailPage() {
  const { id } = useParams()
  const q = useTransfer(id)
  const label = useDepotLabel()
  return (
    <div className="space-y-3">
      <Link to="/transfers" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Transferts
      </Link>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <>
          <header>
            <h1 className="text-2xl font-extrabold">{q.data.number}</h1>
            <p className="flex flex-wrap items-center gap-1 text-sm text-slate-700">
              {label(q.data.source_depot_id)}
              <ArrowRight className="size-4 text-slate-400" aria-label="vers" />
              {label(q.data.dest_depot_id)}
            </p>
            <p className="text-xs text-slate-500">
              {dateTime(q.data.created_at)} · {q.data.user_name}
            </p>
          </header>
          <Card title="Produits">
            <DataTable
              bare
              label="Produits"
              rows={q.data.lines}
              rowKey={(l) => String(l.id)}
              columns={[
                { key: 'product', header: 'Produit', primary: true, cell: (l) => <span className="font-medium">{l.product_name}</span> },
                { key: 'pack', header: 'Conditionnement', cell: (l) => l.packaging_name },
                { key: 'qty', header: 'Quantité', align: 'right', cell: (l) => formatInt(l.quantity) },
                { key: 'value', header: 'Valeur', align: 'right', cell: (l) => formatMoney(l.value) },
              ]}
            />
            <p className="mt-2 flex justify-between border-t border-slate-100 pt-2 text-sm font-semibold">
              <span>Valeur transférée (CUMP source)</span>
              <span className="tabular-nums">{formatMoney(q.data.total_value)}</span>
            </p>
          </Card>
          {q.data.notes && (
            <Card title="Notes">
              <p className="text-sm whitespace-pre-line">{q.data.notes}</p>
            </Card>
          )}
        </>
      )}
    </div>
  )
}
