import { DataTable } from '../components/DataTable'
import clsx from 'clsx'
import { Plus, Search, Tags } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { useNavigate } from 'react-router'
import { useCatalog, useCategories, useDepotStockByProduct } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { CategoriesForm } from '../features/catalog/CategoriesForm'
import { CategorySelect } from '../features/catalog/fields'
import { NewProductForm } from '../features/catalog/NewProductForm'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { quantityText } from '../features/stock/stock'
import { useAuth } from '../stores/auth'

type Status = 'active' | 'inactive' | 'all'

export function CatalogPage() {
  const navigate = useNavigate()
  const [search, setSearch] = useState('')
  const [categoryId, setCategoryId] = useState('')
  const [status, setStatus] = useState<Status>('active')
  const [sheet, setSheet] = useState<'new' | 'categories' | null>(null)
  const q = useDeferredValue(search.trim())
  const list = useCatalog({
    search: q || undefined,
    categoryId: categoryId || undefined,
    active: status === 'all' ? undefined : status === 'active',
  })
  const categories = useCategories()
  const depotId = useAuth((s) => s.depotId)
  const stock = useDepotStockByProduct(depotId)
  const catName = new Map((categories.data ?? []).map((c) => [c.id, c.name]))
  const products = list.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Catalogue</h1>
        <div className="flex gap-2">
          <Button variant="secondary" onClick={() => setSheet('categories')}>
            <Tags className="size-4" aria-hidden /> Catégories
          </Button>
          <Button onClick={() => setSheet('new')}>
            <Plus className="size-4" aria-hidden /> Produit
          </Button>
        </div>
      </div>

      <div className="grid gap-2 sm:grid-cols-[1fr_14rem]">
        <label className="relative block">
          <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
          <input
            type="search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Nom, SKU ou code-barres"
            aria-label="Rechercher un produit"
            className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
          />
        </label>
        <div className="-mt-1">
          <CategorySelect value={categoryId} onChange={setCategoryId} label="" emptyLabel="Toutes catégories" />
        </div>
      </div>
      <div role="radiogroup" aria-label="Statut" className="flex gap-1">
        {(
          [
            ['active', 'Actifs'],
            ['inactive', 'Inactifs'],
            ['all', 'Tous'],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="radio"
            aria-checked={status === id}
            onClick={() => setStatus(id)}
            className={clsx(
              'min-h-10 rounded-lg px-3 text-sm',
              status === id ? 'bg-brand-600 text-white' : 'border border-slate-300 bg-white text-slate-700',
            )}
          >
            {label}
          </button>
        ))}
      </div>

      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : products.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun produit.</p>
      ) : (
        <DataTable
          label="Catalogue"
          rows={products}
          rowKey={(p) => p.id}
          rowLink={(p) => `/catalog/${p.id}`}
          columns={[
            {
              key: 'name',
              header: 'Produit',
              primary: true,
              cell: (p) => (
                <span className="flex flex-wrap items-center gap-2 font-medium">
                  {p.name}
                  {!p.is_active && (
                    <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
                  )}
                  {p.kind === 'service' && (
                    <span className="rounded-full bg-violet-50 px-2 py-0.5 text-xs font-normal text-violet-700">Service</span>
                  )}
                </span>
              ),
            },
            { key: 'sku', header: 'SKU', cell: (p) => <span className="text-slate-600">{p.sku}</span> },
            {
              key: 'category',
              header: 'Catégorie',
              cell: (p) => (p.category_id ? (catName.get(p.category_id) ?? '—') : '—'),
            },
            {
              key: 'stock',
              header: 'Stock',
              cell: (p) => {
                const s = p.kind === 'service' ? undefined : stock.data?.get(p.id)
                if (!s) return <span className="text-slate-400">{stock.isPending ? '…' : '—'}</span>
                return <span className={clsx('tabular-nums', s.quantity_base <= 0 && 'text-red-700')}>{quantityText(s.balances)}</span>
              },
            },
            {
              key: 'packs',
              header: 'Conditionnements · prix détail',
              hideOnMobile: false,
              cell: (p) => (
                <span className="flex flex-wrap gap-1">
                  {p.packagings
                    .filter((k) => k.is_active)
                    .map((k) => (
                      <span key={k.id} className="rounded-md bg-slate-50 px-2 py-0.5 text-xs text-slate-700 tabular-nums">
                        {k.name}
                        {!k.is_base && ` ×${k.units_per_package}`} ·{' '}
                        {k.is_base
                          ? k.price_retail ? formatMoney(k.price_retail) : '—'
                          : k.price_wholesale ? `gros ${formatMoney(k.price_wholesale)}` : '—'}
                      </span>
                    ))}
                </span>
              ),
            },
          ]}
        />
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}

      <Sheet open={sheet === 'new'} onOpenChange={(o) => setSheet(o ? 'new' : null)} title="Nouveau produit">
        <NewProductForm onCreated={(p) => navigate(`/catalog/${p.id}`)} />
      </Sheet>
      <Sheet open={sheet === 'categories'} onOpenChange={(o) => setSheet(o ? 'categories' : null)} title="Catégories">
        <CategoriesForm />
      </Sheet>
    </div>
  )
}
