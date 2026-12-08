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
            <ul className="divide-y divide-slate-100 text-sm">
              {q.data.lines.map((l) => (
                <li key={l.id} className="flex justify-between gap-3 py-2">
                  <div>
                    <p className="font-medium">{l.product_name}</p>
                    <p className="text-xs text-slate-500 tabular-nums">
                      {formatInt(l.quantity)} × {l.packaging_name}
                    </p>
                  </div>
                  <p className="tabular-nums">{formatMoney(l.value)}</p>
                </li>
              ))}
            </ul>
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
