import { ChevronRight } from 'lucide-react'
import { useState } from 'react'
import { Link, useSearchParams } from 'react-router'
import { useCommissions } from '../api/queries'
import type { CommissionRow } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { monthLabel, previousMonth } from '../features/commissions/commission'
import { MonthPicker } from '../features/commissions/MonthPicker'
import { PayForm } from '../features/commissions/PayForm'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'

export function CommissionsPage() {
  const depotId = useAuth((s) => s.depotId)
  const [params, setParams] = useSearchParams()
  const [fallback] = useState(() => previousMonth(new Date()))
  const month = params.get('month') ?? fallback
  const list = useCommissions(depotId, month)
  const [paying, setPaying] = useState<CommissionRow | null>(null)
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Commissions vendeurs</h1>
        <MonthPicker value={month} onChange={(m) => setParams({ month: m }, { replace: true })} />
      </div>
      <p className="text-sm text-slate-600">
        Pourcentage de la marge de {monthLabel(month)} (ventes moins annulations et retours du mois, au taux de la date de
        vente). Versement en espèces une fois le mois terminé.
      </p>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : list.data.items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune commission ce mois-ci.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {list.data.items.map((r) => (
            <li key={r.seller_id} className="flex flex-wrap items-center gap-3 p-4">
              <Link to={`/commissions/${r.seller_id}?month=${month}`} className="min-w-0 flex-1">
                <p className="font-medium">{r.seller_name}</p>
                <p className="text-sm text-slate-500 tabular-nums">
                  Marge {formatMoney(r.margin)} · commission {formatMoney(r.commission)} · dû {formatMoney(r.due)}
                </p>
              </Link>
              {r.payout ? (
                <span className="rounded-full bg-emerald-100 px-2 py-1 text-xs font-semibold text-emerald-800">
                  Versé {formatMoney(r.payout.amount)}
                </span>
              ) : r.payable ? (
                <Button onClick={() => setPaying(r)}>Verser {formatMoney(r.amount_payable)}</Button>
              ) : null}
              <ChevronRight className="size-4 text-slate-400" aria-hidden />
            </li>
          ))}
        </ul>
      )}
      <Sheet open={paying !== null} onOpenChange={(o) => !o && setPaying(null)} title="Verser la commission">
        {paying && <PayForm row={paying} month={month} onDone={() => setPaying(null)} />}
      </Sheet>
    </div>
  )
}
