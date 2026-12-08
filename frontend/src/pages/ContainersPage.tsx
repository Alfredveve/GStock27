import { ArrowLeft, Pencil, Plus, Repeat } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useAllContainers, useContainerMovements, useDepotContainers } from '../api/queries'
import type { Container, ContainerMovementView } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { ContainerForm } from '../features/containers/ContainerForm'
import { MOVEMENT_LABEL } from '../features/containers/containers'
import { OperationForm } from '../features/containers/OperationForm'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

const signed = (n: number) => (n > 0 ? `+${formatInt(n)}` : n < 0 ? `−${formatInt(-n)}` : '0')

function Party({ m }: { m: ContainerMovementView }) {
  if (m.customer_name) return <> · client {m.customer_name}</>
  if (m.supplier_name) return <> · fournisseur {m.supplier_name}</>
  return null
}

function Journal() {
  const depotId = useAuth((s) => s.depotId)
  const q = useContainerMovements(depotId)
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  if (q.isPending) return <Spinner />
  if (q.isError) return <ErrorBox message={errorMessage(q.error)} />
  if (items.length === 0) return <p className="text-sm text-slate-500">Aucun mouvement.</p>
  return (
    <>
      <ul className="divide-y divide-slate-100">
        {items.map((m) => {
          const doc = m.reference_type === 'sale' ? `/sales/${m.reference_id}` : m.reference_type === 'purchase' ? `/purchases/${m.reference_id}` : null
          return (
            <li key={m.id} className="flex items-start justify-between gap-3 py-2 text-sm">
              <div className="min-w-0">
                <p className="font-medium">
                  {MOVEMENT_LABEL[m.movement_type]} <span className="font-normal text-slate-600">· {m.container_name}</span>
                </p>
                <p className="text-xs text-slate-500">
                  {dateTime(m.created_at)} · {m.user_name}
                  <Party m={m} />
                  {doc && m.document_number && (
                    <>
                      {' · '}
                      <Link to={doc} className="whitespace-nowrap text-brand-700 underline">
                        {m.document_number}
                      </Link>
                    </>
                  )}
                </p>
                {m.reason && <p className="text-xs text-slate-600 italic">{m.reason}</p>}
              </div>
              <div className="shrink-0 text-right text-xs tabular-nums">
                {m.empty_delta !== 0 && <p className={m.empty_delta > 0 ? 'text-emerald-700' : 'text-red-700'}>vides {signed(m.empty_delta)}</p>}
                {m.party_delta !== 0 && <p className="text-slate-600">tiers {signed(m.party_delta)}</p>}
              </div>
            </li>
          )
        })}
      </ul>
      {q.hasNextPage && (
        <Button variant="secondary" className="mt-2 w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </>
  )
}

function Catalog() {
  const q = useAllContainers()
  const [edit, setEdit] = useState<Container | 'new' | null>(null)
  return (
    <Card title="Catalogue des emballages">
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <ul className="divide-y divide-slate-100 text-sm">
          {q.data.map((c) => (
            <li key={c.id} className="flex items-center justify-between gap-3 py-2">
              <span>
                {c.name} <span className="text-xs text-slate-500">{c.code}</span>
                {!c.is_active && <span className="ml-2 rounded-full bg-slate-100 px-2 py-0.5 text-xs text-slate-600">Inactif</span>}
              </span>
              <span className="flex items-center gap-2">
                <span className="tabular-nums">consigne {formatMoney(c.deposit_price)}</span>
                <Button variant="ghost" aria-label={`Modifier ${c.name}`} onClick={() => setEdit(c)}>
                  <Pencil className="size-4" aria-hidden />
                </Button>
              </span>
            </li>
          ))}
        </ul>
      )}
      <Button variant="secondary" className="mt-2" onClick={() => setEdit('new')}>
        <Plus className="size-4" aria-hidden /> Emballage
      </Button>
      <Sheet open={edit !== null} onOpenChange={(o) => !o && setEdit(null)} title={edit === 'new' ? 'Nouvel emballage' : 'Modifier l’emballage'}>
        {edit !== null && <ContainerForm container={edit === 'new' ? undefined : edit} onDone={() => setEdit(null)} />}
      </Sheet>
    </Card>
  )
}

export function ContainersPage() {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const balances = useDepotContainers(depotId)
  const [operating, setOperating] = useState(false)
  const [done, setDone] = useState<string | null>(null)
  return (
    <div className="space-y-3">
      <Link to="/stock" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Stock
      </Link>
      <div className="flex items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Emballages</h1>
        <Button
          onClick={() => {
            setDone(null)
            setOperating(true)
          }}
        >
          <Repeat className="size-4" aria-hidden /> Opération
        </Button>
      </div>
      {done && (
        <p role="status" className="rounded-lg bg-emerald-50 px-3 py-2 text-sm text-emerald-800">
          {done}
        </p>
      )}
      <Card title="Vides au dépôt">
        {balances.isPending ? (
          <Spinner />
        ) : balances.isError ? (
          <ErrorBox message={errorMessage(balances.error)} />
        ) : balances.data.items.length === 0 ? (
          <p className="text-sm text-slate-500">Aucun vide.</p>
        ) : (
          <>
            <ul className="space-y-1 text-sm">
              {balances.data.items.map((i) => (
                <li key={i.container_id} className="flex justify-between">
                  <span>{i.name}</span>
                  <span className="tabular-nums">
                    {formatInt(i.quantity)}
                    {manager && <span className="text-slate-500"> · {formatMoney(i.deposit_value)}</span>}
                  </span>
                </li>
              ))}
            </ul>
            {manager && (
              <p className="mt-2 flex justify-between border-t border-slate-100 pt-2 text-sm font-semibold">
                <span>Valeur de consigne</span>
                <span className="tabular-nums">{formatMoney(balances.data.total_deposit_value)}</span>
              </p>
            )}
          </>
        )}
      </Card>
      <Card title="Mouvements">
        <Journal />
      </Card>
      {manager && <Catalog />}
      <Sheet open={operating} onOpenChange={setOperating} title="Opération d'emballages">
        {operating && (
          <OperationForm
            onDone={(refund) => {
              setOperating(false)
              setDone(refund ? `Consigne remboursée : ${formatMoney(refund)} sortis de votre caisse.` : 'Opération enregistrée.')
            }}
          />
        )}
      </Sheet>
    </div>
  )
}
