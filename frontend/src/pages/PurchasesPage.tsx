import { ChevronRight, Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link } from 'react-router'
import { usePurchases } from '../api/queries'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney, subtractDecimal } from '../lib/money'
import { useAuth } from '../stores/auth'

export function PurchasesPage() {
  const depotId = useAuth((s) => s.depotId)
  const [q, setQ] = useState('')
  const list = usePurchases(depotId, useDeferredValue(q.trim()))
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Achats</h1>
        <Link
          to="/purchases/new"
          className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-brand-600 px-4 text-sm font-medium text-white hover:bg-brand-700"
        >
          <Plus className="size-4" aria-hidden /> Achat
        </Link>
      </div>
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="N° d'achat ou référence fournisseur"
          aria-label="Rechercher un achat"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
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
    </div>
  )
}
