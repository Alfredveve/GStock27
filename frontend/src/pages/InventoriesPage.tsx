import { DataTable } from '../components/DataTable'
import { ChevronRight, ClipboardList } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { useInventories, useOpenInventory } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, FormActions, Spinner } from '../components/ui'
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
      <FormActions>
        <Button type="submit" loading={open.isPending} className="min-h-12 sm:min-h-10">
          Ouvrir l'inventaire
        </Button>
      </FormActions>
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
        <DataTable
          label="Inventaires"
          rows={items}
          rowKey={(i) => i.id}
          rowLink={(i) => `/inventories/${i.id}`}
          columns={[
            { key: 'number', header: 'Numéro', primary: true, cell: (i) => <span className="font-medium">{i.number}</span> },
            { key: 'date', header: 'Ouvert le', cell: (i) => <span className="whitespace-nowrap">{dateTime(i.opened_at)}</span> },
            { key: 'user', header: 'Par', cell: (i) => i.opened_by_name },
            { key: 'status', header: 'Statut', cell: (i) => <InventoryStatusBadge status={i.status} /> },
            ...(manager
              ? [
                  {
                    key: 'delta',
                    header: 'Écart de valeur',
                    align: 'right' as const,
                    cell: (i: (typeof items)[number]) => (i.value_delta != null ? formatMoney(i.value_delta) : '—'),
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
      <Sheet open={opening} onOpenChange={setOpening} title="Nouvel inventaire">
        {opening && <OpenForm onDone={(id) => navigate(`/inventories/${id}`)} />}
      </Sheet>
    </div>
  )
}
