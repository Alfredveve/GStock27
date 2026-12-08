import { ChevronRight, ClipboardList } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { useInventories, useOpenInventory } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { InventoryStatusBadge } from '../features/inventory/StatusBadge'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

function OpenForm({ onDone }: { onDone: (id: string) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const open = useOpenInventory(depotId)
  const [notes, setNotes] = useState('')
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        open.mutate({ notes: notes.trim() || undefined }, { onSuccess: (inv) => onDone(inv.id) })
      }}
    >
      <p className="text-sm text-slate-600">
        Un seul inventaire ouvert par dépôt. Les ventes continuent : chaque comptage fige le stock théorique au moment de
        sa saisie, et seuls les conditionnements comptés seront corrigés à la validation.
      </p>
      <label className="block text-sm font-medium">
        Notes (facultatif)
        <input
          value={notes}
          maxLength={500}
          onChange={(e) => setNotes(e.target.value)}
          className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
        />
      </label>
      {open.isError && <ErrorBox message={errorMessage(open.error)} />}
      <Button type="submit" loading={open.isPending} className="min-h-12 w-full">
        Ouvrir l'inventaire
      </Button>
    </form>
  )
}

export function InventoriesPage() {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const navigate = useNavigate()
  const list = useInventories(depotId)
  const [opening, setOpening] = useState(false)
  const items = list.data?.pages.flatMap((p) => p.items) ?? []
  const current = items.find((i) => i.status === 'open')
  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Inventaires</h1>
        {manager && !current && !list.isPending && (
          <Button onClick={() => setOpening(true)}>
            <ClipboardList className="size-4" aria-hidden /> Ouvrir
          </Button>
        )}
      </div>
      {current && (
        <Link
          to={`/inventories/${current.id}`}
          className="flex min-h-12 items-center justify-between rounded-xl border border-amber-300 bg-amber-50 px-4 text-sm font-medium text-amber-900"
        >
          Inventaire {current.number} en cours : saisir les comptages
          <ChevronRight className="size-4" aria-hidden />
        </Link>
      )}
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucun inventaire.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((i) => (
            <li key={i.id}>
              <Link to={`/inventories/${i.id}`} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap items-center gap-2 font-medium">
                    {i.number} <InventoryStatusBadge status={i.status} />
                  </p>
                  <p className="truncate text-xs text-slate-500">
                    {dateTime(i.opened_at)} · {i.opened_by_name}
                  </p>
                </div>
                {manager && i.value_delta != null && (
                  <p className="text-sm tabular-nums">{formatMoney(i.value_delta)}</p>
                )}
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </Link>
            </li>
          ))}
        </ul>
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}
      <Sheet open={opening} onOpenChange={setOpening} title="Nouvel inventaire">
        {opening && <OpenForm onDone={(id) => navigate(`/inventories/${id}`)} />}
      </Sheet>
    </div>
  )
}
