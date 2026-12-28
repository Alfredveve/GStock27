import clsx from 'clsx'
import { ExternalLink, Globe, Printer } from 'lucide-react'
import { useEffect, useState } from 'react'
import { createPortal } from 'react-dom'
import { Link } from 'react-router'
import { useAuditLogs, useDepots } from '../api/queries'
import type { AuditLog } from '../api/types'
import { DataTable } from '../components/DataTable'
import { DateRange } from '../components/DateRange'
import { type DateRangeValue, NO_RANGE, rangeBounds } from '../lib/dateRange'
import { Sheet } from '../components/Sheet'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { actionLabel, CATEGORIES, changes, entityLabel, entityLink, fieldLabel, fieldValue } from '../features/audit/audit'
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

/** Tuile d'information (date, utilisateur, dépôt…) dans la fiche de détail. */
function Tile({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="min-w-0 rounded-xl border border-slate-200 bg-white p-3">
      <dt className="text-xs font-semibold tracking-wide text-slate-500">{label}</dt>
      <dd className="mt-1 min-w-0 truncate text-sm font-medium text-slate-900">{children}</dd>
    </div>
  )
}

/** Détail d'une entrée : contexte, motif, champs modifiés (avant → après), lien vers l'élément. */
function EntryDetail({ e, onPrint }: { e: AuditLog; onPrint?: (e: AuditLog) => void }) {
  const diff = changes(e.old_values, e.new_values)
  const link = entityLink(e.entity_type, e.entity_id)
  const modified = diff.filter((c) => c.context === undefined)
  const context = diff.filter((c) => c.context !== undefined)
  const category = CATEGORIES.find((c) => c.id !== '' && e.action.startsWith(`${c.id}.`))?.label
  return (
    <div data-audit-entry className="space-y-5 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          {category && (
            <span className="rounded-full bg-brand-50 px-2.5 py-0.5 text-xs font-semibold text-brand-800">{category}</span>
          )}
          <span className="rounded-full bg-slate-100 px-2.5 py-0.5 font-mono text-xs text-slate-600">{e.action}</span>
        </div>
        {onPrint && (
          <Button variant="secondary" onClick={() => onPrint(e)} className="print:hidden">
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
        )}
      </div>

      <dl className="grid gap-3 sm:grid-cols-2">
        <Tile label="Date">
          <span className="tabular-nums">{dateTime(e.created_at)}</span>
        </Tile>
        <Tile label="Utilisateur">{e.user_name ?? 'Système'}</Tile>
        <Tile label="Dépôt">{e.depot_code ?? 'Action globale'}</Tile>
        <Tile label="Élément">
          <span className="flex items-center gap-2">
            <span className="truncate">{entityLabel(e.entity_type)}</span>
            {link && (
              <Link
                to={link}
                className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-300 px-2 py-0.5 text-xs font-semibold text-brand-700 hover:bg-brand-50"
              >
                Ouvrir <ExternalLink className="size-3.5" aria-hidden />
              </Link>
            )}
          </span>
        </Tile>
        {e.ip_address && <Tile label="Adresse IP"><span className="tabular-nums">{e.ip_address}</span></Tile>}
      </dl>

      {e.reason && (
        <div className="rounded-xl border-l-4 border-l-brand-600 bg-brand-50/60 p-4">
          <p className="text-xs font-semibold tracking-wide text-brand-800">Motif</p>
          <p className="mt-1 whitespace-pre-wrap text-slate-900">{e.reason}</p>
        </div>
      )}

      {modified.length > 0 && (
        <section className="space-y-2">
          <h3 className="text-xs font-semibold tracking-wide text-slate-500">Changements</h3>
          <ul className="space-y-2">
            {modified.map((c) => (
              <li key={c.key} className="rounded-xl border border-slate-200 bg-white p-3">
                <p className="text-xs font-semibold text-slate-600">{fieldLabel(c.key)}</p>
                <div className="mt-1 flex flex-wrap items-baseline gap-x-2 gap-y-1 tabular-nums">
                  {c.before !== undefined && (
                    <span className="break-all text-slate-400 line-through">{fieldValue(c.key, c.before) || '—'}</span>
                  )}
                  {c.before !== undefined && c.after !== undefined && (
                    <span aria-hidden className="text-slate-400">→</span>
                  )}
                  {c.after !== undefined && (
                    <span className="break-all font-semibold text-brand-950">{fieldValue(c.key, c.after) || '—'}</span>
                  )}
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}

      {context.length > 0 && (
        <section className="space-y-2">
          <h3 className="text-xs font-semibold tracking-wide text-slate-500">État de l'élément avant l'action</h3>
          <dl className="grid gap-x-4 gap-y-2 rounded-xl bg-slate-50 p-4 sm:grid-cols-2">
            {context.map((c) => (
              <div key={c.key} className="min-w-0">
                <dt className="text-xs font-medium text-slate-500">{fieldLabel(c.key)}</dt>
                <dd className="break-all tabular-nums text-slate-900">{fieldValue(c.key, c.context)}</dd>
              </div>
            ))}
          </dl>
        </section>
      )}

      {diff.length === 0 && !e.reason && (
        <p className="rounded-xl bg-slate-50 p-4 text-center text-slate-500">Aucun détail enregistré.</p>
      )}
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
  const [dates, setDates] = useState<DateRangeValue>(NO_RANGE)
  const [open, setOpen] = useState<AuditLog | null>(null)
  // Copie d'impression : la fiche est fermée, puis imprimée depuis un bloc rendu sur body.
  const [printing, setPrinting] = useState<AuditLog | null>(null)
  useEffect(() => {
    if (!printing) return
    const t = window.setTimeout(() => {
      window.print()
      setPrinting(null)
    }, 0)
    return () => window.clearTimeout(t)
  }, [printing])
  const scope = admin && all ? null : depotId
  // Dates saisies : elles remplacent les raccourcis de période.
  const custom = dates.from !== '' || dates.to !== ''
  const bounds = rangeBounds(dates)
  const q = useAuditLogs(
    {
      depotId: scope,
      category: category || undefined,
      from: custom ? bounds.from : periodStart(period),
      to: bounds.to,
    },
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
        <Chips
          label="Période"
          value={period}
          options={PERIODS}
          onChange={(p) => {
            setPeriod(p)
            setDates(NO_RANGE)
          }}
        />
        <DateRange value={dates} onChange={setDates} label="Dates" />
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
        {open && <EntryDetail e={open} onPrint={(e) => { setPrinting(e); setOpen(null) }} />}
      </Sheet>
      {printing &&
        createPortal(
          <div data-audit-print className="hidden bg-white p-6 print:block">
            <EntryDetail e={printing} />
          </div>,
          document.body,
        )}
    </div>
  )
}
