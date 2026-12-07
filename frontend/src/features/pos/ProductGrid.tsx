import clsx from 'clsx'
import { Search } from 'lucide-react'
import { type KeyboardEvent, useDeferredValue, useState } from 'react'
import { useProducts, useStock } from '../../api/queries'
import type { Packaging, Product } from '../../api/types'
import { ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatInt, formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { useCart } from './cart'

function sellable(p: Product): Packaging[] {
  return p.packagings.filter((k) => k.is_active && k.is_sellable)
}

export function ProductGrid() {
  const depotId = useAuth((s) => s.depotId)
  const [search, setSearch] = useState('')
  const deferred = useDeferredValue(search.trim())
  const products = useProducts(deferred)
  const stock = useStock(depotId)
  const priceType = useCart((s) => s.priceType)
  const add = useCart((s) => s.add)

  const addPackaging = (p: Product, k: Packaging) =>
    add({
      productId: p.id,
      packagingId: k.id,
      productName: p.name,
      packagingName: k.name,
      unitsPerPackage: k.units_per_package,
      prices: { retail: k.price_retail, wholesale: k.price_wholesale },
    })

  // Douchette : Entrée sur un code-barres exact ajoute directement le conditionnement.
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key !== 'Enter') return
    const code = search.trim()
    for (const p of products.data ?? []) {
      const k = sellable(p).find((x) => x.barcode === code)
      if (k) {
        addPackaging(p, k)
        setSearch('')
        return
      }
    }
  }

  return (
    <div className="space-y-3">
      <label className="relative block">
        <span className="sr-only">Rechercher un produit</span>
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          placeholder="Produit, SKU ou code-barres"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          onKeyDown={onKeyDown}
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      {products.isPending ? (
        <Spinner />
      ) : products.isError ? (
        <ErrorBox message={errorMessage(products.error)} />
      ) : products.data.length === 0 ? (
        <p className="py-8 text-center text-sm text-slate-500">Aucun produit.</p>
      ) : (
        <ul className="grid grid-cols-1 gap-2 sm:grid-cols-2 xl:grid-cols-3">
          {products.data.map((p) => {
            const qty = stock.data?.get(p.id) ?? 0
            const packs = sellable(p)
            return (
              <li key={p.id} className="rounded-xl border border-slate-200 bg-white p-3">
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <p className="line-clamp-2 font-medium">{p.name}</p>
                    <p className="text-xs text-slate-500">{p.sku}</p>
                  </div>
                  {p.track_stock && (
                    <span
                      className={clsx(
                        'shrink-0 rounded-full px-2 py-0.5 text-xs tabular-nums',
                        qty > 0 ? 'bg-slate-100 text-slate-700' : 'bg-red-50 text-red-700',
                      )}
                    >
                      {qty > 0 ? `${formatInt(qty)} u.` : 'Rupture'}
                    </span>
                  )}
                </div>
                <div className="mt-2 flex flex-wrap gap-2">
                  {packs.map((k) => {
                    const price = priceType === 'retail' ? k.price_retail : k.price_wholesale
                    const short = p.track_stock && qty < k.units_per_package
                    return (
                      <button
                        key={k.id}
                        type="button"
                        disabled={price === null || short}
                        onClick={() => addPackaging(p, k)}
                        className="flex min-h-11 flex-col items-start rounded-lg border border-brand-100 bg-brand-50 px-3 py-1 text-left hover:border-brand-500 disabled:cursor-not-allowed disabled:border-slate-200 disabled:bg-slate-50 disabled:text-slate-400"
                      >
                        <span className="text-xs">
                          {k.name}
                          {!k.is_base && ` ×${k.units_per_package}`}
                        </span>
                        <span className="text-sm font-semibold tabular-nums">
                          {price === null ? '—' : formatMoney(price)}
                        </span>
                      </button>
                    )
                  })}
                </div>
              </li>
            )
          })}
        </ul>
      )}
    </div>
  )
}
