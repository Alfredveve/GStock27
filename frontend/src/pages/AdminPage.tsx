import clsx from 'clsx'
import { ChevronRight, Plus } from 'lucide-react'
import { useState } from 'react'
import { useSearchParams } from 'react-router'
import { useAllDepots, useUsers } from '../api/queries'
import type { AdminUser, DepotDetail } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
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
const row = 'flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-slate-50'
const list = 'divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white'

function Users() {
  const users = useUsers()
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
        <ul className={list}>
          {users.data.filter((u) => !u.pending_approval).map((u) => (
            <li key={u.id}>
              <button type="button" className={row} onClick={() => setEdit(u)}>
                <div className="min-w-0 flex-1">
                  <p className={clsx('flex flex-wrap items-center gap-2 font-medium', !u.is_active && 'text-slate-500')}>
                    {u.full_name} {!u.is_active && <Inactive />} {u.must_change_password && <Temporary />}
                  </p>
                  <p className="truncate text-xs text-slate-500">
                    {u.username} · {ROLE_LABEL[u.role]} ·{' '}
                    {u.role === 'admin' ? 'tous les dépôts' : u.depot_ids.map((id) => code.get(id) ?? '?').join(', ') || 'aucun dépôt'}
                  </p>
                  <p className="text-xs text-slate-400">
                    {u.last_login_at ? `Dernière connexion ${dateTime(u.last_login_at)}` : 'Jamais connecté'}
                  </p>
                </div>
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </button>
            </li>
          ))}
        </ul>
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
        <ul className={list}>
          {depots.data.map((d) => (
            <li key={d.id}>
              <button type="button" className={row} onClick={() => setEdit(d)}>
                <div className="min-w-0 flex-1">
                  <p className={clsx('flex flex-wrap items-center gap-2 font-medium', !d.is_active && 'text-slate-500')}>
                    {d.code} — {d.name} {!d.is_active && <Inactive />}
                  </p>
                  <p className="truncate text-xs text-slate-500">
                    {d.kind === 'magasin' ? 'Magasin' : 'Dépôt'}
                    {d.address && ` · ${d.address}`}
                    {d.phone && ` · ${d.phone}`}
                  </p>
                </div>
                <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />
              </button>
            </li>
          ))}
        </ul>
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
] as const

export function AdminPage() {
  const [params, setParams] = useSearchParams()
  const tab = TABS.find((t) => t.id === params.get('tab'))?.id ?? 'users'
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Administration</h1>
      <div role="tablist" className="flex gap-1 rounded-lg bg-slate-200/70 p-1">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={tab === t.id}
            onClick={() => setParams(t.id === 'users' ? {} : { tab: t.id }, { replace: true })}
            className={clsx('min-h-10 flex-1 rounded-md text-sm font-medium', tab === t.id ? 'bg-white shadow-sm' : 'text-slate-600')}
          >
            {t.label}
          </button>
        ))}
      </div>
      {tab === 'users' ? <Users /> : tab === 'depots' ? <Depots /> : <CurrencyForm />}
    </div>
  )
}
