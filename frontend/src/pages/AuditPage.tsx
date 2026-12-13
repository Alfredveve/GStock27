import clsx from 'clsx'
import { ExternalLink, Globe } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useAuditLogs, useDepots } from '../api/queries'
import type { AuditLog } from '../api/types'
import { DataTable } from '../components/DataTable'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { actionLabel, CATEGORIES, changes, entityLabel, entityLink } from '../features/audit/audit'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { isAdmin, useAuth } from '../stores/auth'
import { Chips } from './SalesPage'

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

const select = 'min-h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm outline-brand-500'

/** Détail d'une entrée : contexte, motif, champs modifiés (avant → après), lien vers l'élément. */
function EntryDetail({ e }: { e: AuditLog }) {
  const diff = changes(e.old_values, e.new_values)
  const link = entityLink(e.entity_type, e.entity_id)
  const modified = diff.filter((c) => c.context === undefined)
  const context = diff.filter((c) => c.context !== undefined)
  return (
    <div className="space-y-4 text-sm">
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
        <dt className="text-slate-500">Date</dt>
        <dd className="tabular-nums">{dateTime(e.created_at)}</dd>
        <dt className="text-slate-500">Utilisateur</dt>
        <dd>{e.user_name ?? 'Système'}</dd>
        <dt className="text-slate-500">Dépôt</dt>
        <dd>{e.depot_code ?? 'Action globale'}</dd>
        <dt className="text-slate-500">Élément</dt>
        <dd className="flex flex-wrap items-center gap-2">
          {entityLabel(e.entity_type)}
          {link && (
            <Link to={link} className="inline-flex items-center gap-1 font-medium text-brand-700 hover:underline">
              Ouvrir <ExternalLink className="size-3.5" aria-hidden />
            </Link>
          )}
        </dd>
        {e.ip_address && (
          <>
            <dt className="text-slate-500">Adresse IP</dt>
            <dd className="tabular-nums">{e.ip_address}</dd>
          </>
        )}
        <dt className="text-slate-500">Code</dt>
        <dd className="font-mono text-xs text-slate-600">{e.action}</dd>
      </dl>

      {e.reason && (
        <div className="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2">
          <p className="text-xs font-semibold text-slate-500">Motif</p>
          <p className="whitespace-pre-wrap">{e.reason}</p>
        </div>
      )}

      {modified.length > 0 && (
        <section>
          <h3 className="mb-2 text-xs font-semibold text-slate-500">Changements</h3>
          <div className="table-frame">
            <table className="w-full text-xs">
              <thead>
                <tr>
                  <th className="text-left">Champ</th>
                  <th className="text-left">Avant</th>
                  <th className="text-left">Après</th>
                </tr>
              </thead>
              <tbody>
                {modified.map((c) => (
                  <tr key={c.key}>
                    <td className="font-medium text-slate-600">{c.key}</td>
                    <td className="break-all text-slate-500 tabular-nums">{c.before ?? ''}</td>
                    <td className="break-all tabular-nums">{c.after ?? ''}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}

      {context.length > 0 && (
        <section>
          <h3 className="mb-2 text-xs font-semibold text-slate-500">État de l'élément avant l'action</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 rounded-lg border border-slate-200 p-3 text-xs">
            {context.map((c) => (
              <div key={c.key} className="contents">
                <dt className="font-medium text-slate-600">{c.key}</dt>
                <dd className="min-w-0 break-all tabular-nums">{c.context}</dd>
              </div>
            ))}
          </dl>
        </section>
      )}

      {diff.length === 0 && !e.reason && <p className="text-slate-500">Aucun détail enregistré.</p>}
    </div>
  )
}

/** Journal d'audit : Admin (dépôt courant ou tous), Superuser (dépôt courant). Lecture seule. */
export function AuditPage() {
  const depotId = useAuth((s) => s.depotId)
  const admin = isAdmin(useAuth((s) => s.user))
  const depots = useDepots()
  const [all, setAll] = useState(false)
  const [category, setCategory] = useState('')
  const [period, setPeriod] = useState<Period>('7d')
  const [open, setOpen] = useState<AuditLog | null>(null)
  const scope = admin && all ? null : depotId
  const q = useAuditLogs(
    { depotId: scope, category: category || undefined, from: periodStart(period) },
    scope !== null || admin,
  )
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  const depot = depots.data?.find((d) => d.id === depotId)

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-extrabold">Journal d'audit</h1>
        <p className="text-sm text-slate-500">
          Actions sensibles enregistrées (annulations, retours, ajustements, réglages…), en lecture seule.{' '}
          {all ? 'Tous les dépôts et actions globales.' : depot ? `Dépôt ${depot.code}, ${depot.name}.` : ''}
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Chips label="Période" value={period} options={PERIODS} onChange={setPeriod} />
        <select
          aria-label="Catégorie"
          value={category}
          onChange={(e) => setCategory(e.target.value)}
          className={clsx(select, 'w-full sm:w-auto')}
        >
          {CATEGORIES.map((c) => (
            <option key={c.id} value={c.id}>
              {c.id === '' ? 'Toutes les catégories' : c.label}
            </option>
          ))}
        </select>
        {admin && (
          <button
            type="button"
            aria-pressed={all}
            onClick={() => setAll((a) => !a)}
            className={clsx(
              'inline-flex min-h-10 items-center gap-2 rounded-lg px-3 text-sm',
              all ? 'bg-brand-600 text-white' : 'border border-slate-300 bg-white text-slate-700 hover:bg-slate-50',
            )}
          >
            <Globe className="size-4" aria-hidden />
            Tous les dépôts
          </button>
        )}
      </div>

      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : items.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">
          Aucune action enregistrée sur cette période.
        </p>
      ) : (
        <>
          <DataTable
            label="Journal d'audit"
            rows={items}
            rowKey={(e) => String(e.id)}
            onRowClick={setOpen}
            columns={[
              {
                key: 'date',
                header: 'Date',
                cell: (e) => <span className="whitespace-nowrap tabular-nums">{dateTime(e.created_at)}</span>,
              },
              {
                key: 'action',
                header: 'Action',
                primary: true,
                cell: (e) => (
                  <span className="block min-w-0">
                    <span className="font-medium">{actionLabel(e.action)}</span>
                    {e.reason && <span className="block max-w-md truncate text-xs text-slate-500">{e.reason}</span>}
                  </span>
                ),
              },
              { key: 'user', header: 'Utilisateur', cell: (e) => e.user_name ?? 'Système' },
              { key: 'entity', header: 'Élément', hideOnMobile: true, cell: (e) => entityLabel(e.entity_type) },
              ...(all
                ? [
                    {
                      key: 'depot',
                      header: 'Dépôt',
                      cell: (e: AuditLog) => e.depot_code ?? <span className="text-slate-500">Global</span>,
                    },
                  ]
                : []),
            ]}
          />
          <p className="text-xs text-slate-500">
            {items.length} entrée(s) affichée(s). Cliquez sur une ligne pour voir le détail.
          </p>
        </>
      )}
      {q.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}

      <Sheet open={open !== null} onOpenChange={(o) => !o && setOpen(null)} title={open ? actionLabel(open.action) : ''}>
        {open && <EntryDetail e={open} />}
      </Sheet>
    </div>
  )
}
