import { DataTable } from '../components/DataTable'
import clsx from 'clsx'
import { ArrowLeft, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useParams } from 'react-router'
import { useCancelInventory, useCountInventory, useInventory, useProducts, useValidateInventory } from '../api/queries'
import type { InventoryDetail, InventoryLine } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, FormActions, Spinner } from '../components/ui'
import { countPayload, diffSummary, type CountDrafts } from '../features/inventory/inventory'
import { InventoryStatusBadge } from '../features/inventory/StatusBadge'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

function Diff({ n }: { n: number }) {
  return (
    <span className={clsx('tabular-nums', n > 0 && 'text-emerald-700', n < 0 && 'text-red-700', n === 0 && 'text-slate-500')}>
      {n > 0 ? '+' : n < 0 ? '−' : '±'}
      {formatInt(Math.abs(n))}
    </span>
  )
}

/** Feuille de comptage : produits stockés actifs, un champ par conditionnement. */
function CountSheet({ inv }: { inv: InventoryDetail }) {
  const [search, setSearch] = useState('')
  const products = useProducts(useDeferredValue(search.trim()))
  const save = useCountInventory(inv.id)
  const [drafts, setDrafts] = useState<CountDrafts>({})
  const [errors, setErrors] = useState<Record<string, string>>({})
  const saved = new Map(inv.lines.map((l) => [l.packaging_id, l]))
  const r = countPayload(drafts, inv.lines)
  const pending = r.ok ? r.lines.length : 0
  const list = (products.data ?? []).filter((p) => p.track_stock && p.kind === 'product')

  return (
    <Card title="Comptage">
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Filtrer (nom, SKU)"
          aria-label="Filtrer les produits"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      <p className="mt-2 text-xs text-slate-500">
        Saisissez les quantités physiques par conditionnement (0 si aucun). Un champ vide n'est pas compté.
      </p>
      {products.isPending ? (
        <Spinner />
      ) : (
        <ul className="mt-2 divide-y divide-slate-100">
          {list.map((p) => (
            <li key={p.id} className="py-3">
              <p className="font-medium">{p.name}</p>
              <div className="mt-1 grid grid-cols-2 gap-2 sm:grid-cols-3">
                {[...p.packagings].filter((k) => k.is_active).reverse().map((k) => {
                  const line = saved.get(k.id)
                  return (
                    <label key={k.id} className="block text-sm">
                      <span className="text-slate-600">
                        {k.name}
                        {k.is_base ? '' : ` (${k.units_per_package})`}
                      </span>
                      <input
                        inputMode="numeric"
                        value={drafts[k.id] ?? ''}
                        placeholder={line ? String(line.counted_quantity) : ''}
                        onChange={(e) => {
                          setDrafts((d) => ({ ...d, [k.id]: e.target.value }))
                          save.reset()
                        }}
                        aria-invalid={!!errors[k.id]}
                        aria-label={`${p.name} — ${k.name}`}
                        className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 text-right tabular-nums outline-brand-500 aria-invalid:border-red-400"
                      />
                      {line && (
                        <span className="mt-0.5 block text-xs text-slate-500">
                          compté {formatInt(line.counted_quantity)} · écart <Diff n={line.difference} />
                        </span>
                      )}
                    </label>
                  )
                })}
              </div>
            </li>
          ))}
        </ul>
      )}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      {save.isSuccess && pending === 0 && <p className="text-sm text-emerald-700">Comptages enregistrés.</p>}
      <div className="sticky bottom-16 mt-3 md:bottom-0">
        <Button
          className="min-h-12 w-full shadow"
          loading={save.isPending}
          disabled={pending === 0 && r.ok}
          onClick={() => {
            if (!r.ok) return setErrors(r.errors)
            setErrors({})
            save.mutate({ lines: r.lines }, { onSuccess: () => setDrafts({}) })
          }}
        >
          Enregistrer {pending > 0 ? `${pending} comptage(s)` : 'les comptages'}
        </Button>
      </div>
    </Card>
  )
}

function Lines({ lines, manager }: { lines: InventoryLine[]; manager: boolean }) {
  const sorted = [...lines].sort((a, b) => a.product_name.localeCompare(b.product_name) || b.units_per_package - a.units_per_package)
  if (sorted.length === 0) return <p className="text-sm text-slate-500">Aucun comptage.</p>
  return (
    <DataTable
      bare
      label="Lignes comptées"
      rows={sorted}
      rowKey={(l) => l.id}
      columns={[
        { key: 'product', header: 'Produit', primary: true, cell: (l) => <span className="font-medium">{l.product_name}</span> },
        { key: 'pack', header: 'Conditionnement', cell: (l) => l.packaging_name },
        { key: 'expected', header: 'Théorique', align: 'right', cell: (l) => formatInt(l.expected_quantity) },
        { key: 'counted', header: 'Compté', align: 'right', cell: (l) => formatInt(l.counted_quantity) },
        { key: 'diff', header: 'Écart', align: 'right', cell: (l) => <Diff n={l.difference} /> },
        ...(manager
          ? [
              {
                key: 'value',
                header: 'Écart de valeur',
                align: 'right' as const,
                cell: (l: InventoryLine) => (l.value_delta != null ? formatMoney(l.value_delta) : '—'),
              },
            ]
          : []),
        { key: 'by', header: 'Compté par', hideOnMobile: true, cell: (l) => l.counted_by_name },
      ]}
    />
  )
}

function ManagerActions({ inv }: { inv: InventoryDetail }) {
  const validate = useValidateInventory(inv.id)
  const cancel = useCancelInventory(inv.id)
  const [confirm, setConfirm] = useState(false)
  const [cancelling, setCancelling] = useState(false)
  const [reason, setReason] = useState('')
  const s = diffSummary(inv.lines)
  return (
    <Card title="Clôture">
      {!confirm ? (
        <div className="grid gap-2 sm:grid-cols-2">
          <Button className="min-h-12" disabled={inv.lines.length === 0} onClick={() => setConfirm(true)}>
            Valider l'inventaire
          </Button>
          <Button variant="secondary" className="min-h-12" onClick={() => setCancelling(true)}>
            Annuler l'inventaire
          </Button>
        </div>
      ) : (
        <div role="alert" className="space-y-3">
          <p className="text-sm">
            {formatInt(s.counted)} conditionnement(s) compté(s) : <strong className="text-emerald-700">{s.surplus} en surplus</strong>,{' '}
            <strong className="text-red-700">{s.missing} manquant(s)</strong>, {s.equal} conforme(s). Les écarts seront appliqués au
            stock courant (surplus valorisés au CUMP, manquants sortis au CUMP) ; les conditionnements non comptés restent inchangés.
            Opération journalisée et définitive.
          </p>
          {validate.isError && <ErrorBox message={errorMessage(validate.error)} />}
          <div className="grid gap-2 sm:grid-cols-2">
            <Button className="min-h-12" loading={validate.isPending} onClick={() => validate.mutate(undefined)}>
              Confirmer la validation
            </Button>
            <Button variant="secondary" className="min-h-12" disabled={validate.isPending} onClick={() => setConfirm(false)}>
              Retour
            </Button>
          </div>
        </div>
      )}
      <Sheet open={cancelling} onOpenChange={setCancelling} title="Annuler l'inventaire" busy={cancel.isPending}>
        <form
          className="space-y-3"
          onSubmit={(e) => {
            e.preventDefault()
            if (reason.trim()) cancel.mutate({ reason: reason.trim() }, { onSuccess: () => setCancelling(false) })
          }}
        >
          <p className="text-sm text-slate-600">Les comptages sont abandonnés ; le stock n'est pas modifié.</p>
          <label className="block text-sm font-medium">
            Motif (journalisé)
            <input
              value={reason}
              maxLength={500}
              onChange={(e) => setReason(e.target.value)}
              className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
            />
          </label>
          {cancel.isError && <ErrorBox message={errorMessage(cancel.error)} />}
          <FormActions>
            <Button type="submit" loading={cancel.isPending} disabled={!reason.trim()} className="min-h-12 sm:min-h-10">
              Annuler l'inventaire
            </Button>
          </FormActions>
        </form>
      </Sheet>
    </Card>
  )
}

export function InventoryPage() {
  const { id } = useParams()
  const manager = isManager(useAuth((s) => s.user))
  const q = useInventory(id)
  return (
    <div className="space-y-3">
      <Link to="/inventories" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Inventaires
      </Link>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <>
          <header>
            <h1 className="flex flex-wrap items-center gap-2 text-2xl font-extrabold">
              Inventaire {q.data.number} <InventoryStatusBadge status={q.data.status} />
            </h1>
            <p className="text-xs text-slate-500">
              Ouvert le {dateTime(q.data.opened_at)} par {q.data.opened_by_name}
              {q.data.closed_at && ` · clos le ${dateTime(q.data.closed_at)} par ${q.data.closed_by_name ?? '—'}`}
            </p>
            {q.data.notes && <p className="mt-1 text-sm">{q.data.notes}</p>}
            {q.data.close_reason && <p className="mt-1 text-sm text-slate-600 italic">Motif : {q.data.close_reason}</p>}
          </header>
          {q.data.status === 'validated' && manager && q.data.value_delta != null && (
            <Card>
              <p className="text-[0.8125rem] font-semibold text-slate-500">Écart de valeur</p>
              <p className="text-2xl font-bold tabular-nums">{formatMoney(q.data.value_delta)}</p>
            </Card>
          )}
          {q.data.status === 'open' && <CountSheet inv={q.data} />}
          <Card title={`Comptages (${q.data.lines.length})`}>
            <Lines lines={q.data.lines} manager={manager} />
          </Card>
          {q.data.status === 'open' && manager && <ManagerActions inv={q.data} />}
        </>
      )}
    </div>
  )
}
