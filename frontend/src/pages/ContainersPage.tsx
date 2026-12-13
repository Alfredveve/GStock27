import { ArrowLeft, Plus, Repeat } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useAllContainers, useContainerMovements, useDepotContainers } from '../api/queries'
import type { Container } from '../api/types'
import { DataTable } from '../components/DataTable'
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

function Journal() {
  const depotId = useAuth((s) => s.depotId)
  const q = useContainerMovements(depotId)
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  if (q.isPending) return <Spinner />
  if (q.isError) return <ErrorBox message={errorMessage(q.error)} />
  if (items.length === 0) return <p className="text-sm text-slate-500">Aucun mouvement.</p>
  return (
    <>
      <DataTable
        bare
        label="Mouvements d'emballages"
        rows={items}
        rowKey={(m) => String(m.id)}
        columns={[
          {
            key: 'date',
            header: 'Date',
            cell: (m) => <span className="whitespace-nowrap tabular-nums">{dateTime(m.created_at)}</span>,
          },
          {
            key: 'op',
            header: 'Opération',
            primary: true,
            cell: (m) => (
              <span className="block min-w-0">
                <span className="font-medium">{MOVEMENT_LABEL[m.movement_type]}</span>
                <span className="text-slate-600"> · {m.container_name}</span>
                {m.reason && <span className="block text-xs text-slate-500 italic">{m.reason}</span>}
              </span>
            ),
          },
          {
            key: 'party',
            header: 'Tiers / document',
            hideOnMobile: true,
            cell: (m) => {
              const doc =
                m.reference_type === 'sale'
                  ? `/sales/${m.reference_id}`
                  : m.reference_type === 'purchase'
                    ? `/purchases/${m.reference_id}`
                    : null
              return (
                <span className="text-slate-600">
                  {m.customer_name ? `Client ${m.customer_name}` : m.supplier_name ? `Fournisseur ${m.supplier_name}` : ''}
                  {doc && m.document_number && (
                    <Link to={doc} className="ml-2 whitespace-nowrap text-brand-700 underline">
                      {m.document_number}
                    </Link>
                  )}
                </span>
              )
            },
          },
          { key: 'user', header: 'Utilisateur', hideOnMobile: true, cell: (m) => m.user_name },
          {
            key: 'empty',
            header: 'Vides',
            align: 'right',
            cell: (m) =>
              m.empty_delta === 0 ? (
                ''
              ) : (
                <span className={m.empty_delta > 0 ? 'text-emerald-700' : 'text-red-700'}>{signed(m.empty_delta)}</span>
              ),
          },
          {
            key: 'party_delta',
            header: 'Tiers',
            align: 'right',
            cell: (m) => (m.party_delta === 0 ? '' : signed(m.party_delta)),
          },
        ]}
      />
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
        <DataTable
          bare
          label="Catalogue des emballages"
          rows={q.data}
          rowKey={(c) => c.id}
          onRowClick={setEdit}
          columns={[
            {
              key: 'name',
              header: 'Emballage',
              primary: true,
              cell: (c) => (
                <span className="flex flex-wrap items-center gap-2">
                  <span className="font-medium">{c.name}</span>
                  {!c.is_active && <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs text-slate-600">Inactif</span>}
                </span>
              ),
            },
            { key: 'code', header: 'Code', cell: (c) => <span className="text-slate-600">{c.code}</span> },
            { key: 'price', header: 'Prix de consigne', align: 'right', cell: (c) => formatMoney(c.deposit_price) },
          ]}
        />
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
            <DataTable
              bare
              label="Vides au dépôt"
              rows={balances.data.items}
              rowKey={(i) => i.container_id}
              columns={[
                { key: 'name', header: 'Emballage', primary: true, cell: (i) => i.name },
                { key: 'qty', header: 'Quantité', align: 'right', cell: (i) => formatInt(i.quantity) },
                ...(manager
                  ? [
                      {
                        key: 'value',
                        header: 'Valeur de consigne',
                        align: 'right' as const,
                        cell: (i: (typeof balances.data.items)[number]) => formatMoney(i.deposit_value),
                      },
                    ]
                  : []),
              ]}
            />
            {manager && (
              <p className="mt-3 flex justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm font-semibold">
                <span>Valeur totale de consigne</span>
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
