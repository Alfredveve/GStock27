import { ChevronDown } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useAuditLogs } from '../api/queries'
import type { AuditLog } from '../api/types'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { actionLabel, CATEGORIES, changes, entityLink } from '../features/audit/audit'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { isAdmin, useAuth } from '../stores/auth'

type Period = 'today' | '7d' | '30d' | 'all'
const PERIODS: { id: Period; label: string }[] = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
  { id: 'all', label: 'Tout' },
]

/** Début de période à minuit local (clé de requête stable dans la journée). */
function periodStart(p: Period): string | undefined {
  if (p === 'all') return undefined
  const d = new Date()
  d.setHours(0, 0, 0, 0)
  d.setDate(d.getDate() - (p === '7d' ? 6 : p === '30d' ? 29 : 0))
  return d.toISOString()
}

const select = 'mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500'

function Entry({ e }: { e: AuditLog }) {
  const [open, setOpen] = useState(false)
  const diff = changes(e.old_values, e.new_values)
  const link = entityLink(e.entity_type, e.entity_id)
  return (
    <li>
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-start gap-3 px-4 py-3 text-left hover:bg-slate-50"
      >
        <div className="min-w-0 flex-1">
          <p className="font-medium">
            {actionLabel(e.action)}
            {e.depot_code && <span className="ml-2 text-xs font-normal text-slate-500">{e.depot_code}</span>}
          </p>
          <p className="truncate text-xs text-slate-500">
            {dateTime(e.created_at)} · {e.user_name ?? 'Système'}
          </p>
          {e.reason && <p className="truncate text-xs text-slate-600 italic">{e.reason}</p>}
        </div>
        <ChevronDown className={`mt-1 size-4 shrink-0 text-slate-400 transition ${open ? 'rotate-180' : ''}`} aria-hidden />
      </button>
      {open && (
        <div className="space-y-2 px-4 pb-3 text-sm">
          {e.reason && <p className="whitespace-pre-wrap">Motif : {e.reason}</p>}
          {diff.length > 0 ? (
            <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 rounded-lg bg-slate-50 p-3 text-xs">
              {diff.map((c) => (
                <div key={c.key} className="contents">
                  <dt className="font-medium text-slate-600">{c.key}</dt>
                  <dd className="min-w-0 break-words tabular-nums">
                    {c.context !== undefined && <span className="text-slate-600">{c.context}</span>}
                    {c.before !== undefined && <span className="text-slate-500 line-through decoration-slate-400">{c.before}</span>}
                    {c.before !== undefined && c.after !== undefined && ' → '}
                    {c.after !== undefined && <span>{c.after}</span>}
                  </dd>
                </div>
              ))}
            </dl>
          ) : (
            <p className="text-xs text-slate-500">Aucun détail enregistré.</p>
          )}
          <p className="text-xs text-slate-500">
            {e.action} · {e.entity_type}
            {e.entity_id && (
              <>
                {' · '}
                {link ? (
                  <Link to={link} className="text-brand-700 underline">
                    ouvrir
                  </Link>
                ) : (
                  <span className="break-all">{e.entity_id}</span>
                )}
              </>
            )}
            {e.ip_address && ` · ${e.ip_address}`}
          </p>
        </div>
      )}
    </li>
  )
}

/** Journal d'audit : Admin (dépôt courant ou tous), Superuser (dépôt courant). Lecture seule. */
export function AuditPage() {
  const depotId = useAuth((s) => s.depotId)
  const admin = isAdmin(useAuth((s) => s.user))
  const [all, setAll] = useState(false)
  const [category, setCategory] = useState('')
  const [period, setPeriod] = useState<Period>('7d')
  const scope = admin && all ? null : depotId
  const q = useAuditLogs(
    { depotId: scope, category: category || undefined, from: periodStart(period) },
    scope !== null || admin,
  )
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Journal d'audit</h1>
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
        <label className="block text-sm font-medium">
          Catégorie
          <select value={category} onChange={(e) => setCategory(e.target.value)} className={select}>
            {CATEGORIES.map((c) => (
              <option key={c.id} value={c.id}>
                {c.label}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-sm font-medium">
          Période
          <select value={period} onChange={(e) => setPeriod(e.target.value as Period)} className={select}>
            {PERIODS.map((p) => (
              <option key={p.id} value={p.id}>
                {p.label}
              </option>
            ))}
          </select>
        </label>
        {admin && (
          <label className="col-span-2 flex min-h-11 items-center gap-2 text-sm sm:col-span-1 sm:mt-6">
            <input type="checkbox" checked={all} onChange={(e) => setAll(e.target.checked)} className="size-5 accent-brand-600" />
            Tous les dépôts (et actions globales)
          </label>
        )}
      </div>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune entrée.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {items.map((e) => (
            <Entry key={e.id} e={e} />
          ))}
        </ul>
      )}
      {q.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
