import { ChevronRight, Plus, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { useCustomerList } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { Check } from '../features/catalog/fields'
import { creditStatus } from '../features/customers/credit'
import { CustomerForm } from '../features/customers/CustomerForm'
import { isZero } from '../features/pos/totals'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'

export function CustomersPage() {
  const navigate = useNavigate()
  const [search, setSearch] = useState('')
  const [withBalance, setWithBalance] = useState(false)
  const [creating, setCreating] = useState(false)
  const q = useDeferredValue(search.trim())
  const list = useCustomerList(q, withBalance)
  const customers = list.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Clients</h1>
        <Button onClick={() => setCreating(true)}>
          <Plus className="size-4" aria-hidden /> Client
        </Button>
      </div>
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Nom, code ou téléphone"
          aria-label="Rechercher un client"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      <Check label="Uniquement les clients qui doivent de l'argent" checked={withBalance} onChange={setWithBalance} />

      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : customers.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun client.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {customers.map((c) => {
            const s = creditStatus(c)
            return (
              <li key={c.id}>
                <Link to={`/customers/${c.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                  <div className="min-w-0 flex-1">
                    <p className="flex flex-wrap items-center gap-2 font-medium">
                      {c.name}
                      {!c.is_active && (
                        <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
                      )}
                    </p>
                    <p className="truncate text-xs text-slate-500">
                      {c.code}
                      {c.phone && ` · ${c.phone}`}
                    </p>
                  </div>
                  <div className="text-right text-sm tabular-nums">
                    {!isZero(s.due) ? (
                      <p className="font-semibold text-red-700">Doit {formatMoney(s.due)}</p>
                    ) : !isZero(s.advance) ? (
                      <p className="font-medium text-emerald-700">Avoir {formatMoney(s.advance)}</p>
                    ) : (
                      <p className="text-slate-400">Soldé</p>
                    )}
                    {!isZero(c.credit_limit) && (
                      <p className="text-xs text-slate-500">plafond {formatMoney(c.credit_limit)}</p>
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

      <Sheet open={creating} onOpenChange={setCreating} title="Nouveau client">
        {creating && <CustomerForm onDone={(c) => navigate(`/customers/${c.id}`)} />}
      </Sheet>
    </div>
  )
}
