import clsx from 'clsx'
import { AlertTriangle, ArrowLeftRight, Beer, ChevronRight, ClipboardList, Search, SlidersHorizontal } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useSearchParams } from 'react-router'
import { useStockList } from '../api/queries'
import type { StockView } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { Check } from '../features/catalog/fields'
import { AdjustForm } from '../features/stock/AdjustForm'
import { MovementList } from '../features/stock/MovementList'
import { ProductStock } from '../features/stock/ProductStock'
import { breakdown } from '../features/stock/stock'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

function Levels({ onOpen }: { onOpen: (s: StockView) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const [search, setSearch] = useState('')
  const [params] = useSearchParams()
  const [lowOnly, setLowOnly] = useState(false)
  const [negativeOnly, setNegativeOnly] = useState(params.get('filter') === 'regularize')
  const list = useStockList(depotId, useDeferredValue(search.trim()), lowOnly, negativeOnly)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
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
      <div className="flex flex-wrap gap-x-6 gap-y-2">
        <Check label="Uniquement sous le seuil d'alerte" checked={lowOnly} onChange={setLowOnly} />
        <Check label="À régulariser (vendu sans stock)" checked={negativeOnly} onChange={setNegativeOnly} />
      </div>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">
          {negativeOnly
            ? 'Aucun produit à régulariser.'
            : lowOnly
              ? 'Aucun produit sous le seuil.'
              : 'Aucun produit en stock.'}
        </p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((s) => (
            <li key={s.product_id}>
              <button type="button" onClick={() => onOpen(s)} className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-slate-50">
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap items-center gap-2 font-medium">
                    {s.name}
                    {s.to_regularize && (
                      <span className="inline-flex items-center gap-1 rounded-full bg-red-100 px-2 py-0.5 text-xs font-normal text-red-800">
                        <AlertTriangle className="size-3" aria-hidden /> À régulariser
                      </span>
                    )}
                    {s.is_low && !s.to_regularize && (
                      <span className="inline-flex items-center gap-1 rounded-full bg-amber-100 px-2 py-0.5 text-xs font-normal text-amber-800">
                        <AlertTriangle className="size-3" aria-hidden /> Seuil
                      </span>
                    )}
                  </p>
                  <p className="text-xs text-slate-500">{s.sku}</p>
                  <p className={clsx('text-sm', s.quantity_base <= 0 && 'text-red-700')}>{breakdown(s.balances)}</p>
                </div>
                {manager && <p className="text-right text-sm tabular-nums text-slate-600">{formatMoney(s.stock_value)}</p>}
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </button>
            </li>
          ))}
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

const secondaryLink =
  'inline-flex min-h-10 items-center gap-2 rounded-lg border border-slate-300 bg-white px-3 text-sm font-medium hover:bg-slate-50'

const TABS = [
  { id: 'levels', label: 'Niveaux' },
  { id: 'movements', label: 'Mouvements' },
] as const

export function StockPage() {
  const manager = isManager(useAuth((s) => s.user))
  const [params, setParams] = useSearchParams()
  const tab = params.get('tab') === 'movements' ? 'movements' : 'levels'
  const [open, setOpen] = useState<StockView | null>(null)
  const [adjusting, setAdjusting] = useState(false)
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Stock</h1>
        {manager && (
          <Button onClick={() => setAdjusting(true)}>
            <SlidersHorizontal className="size-4" aria-hidden /> Ajustement
          </Button>
        )}
      </div>
      <div className="flex flex-wrap gap-2">
        <Link to="/containers" className={secondaryLink}>
          <Beer className="size-4" aria-hidden /> Emballages
        </Link>
        <Link to="/inventories" className={secondaryLink}>
          <ClipboardList className="size-4" aria-hidden /> Inventaires
        </Link>
        {manager && (
          <Link to="/transfers" className={secondaryLink}>
            <ArrowLeftRight className="size-4" aria-hidden /> Transferts
          </Link>
        )}
      </div>
      <div role="tablist" aria-label="Vue" className="grid grid-cols-2 rounded-lg bg-slate-200/70 p-1">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={tab === t.id}
            onClick={() => setParams(t.id === 'levels' ? {} : { tab: t.id }, { replace: true })}
            className={clsx('min-h-10 rounded-md text-sm font-medium', tab === t.id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {t.label}
          </button>
        ))}
      </div>
      {tab === 'levels' ? (
        <Levels onOpen={setOpen} />
      ) : (
        <Card>
          <MovementList />
        </Card>
      )}

      <Sheet open={!!open} onOpenChange={(o) => !o && setOpen(null)} title={open?.name ?? ''}>
        {open && <ProductStock productId={open.product_id} />}
      </Sheet>
      <Sheet open={adjusting} onOpenChange={setAdjusting} title="Ajustement de stock">
        {adjusting && <AdjustForm onDone={() => setAdjusting(false)} />}
      </Sheet>
    </div>
  )
}
