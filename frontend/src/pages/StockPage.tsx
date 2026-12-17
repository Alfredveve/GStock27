import { DataTable } from '../components/DataTable'
import clsx from 'clsx'
import { AlertTriangle, ArrowLeftRight, Beer, ClipboardList, Search, SlidersHorizontal } from 'lucide-react'
import { useDeferredValue, useMemo, useState } from 'react'
import { Link, useSearchParams } from 'react-router'
import { useStockList } from '../api/queries'
import type { StockView } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner, Tabs } from '../components/ui'
import { Check } from '../features/catalog/fields'
import { AdjustForm } from '../features/stock/AdjustForm'
import { MovementList } from '../features/stock/MovementList'
import { ProductStock } from '../features/stock/ProductStock'
import { groupSum, packGroups, remainingText } from '../features/stock/stock'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

const SOLD_PERIODS = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
] as const
type SoldPeriod = (typeof SOLD_PERIODS)[number]['id']

/** Début de la période des ventes à minuit local (clé de requête stable dans la journée). */
function soldFrom(p: SoldPeriod): string {
  const d = new Date()
  d.setHours(0, 0, 0, 0)
  d.setDate(d.getDate() - (p === '7d' ? 6 : p === '30d' ? 29 : 0))
  return d.toISOString()
}

/** Quantité signée : « − » devant les soldes négatifs. Absent = tiret. */
function qtyText(n: number | null): string {
  if (n == null) return '—'
  return n < 0 ? `\u2212${formatInt(-n)}` : formatInt(n)
}

function Levels({ onOpen }: { onOpen: (s: StockView) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const [search, setSearch] = useState('')
  const [params] = useSearchParams()
  const [lowOnly, setLowOnly] = useState(params.get('filter') === 'low')
  const [negativeOnly, setNegativeOnly] = useState(params.get('filter') === 'regularize')
  const [period, setPeriod] = useState<SoldPeriod>('today')
  const from = useMemo(() => soldFrom(period), [period])
  const list = useStockList(depotId, useDeferredValue(search.trim()), lowOnly, negativeOnly, from)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  const groups = packGroups(items)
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
      <div role="group" aria-label="Période des ventes" className="flex flex-wrap items-center gap-2">
        <span className="text-sm text-slate-500">Ventes :</span>
        {SOLD_PERIODS.map((p) => (
          <button
            key={p.id}
            type="button"
            aria-pressed={period === p.id}
            onClick={() => setPeriod(p.id)}
            className={clsx(
              'min-h-10 rounded-lg border px-3 text-sm font-medium',
              period === p.id
                ? 'border-brand-600 bg-brand-600 text-white'
                : 'border-slate-300 bg-white hover:bg-slate-50',
            )}
          >
            {p.label}
          </button>
        ))}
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
        <DataTable
          label="Niveaux de stock"
          rows={items}
          rowKey={(s) => s.product_id}
          onRowClick={onOpen}
          columns={[
            {
              key: 'name',
              header: 'Produit',
              primary: true,
              cell: (s) => (
                <span className="flex flex-wrap items-center gap-2 font-medium">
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
                </span>
              ),
            },
            { key: 'sku', header: 'SKU', cell: (s) => <span className="text-slate-600">{s.sku}</span> },
            ...groups.map((g) => ({
              key: `${g.key}-sold`,
              header: `${g.label} vendu`,
              align: 'right' as const,
              cell: (s: StockView) => qtyText(groupSum(s.sold, g.key)),
            })),
            {
              key: 'remaining',
              header: 'Restant',
              cell: (s: StockView) => (
                <span className={clsx(s.quantity_base <= 0 && 'text-red-700')}>{remainingText(s.balances)}</span>
              ),
            },
            {
              key: 'updated',
              header: 'Dernière mise à jour',
              cell: (s: StockView) => <span className="text-slate-600 tabular-nums">{dateTime(s.updated_at)}</span>,
            },
            ...(manager
              ? [
                  {
                    key: 'value',
                    header: 'Valeur',
                    align: 'right' as const,
                    cell: (s: (typeof items)[number]) => formatMoney(s.stock_value),
                  },
                ]
              : []),
          ]}
        />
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
      <Tabs
        label="Vue"
        items={TABS}
        value={tab}
        onChange={(id) => setParams(id === 'levels' ? {} : { tab: id }, { replace: true })}
      />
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
