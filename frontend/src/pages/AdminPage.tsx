import { DataTable } from '../components/DataTable'
import { Plus } from 'lucide-react'
import { useState } from 'react'
import { useSearchParams } from 'react-router'
import { useAllDepots, useUsers, useUsersPaged } from '../api/queries'
import type { AdminUser, DepotDetail } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner, Tabs } from '../components/ui'
import { MarginForm } from '../features/admin/MarginForm'
import { AccountRequests } from '../features/admin/AccountRequests'
import { CurrencyForm } from '../features/admin/CurrencyForm'
import { ROLE_LABEL } from '../features/admin/admin'
import { DepotForm } from '../features/admin/DepotForm'
import { UserForm } from '../features/admin/UserForm'
import { RateForm } from '../features/commissions/RateForm'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'

const Inactive = () => <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
const Temporary = () => (
  <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-normal text-amber-900">Mot de passe temporaire</span>
)

function Users() {
  const users = useUsers()
  const paged = useUsersPaged()
  const depots = useAllDepots()
  const code = new Map((depots.data ?? []).map((d) => [d.id, d.code]))
  const [edit, setEdit] = useState<AdminUser | 'new' | null>(null)
  return (
    <>
      <Button onClick={() => setEdit('new')}>
        <Plus className="size-4" aria-hidden /> Utilisateur
      </Button>
      {users.isPending ? (
        <Spinner />
      ) : users.isError ? (
        <ErrorBox message={errorMessage(users.error)} />
      ) : (
        <>
        <AccountRequests users={users.data} />
        <DataTable
          label="Utilisateurs"
          rows={(paged.data ?? []).filter((u) => !u.pending_approval)}
          rowKey={(u) => u.id}
          onRowClick={setEdit}
          rowClassName={(u) => (u.is_active ? undefined : 'text-slate-500')}
          columns={[
            {
              key: 'name',
              header: 'Nom',
              primary: true,
              cell: (u) => (
                <span className="flex flex-wrap items-center gap-2 font-medium">
                  {u.full_name} {!u.is_active && <Inactive />} {u.must_change_password && <Temporary />}
                </span>
              ),
            },
            { key: 'username', header: 'Identifiant', cell: (u) => u.username },
            { key: 'role', header: 'Rôle', cell: (u) => ROLE_LABEL[u.role] },
            {
              key: 'depots',
              header: 'Dépôts',
              cell: (u) =>
                u.role === 'admin'
                  ? 'tous les dépôts'
                  : u.depot_ids.map((id) => code.get(id) ?? '?').join(', ') || 'aucun dépôt',
            },
            {
              key: 'login',
              header: 'Dernière connexion',
              hideOnMobile: true,
              cell: (u) => (u.last_login_at ? dateTime(u.last_login_at) : 'Jamais'),
            },
          ]}
        />
        {paged.hasNextPage && (
          <Button variant="secondary" className="mt-3 w-full" loading={paged.isFetchingNextPage} onClick={() => paged.fetchNextPage()}>
            Charger plus
          </Button>
        )}
        </>
      )}
      <Sheet open={edit !== null} onOpenChange={(o) => !o && setEdit(null)} title={edit === 'new' ? 'Nouvel utilisateur' : "Modifier l'utilisateur"}>
        {edit !== null && <UserForm user={edit === 'new' ? undefined : edit} onDone={() => setEdit(null)} />}
        {edit !== null && edit !== 'new' && !edit.pending_approval && <RateForm userId={edit.id} />}
      </Sheet>
    </>
  )
}

function Depots() {
  const depots = useAllDepots()
  const [edit, setEdit] = useState<DepotDetail | 'new' | null>(null)
  return (
    <>
      <Button onClick={() => setEdit('new')}>
        <Plus className="size-4" aria-hidden /> Dépôt
      </Button>
      {depots.isPending ? (
        <Spinner />
      ) : depots.isError ? (
        <ErrorBox message={errorMessage(depots.error)} />
      ) : (
        <DataTable
          label="Dépôts"
          rows={depots.data}
          rowKey={(d) => d.id}
          onRowClick={setEdit}
          rowClassName={(d) => (d.is_active ? undefined : 'text-slate-500')}
          columns={[
            { key: 'code', header: 'Code', primary: true, cell: (d) => <span className="font-medium">{d.code}</span> },
            {
              key: 'name',
              header: 'Nom',
              cell: (d) => (
                <span className="flex flex-wrap items-center gap-2">
                  {d.name} {!d.is_active && <Inactive />}
                </span>
              ),
            },
            { key: 'kind', header: 'Type', cell: (d) => (d.kind === 'magasin' ? 'Magasin' : 'Dépôt') },
            { key: 'address', header: 'Adresse', hideOnMobile: true, cell: (d) => d.address || '—' },
            { key: 'phone', header: 'Téléphone', hideOnMobile: true, cell: (d) => d.phone || '—' },
          ]}
        />
      )}
      {depots.hasNextPage && (
        <Button variant="secondary" className="mt-3 w-full" loading={depots.isFetchingNextPage} onClick={() => depots.fetchNextPage()}>
          Charger plus
        </Button>
      )}
      <Sheet open={edit !== null} onOpenChange={(o) => !o && setEdit(null)} title={edit === 'new' ? 'Nouveau dépôt' : 'Modifier le dépôt'}>
        {edit !== null && <DepotForm depot={edit === 'new' ? undefined : edit} onDone={() => setEdit(null)} />}
      </Sheet>
    </>
  )
}

const TABS = [
  { id: 'users', label: 'Utilisateurs' },
  { id: 'depots', label: 'Dépôts' },
  { id: 'currency', label: 'Devise' },
  { id: 'margin', label: 'Marge' },
] as const

export function AdminPage() {
  const [params, setParams] = useSearchParams()
  const tab = TABS.find((t) => t.id === params.get('tab'))?.id ?? 'users'
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Administration</h1>
      <Tabs
        label="Administration"
        items={TABS}
        value={tab}
        onChange={(id) => setParams(id === 'users' ? {} : { tab: id }, { replace: true })}
      />
      {tab === 'users' ? <Users /> : tab === 'depots' ? <Depots /> : tab === 'currency' ? <CurrencyForm /> : <MarginForm />}
    </div>
  )
}
