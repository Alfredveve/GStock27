import clsx from 'clsx'
import { ArrowDownRight, ArrowUpRight, Boxes, Container, Download, Factory, Minus, Users, Wallet } from 'lucide-react'
import { useMemo, useState, type ReactNode } from 'react'
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'
import { useDashboard, useDepots, useSalesReport } from '../api/queries'
import type { Dashboard } from '../api/types'
import { DataTable } from '../components/DataTable'
import { Button, Card, ErrorBox, KpiCard, Spinner } from '../components/ui'
import {
  change,
  chartRange,
  daysOf,
  PERIOD_TEXT,
  PRESETS,
  previousRange,
  PREVIOUS_TEXT,
  rangeFor,
  type Preset,
} from '../features/dashboard/period'
import { isZero } from '../features/pos/totals'
import { api, errorMessage } from '../lib/api'
import { chartNumber, formatInt, formatMoney, subtractDecimal } from '../lib/money'
import { useAuth } from '../stores/auth'

const BAR_COLOR = '#1d6676' // pétrole de la marque (brand-600 éclairci), contraste ≥ 3:1 sur blanc
const GRID = '#e5eaec'
const TICK = '#64748b'

const METHOD_LABEL: Record<string, string> = {
  cash: 'Espèces (nettes)',
  card: 'Carte',
  mobile_money: 'Mobile money',
  credit: 'Crédit client',
  bank_transfer: 'Virement',
}

/** Taux d'affichage (approché, jamais réutilisé en calcul). */
function rate(part: string, whole: string): string | null {
  const w = chartNumber(whole)
  if (w === 0) return null
  return `${((chartNumber(part) / w) * 100).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} %`
}

/** Part en % (0–100) pour les jauges d'affichage. */
function share(part: string, whole: string): number {
  const w = chartNumber(whole)
  if (w <= 0) return 0
  return Math.min(100, Math.max(0, (chartNumber(part) / w) * 100))
}

/** Évolution par rapport à la période précédente : flèche + texte, jamais la couleur seule. */
function Delta({ current, previous, against }: { current: string; previous?: string; against?: string }) {
  if (previous === undefined) return null
  const pct = change(current, previous)
  if (pct === null) return null
  const Icon = pct > 0 ? ArrowUpRight : pct < 0 ? ArrowDownRight : Minus
  return (
    <span
      className={clsx(
        'inline-flex items-center gap-1 text-xs font-semibold tabular-nums',
        pct > 0 ? 'text-emerald-700' : pct < 0 ? 'text-red-700' : 'text-slate-500',
      )}
    >
      <Icon className="size-3.5" aria-hidden />
      {pct > 0 ? '+' : pct < 0 ? '−' : ''}
      {Math.abs(pct).toLocaleString('fr-FR')} %
      {against ? (
        <span className="font-normal text-slate-500">vs {against}</span>
      ) : (
        <span className="sr-only">par rapport à la période précédente</span>
      )}
    </span>
  )
}

function Stat({ label, value, hint, delta }: { label: string; value: string; hint?: string | null; delta?: ReactNode }) {
  return (
    <div className="min-w-0">
      <dt className="text-[0.8125rem] font-semibold text-slate-500">{label}</dt>
      <dd className="mt-1 truncate text-xl font-extrabold tracking-tight text-brand-950 tabular-nums">{value}</dd>
      {hint && <dd className="mt-0.5 text-xs text-slate-500">{hint}</dd>}
      {delta && <dd className="mt-0.5">{delta}</dd>}
    </div>
  )
}

/** Activité de la période : le chiffre d'affaires porte la page. */
function PeriodSummary({ d, prev, label, against }: { d: Dashboard; prev?: Dashboard; label: string; against: string }) {
  const s = d.sales
  const p = prev?.sales
  const marginRate = rate(s.margin, s.revenue)
  const meter = share(s.margin, s.revenue)
  const basket = s.sales_count > 0 ? Math.round(chartNumber(s.revenue) / s.sales_count).toString() : null
  return (
    <section
      aria-labelledby="period-title"
      className="grid gap-4 rounded-xl border border-slate-200/90 bg-white p-4 shadow-xs md:p-5 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)] lg:gap-8"
    >
      <div>
        <h2 id="period-title" className="text-sm font-bold text-slate-500">
          Chiffre d'affaires net, {label}
        </h2>
        <p className="mt-2 text-2xl leading-none font-extrabold tracking-tighter text-brand-950 tabular-nums sm:text-3xl">
          {formatMoney(s.revenue)}
        </p>
        <p className="mt-2 text-xs text-slate-500">
          {p && change(s.revenue, p.revenue) === null ? (
            `Aucun chiffre d'affaires sur ${against} : pas de comparaison.`
          ) : (
            <Delta current={s.revenue} previous={p?.revenue} against={against} />
          )}
        </p>
        <p className="mt-2 text-sm text-slate-500">
          {formatInt(s.sales_count)} vente(s), {formatInt(s.cancelled_count)} annulée(s)
          {s.returns_count > 0 && (
            <>
              , {formatInt(s.returns_count)} retour(s) pour −{formatMoney(s.returns_total)}
            </>
          )}
        </p>
        <div className="mt-6">
          <div className="flex items-baseline justify-between gap-3 text-sm">
            <span className="font-semibold text-slate-700">
              Marge <span className="text-brand-950 tabular-nums">{formatMoney(s.margin)}</span>
            </span>
            <span className="font-bold text-brand-700 tabular-nums">{marginRate ?? '—'}</span>
          </div>
          <p className="mt-1">
            <Delta current={s.margin} previous={p?.margin} />
          </p>
          <div
            className="mt-2 h-2.5 overflow-hidden rounded-full bg-slate-100"
            role="meter"
            aria-label="Taux de marge"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(meter)}
          >
            <div className="h-full rounded-full bg-brand-600" style={{ width: `${meter}%` }} />
          </div>
        </div>
      </div>
      <dl className="grid grid-cols-2 gap-x-4 gap-y-4 border-t border-slate-100 pt-4 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-8">
        <Stat
          label="Ventes"
          value={formatInt(s.sales_count)}
          hint={basket && `Panier moyen ${formatMoney(basket)}`}
          delta={p && <Delta current={String(s.sales_count)} previous={String(p.sales_count)} />}
        />
        <Stat
          label="Remises accordées"
          value={formatMoney(s.discount_total)}
          hint={rate(s.discount_total, s.gross_revenue) && `${rate(s.discount_total, s.gross_revenue)} du CA brut`}
        />
        <Stat label="Achats reçus" value={formatMoney(d.purchases.value)} hint={`${formatInt(d.purchases.count)} réception(s)`} />
        <Stat label="Consignes encaissées" value={formatMoney(s.deposit_total)} hint="Hors chiffre d'affaires" />
      </dl>
    </section>
  )
}

/** Soldes à l'instant (indépendants de la période). */
function Situation({ d }: { d: Dashboard }) {
  const low = d.stock.low_stock_count
  const regularize = d.stock.to_regularize ?? 0
  return (
    <section aria-labelledby="situation-title" className="space-y-3">
      <h2 id="situation-title" className="text-[0.9375rem] font-bold text-slate-900">
        Situation actuelle
      </h2>
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
        <KpiCard
          icon={Boxes}
          label="Valeur du stock"
          value={formatMoney(d.stock.stock_value)}
          hint={
            regularize > 0
              ? `${formatInt(regularize)} produit(s) à régulariser`
              : low > 0
                ? `${formatInt(low)} produit(s) sous le seuil`
                : `${formatInt(d.stock.products_in_stock)} produit(s) en stock`
          }
          alert={low > 0 || regularize > 0}
          to={regularize > 0 ? '/stock?filter=regularize' : '/stock'}
          accent="brand"
          compact
        />
        <KpiCard
          icon={Wallet}
          accent="emerald"
          compact
          label="Espèces en caisse"
          value={formatMoney(d.open_cash.value)}
          hint={`${formatInt(d.open_cash.count)} caisse(s) ouverte(s)`}
          to="/cash"
        />
        <KpiCard
          icon={Users}
          accent="amber"
          compact
          label="Créances clients"
          value={formatMoney(d.receivables.value)}
          hint={`${formatInt(d.receivables.count)} client(s), tous dépôts`}
          to="/customers"
        />
        <KpiCard
          icon={Factory}
          accent="rose"
          compact
          label="Dettes fournisseurs"
          value={formatMoney(d.payables.value)}
          hint={`${formatInt(d.payables.count)} fournisseur(s), tous dépôts`}
          to="/suppliers"
        />
        <KpiCard
          icon={Container}
          accent="slate"
          compact
          label="Vides au dépôt"
          value={formatMoney(d.containers.empties.value)}
          hint={`${formatMoney(d.containers.held_by_customers.value)} chez les clients`}
          to="/containers"
        />
      </div>
    </section>
  )
}

function SalesChart({ depotId, preset }: { depotId: string; preset: Preset }) {
  const period = useMemo(() => chartRange(preset), [preset])
  const q = useSalesReport(depotId, 'day', period.from, period.to)
  // Un point par jour de la période, y compris les jours sans vente (sinon l'axe saute des jours).
  const data = useMemo(() => {
    if (!q.data) return []
    const byDay = new Map(q.data.rows.map((r) => [r.label, r]))
    return daysOf(period).map((day) => {
      const r = byDay.get(day)
      return {
        day: day.slice(5).split('-').reverse().join('/'),
        revenue: r ? chartNumber(r.revenue) : 0,
        label: formatMoney(r?.revenue ?? '0'),
        returns: r && !isZero(r.returns) ? formatMoney(r.returns) : null,
        count: r?.sales_count ?? 0,
      }
    })
  }, [q.data, period])
  // Aucun jour non nul (période vide, ou ventes annulées / intégralement remboursées) : pas de grille vide.
  const empty = data.every((x) => x.revenue === 0)
  const days = data.length
  const download = (format: 'xlsx' | 'pdf') =>
    api.download(`/depots/${depotId}/reports/sales/export`, {
      format,
      group_by: 'day',
      from: period.from,
      to: period.to,
      tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
    })

  return (
    <Card
      className="h-full"
      title={
        <>
          Chiffre d'affaires net par jour, {preset === 'month' ? 'mois en cours' : `${days || (preset === '30d' ? 30 : 7)} derniers jours`}
          {q.data && (
            <span className="mt-0.5 block text-sm font-semibold text-slate-500 tabular-nums">
              Total {formatMoney(q.data.totals.revenue)}, marge {formatMoney(q.data.totals.margin)}
            </span>
          )}
        </>
      }
      action={
        <div className="flex gap-1">
          <Button variant="ghost" onClick={() => download('xlsx')} aria-label="Exporter en Excel">
            <Download className="size-4" aria-hidden /> Excel
          </Button>
          <Button variant="ghost" onClick={() => download('pdf')} aria-label="Exporter en PDF">
            <Download className="size-4" aria-hidden /> PDF
          </Button>
        </div>
      }
    >
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : empty ? (
        <p className="py-10 text-center text-sm text-slate-500">Aucune vente sur la période.</p>
      ) : (
        <div className="h-64">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={data} margin={{ top: 8, right: 8, bottom: 0, left: 0 }}>
              <CartesianGrid vertical={false} stroke={GRID} />
              <XAxis
                dataKey="day"
                tickLine={false}
                axisLine={{ stroke: GRID }}
                tick={{ fontSize: 12, fill: TICK }}
                interval="preserveStartEnd"
                minTickGap={16}
              />
              <YAxis
                width={72}
                allowDecimals={false}
                domain={[0, 'auto']}
                tickLine={false}
                axisLine={false}
                tick={{ fontSize: 12, fill: TICK }}
                tickFormatter={(v: number) => v.toLocaleString('fr-FR')}
              />
              <Tooltip
                cursor={{ fill: '#eef4f5' }}
                content={({ active, payload }) => {
                  const p = payload?.[0]?.payload as (typeof data)[number] | undefined
                  if (!active || !p) return null
                  return (
                    <div className="rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm shadow-lg shadow-brand-950/10">
                      <p className="text-xs font-semibold text-slate-500">{p.day}</p>
                      <p className="text-base font-extrabold text-brand-950 tabular-nums">{p.label}</p>
                      {p.returns && <p className="text-xs text-slate-500 tabular-nums">dont retours −{p.returns}</p>}
                      <p className="text-xs text-slate-500">{p.count} vente(s)</p>
                    </div>
                  )
                }}
              />
              <Bar dataKey="revenue" fill={BAR_COLOR} maxBarSize={28} radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </div>
      )}
    </Card>
  )
}

const REFUNDED: Record<string, string> = { cash: 'en espèces', credit: 'au compte client', other: 'hors caisse' }

function Payments({ d }: { d: Dashboard }) {
  const entries = Object.entries(d.sales.payments)
  const sum = entries.reduce((acc, [, a]) => acc + chartNumber(a), 0)
  return (
    <Card title="Encaissements par moyen de paiement" className="h-full">
      {entries.length === 0 ? (
        <p className="py-6 text-center text-sm text-slate-500">Aucun encaissement sur la période.</p>
      ) : (
        <dl className="space-y-3.5 text-sm">
          {entries.map(([method, amount]) => {
            const pct = sum > 0 ? Math.max(0, (chartNumber(amount) / sum) * 100) : 0
            return (
              <div key={method}>
                <div className="flex justify-between gap-2">
                  <dt className="font-semibold text-slate-700">{METHOD_LABEL[method] ?? method}</dt>
                  <dd className="tabular-nums">
                    <span className="font-bold text-brand-950">{formatMoney(amount)}</span>
                    <span className="ml-2 inline-block w-12 text-right text-xs text-slate-500">
                      {pct.toLocaleString('fr-FR', { maximumFractionDigits: 0 })} %
                    </span>
                  </dd>
                </div>
                <div className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-slate-100" aria-hidden>
                  <div className="h-full rounded-full bg-brand-500" style={{ width: `${pct}%` }} />
                </div>
              </div>
            )
          })}
          {Object.entries(d.sales.refunds).map(([method, amount]) => (
            <div key={`r-${method}`} className="flex justify-between gap-2 text-slate-600">
              <dt>Retours remboursés {REFUNDED[method] ?? method}</dt>
              <dd className="font-semibold text-red-700 tabular-nums">−{formatMoney(amount)}</dd>
            </div>
          ))}
          {d.sales.deposit_total !== '0' && (
            <div className="flex justify-between gap-2 border-t border-slate-100 pt-3 text-slate-600">
              <dt>dont consignes (hors CA)</dt>
              <dd className="tabular-nums">{formatMoney(d.sales.deposit_total)}</dd>
            </div>
          )}
        </dl>
      )}
    </Card>
  )
}

function TopProducts({ d, depotId }: { d: Dashboard; depotId: string }) {
  const download = (format: 'xlsx' | 'pdf') =>
    api.download(`/depots/${depotId}/reports/stock/export`, { format })
  return (
    <Card
      title="Meilleures ventes"
      action={
        <div className="flex gap-1">
          <Button variant="ghost" onClick={() => download('xlsx')}>
            <Download className="size-4" aria-hidden /> Stock Excel
          </Button>
          <Button variant="ghost" onClick={() => download('pdf')}>
            <Download className="size-4" aria-hidden /> Stock PDF
          </Button>
        </div>
      }
    >
      {d.top_products.length === 0 ? (
        <p className="py-6 text-center text-sm text-slate-500">Aucune vente sur la période.</p>
      ) : (
        <DataTable
          bare
          label="Meilleures ventes"
          rows={d.top_products}
          rowKey={(p) => p.product_id}
          columns={[
            {
              key: 'product',
              header: 'Produit',
              primary: true,
              cell: (p) => {
                const i = d.top_products.indexOf(p)
                return (
                  <span className="flex items-center gap-3">
                    <span className="grid size-6 shrink-0 place-items-center rounded-md bg-brand-50 text-xs font-bold text-brand-700 tabular-nums">
                      {i + 1}
                    </span>
                    <span className="min-w-0 flex-1">
                      <span className="font-semibold">{p.name}</span>{' '}
                      <span className="text-xs font-normal text-slate-500">{p.sku}</span>
                      <span className="mt-1 block h-1 max-w-48 overflow-hidden rounded-full bg-slate-100" aria-hidden>
                        <span
                          className="block h-full rounded-full bg-brand-400"
                          style={{ width: `${share(p.revenue, d.top_products[0].revenue)}%` }}
                        />
                      </span>
                    </span>
                  </span>
                )
              },
            },
            { key: 'qty', header: 'Quantité (u.)', align: 'right', cell: (p) => formatInt(p.quantity_base) },
            {
              key: 'revenue',
              header: 'CA net',
              align: 'right',
              cell: (p) => <span className="font-semibold">{formatMoney(p.revenue)}</span>,
            },
            {
              key: 'margin',
              header: 'Marge',
              align: 'right',
              cell: (p) => formatMoney(subtractDecimal(p.revenue, p.cost)),
            },
            {
              key: 'rate',
              header: 'Taux de marge',
              align: 'right',
              cell: (p) => (
                <span className="text-slate-600">{rate(subtractDecimal(p.revenue, p.cost) ?? '0', p.revenue) ?? '—'}</span>
              ),
            },
          ]}
        />
      )}
    </Card>
  )
}

export function DashboardPage() {
  const depotId = useAuth((s) => s.depotId)
  const depot = useDepots().data?.find((d) => d.id === depotId)
  const [preset, setPreset] = useState<Preset>('today')
  const period = useMemo(() => rangeFor(preset), [preset])
  const before = useMemo(() => previousRange(preset), [preset])
  const q = useDashboard(depotId, period.from, period.to)
  const prev = useDashboard(depotId, before.from, before.to)
  const updated = q.dataUpdatedAt
    ? new Date(q.dataUpdatedAt).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' })
    : null

  if (!depotId) return <Spinner label="Sélection du dépôt…" />
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-2xl font-extrabold">Tableau de bord</h1>
          {depot && (
            <p className="text-sm text-slate-500">
              {depot.code}, {depot.name}
              {updated && <span className="text-slate-400"> · mis à jour à {updated}</span>}
            </p>
          )}
        </div>
        <div role="group" aria-label="Période" className="inline-flex rounded-lg bg-slate-200/70 p-1">
          {PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              aria-pressed={preset === p.id}
              onClick={() => setPreset(p.id)}
              className={clsx(
                'min-h-9 rounded-md px-3.5 text-sm font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-brand-500',
                preset === p.id ? 'bg-white text-brand-900 shadow-sm' : 'text-slate-600 hover:text-slate-900',
              )}
            >
              {p.label}
            </button>
          ))}
        </div>
      </div>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <>
          <PeriodSummary d={q.data} prev={prev.isPlaceholderData || q.isPlaceholderData ? undefined : prev.data} label={PERIOD_TEXT[preset]} against={PREVIOUS_TEXT[preset]} />
          <Situation d={q.data} />
          <div className="grid gap-4 xl:grid-cols-3">
            <div className="min-w-0 xl:col-span-2">
              <SalesChart depotId={depotId} preset={preset} />
            </div>
            <Payments d={q.data} />
          </div>
          <TopProducts d={q.data} depotId={depotId} />
        </>
      )}
    </div>
  )
}
