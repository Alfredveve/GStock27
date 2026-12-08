import { ChevronRight, Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { useSupplierList } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { Check } from '../features/catalog/fields'
import { SupplierForm } from '../features/purchases/SupplierForm'
import { errorMessage } from '../lib/api'
import { compareDecimal, formatMoney, subtractDecimal } from '../lib/money'

export function SuppliersPage() {
  const navigate = useNavigate()
  const [search, setSearch] = useState('')
  const [withBalance, setWithBalance] = useState(false)
  const [creating, setCreating] = useState(false)
  const list = useSupplierList(useDeferredValue(search.trim()), withBalance)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Fournisseurs</h1>
        <Button onClick={() => setCreating(true)}>
          <Plus className="size-4" aria-hidden /> Fournisseur
        </Button>
      </div>
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Nom ou code"
          aria-label="Rechercher un fournisseur"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      <Check label="Uniquement ceux à qui l'on doit de l'argent" checked={withBalance} onChange={setWithBalance} />
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun fournisseur.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((s) => {
            const sign = compareDecimal(s.balance, '0')
            return (
              <li key={s.id}>
                <Link to={`/suppliers/${s.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                  <div className="min-w-0 flex-1">
                    <p className="flex flex-wrap items-center gap-2 font-medium">
                      {s.name}
                      {!s.is_active && (
                        <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
                      )}
                    </p>
                    <p className="truncate text-xs text-slate-500">
                      {s.code}
                      {s.phone && ` · ${s.phone}`}
                    </p>
                  </div>
                  <p className="text-right text-sm tabular-nums">
                    {sign > 0 ? (
                      <span className="font-semibold text-red-700">Dû {formatMoney(s.balance)}</span>
                    ) : sign < 0 ? (
                      <span className="text-emerald-700">Avance {formatMoney(subtractDecimal('0', s.balance))}</span>
                    ) : (
                      <span className="text-slate-400">Soldé</span>
                    )}
                  </p>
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
      <Sheet open={creating} onOpenChange={setCreating} title="Nouveau fournisseur">
        {creating && <SupplierForm onDone={(s) => navigate(`/suppliers/${s.id}`)} />}
      </Sheet>
    </div>
  )
}
