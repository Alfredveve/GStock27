import { Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { useDepotStockTotals, useProductTotals } from '../../api/queries'
import { Button, Card, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatInt, formatMoney } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'

/** Valeur totale de chaque dépôt accessible (tous produits), avec alertes. */
function DepotTotalsCards() {
  const manager = isManager(useAuth((s) => s.user))
  const depots = useDepotStockTotals()
  if (depots.isPending) return <Spinner />
  if (depots.isError) return <ErrorBox message={errorMessage(depots.error)} />
  const rows = depots.data ?? []
  if (rows.length === 0) return null
  return (
    <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
      {rows.map((d) => (
        <div key={d.depot_id} className="rounded-xl border border-slate-200 bg-white p-4">
          <p className="text-sm text-slate-500">
            <span className="font-mono text-xs">{d.depot_code}</span> {d.depot_name}
          </p>
          {manager && (
            <p className="mt-1 text-xl font-extrabold tabular-nums text-slate-900">{formatMoney(d.stock_value)}</p>
          )}
          <p className="mt-1 text-sm text-slate-600 tabular-nums">
            {formatInt(d.products_in_stock)} produit(s) en stock
            {d.low_stock_count > 0 && (
              <span className="text-amber-700"> · {formatInt(d.low_stock_count)} sous le seuil</span>
            )}
            {d.to_regularize > 0 && (
              <span className="text-red-700"> · {formatInt(d.to_regularize)} à régulariser</span>
            )}
          </p>
        </div>
      ))}
    </div>
  )
}

/** Totaux par produit sur tous les dépôts accessibles, avec la part de chaque dépôt. */
export function DepotTotals() {
  const manager = isManager(useAuth((s) => s.user))
  const [search, setSearch] = useState('')
  const totals = useProductTotals(useDeferredValue(search.trim()))
  const items = totals.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <DepotTotalsCards />
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Nom ou SKU"
          aria-label="Rechercher un produit"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      <p className="text-sm text-slate-500">Quantités en unité de base, tous les dépôts auxquels vous avez accès.</p>
      {totals.isPending ? (
        <Spinner />
      ) : totals.isError ? (
        <ErrorBox message={errorMessage(totals.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">
          Aucun produit en stock.
        </p>
      ) : (
        <ul className="space-y-2">
          {items.map((p) => (
            <li key={p.product_id}>
              <Card>
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <div>
                    <p className="font-semibold text-slate-900">{p.name}</p>
                    <p className="text-sm text-slate-500">{p.sku}</p>
                  </div>
                  <div className="text-right tabular-nums">
                    <p className="font-extrabold">{formatInt(p.quantity_base)}</p>
                    {manager && <p className="text-sm text-slate-600">{formatMoney(p.stock_value)}</p>}
                  </div>
                </div>
                <ul className="mt-3 divide-y divide-slate-100 border-t border-slate-100 text-sm">
                  {p.depots.map((d) => (
                    <li key={d.depot_id} className="flex items-center justify-between gap-3 py-1.5">
                      <span className="text-slate-700">
                        <span className="font-mono text-xs text-slate-500">{d.depot_code}</span> {d.depot_name}
                      </span>
                      <span className="flex gap-4 tabular-nums">
                        <span className={d.quantity_base <= 0 ? 'text-red-700' : undefined}>
                          {formatInt(d.quantity_base)}
                        </span>
                        {manager && <span className="w-28 text-right text-slate-600">{formatMoney(d.stock_value)}</span>}
                      </span>
                    </li>
                  ))}
                </ul>
              </Card>
            </li>
          ))}
        </ul>
      )}
      {totals.hasNextPage && (
        <Button
          variant="secondary"
          className="w-full"
          loading={totals.isFetchingNextPage}
          onClick={() => totals.fetchNextPage()}
        >
          Charger plus
        </Button>
      )}
    </div>
  )
}
