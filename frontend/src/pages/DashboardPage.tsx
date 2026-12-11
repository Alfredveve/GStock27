import clsx from 'clsx'
import { Boxes, Container, Download, Factory, Users, Wallet } from 'lucide-react'
import { useMemo, useState } from 'react'
import { Link } from 'react-router'
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'
import { useDashboard, useDepots, useSalesReport } from '../api/queries'
import type { Dashboard } from '../api/types'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { api, errorMessage } from '../lib/api'
import { chartNumber, formatInt, formatMoney, subtractDecimal } from '../lib/money'
import { useAuth } from '../stores/auth'

const BAR_COLOR = '#1d6676' // pétrole de la marque (brand-600 éclairci), contraste ≥ 3:1 sur blanc
const GRID = '#e5eaec'
const TICK = '#64748b'

type Preset = 'today' | '7d' | '30d'
const PRESETS: { id: Preset; label: string }[] = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
]

const PERIOD_TEXT: Record<Preset, string> = {
  today: "aujourd'hui",
  '7d': '7 derniers jours',
  '30d': '30 derniers jours',
}

const METHOD_LABEL: Record<string, string> = {
  cash: 'Espèces (nettes)',
  card: 'Carte',
  mobile_money: 'Mobile money',
  credit: 'Crédit client',
  bank_transfer: 'Virement',
}

/** [début du jour local − (n − 1) jours, début de demain local[ en ISO UTC. */
function lastDays(n: number): { from: string; to: string } {
  const start = new Date()
  start.setHours(0, 0, 0, 0)
  const to = new Date(start)
  to.setDate(to.getDate() + 1)
  start.setDate(start.getDate() - (n - 1))
  return { from: start.toISOString(), to: to.toISOString() }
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

function Stat({ label, value, hint }: { label: string; value: string; hint?: string | null }) {
  return (
    <div className="min-w-0">
      <dt className="text-[0.8125rem] font-semibold text-slate-500">{label}</dt>
      <dd className="mt-1 truncate text-xl font-extrabold tracking-tight text-brand-950 tabular-nums">{value}</dd>
      {hint && <dd className="mt-0.5 text-xs text-slate-500">{hint}</dd>}
    </div>
  )
}

/** Activité de la période : le chiffre d'affaires porte la page. */
function PeriodSummary({ d, label }: { d: Dashboard; label: string }) {
  const s = d.sales
  const marginRate = rate(s.margin, s.revenue)
  const meter = share(s.margin, s.revenue)
  const basket = s.sales_count > 0 ? Math.round(chartNumber(s.revenue) / s.sales_count).toString() : null
  return (
    <section
      aria-labelledby="period-title"
      className="grid gap-6 rounded-2xl border border-slate-200/90 bg-white p-5 md:p-7 lg:grid-cols-[minmax(0,1.35fr)_minmax(0,1fr)] lg:gap-10"
    >
      <div>
        <h2 id="period-title" className="text-sm font-bold text-slate-500">
          Chiffre d'affaires net, {label}
        </h2>
        <p className="mt-2 text-5xl leading-none font-extrabold tracking-tighter text-brand-950 tabular-nums md:text-6xl">
          {formatMoney(s.revenue)}
        </p>
        <p className="mt-3 text-sm text-slate-500">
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
      <dl className="grid grid-cols-2 gap-x-6 gap-y-5 border-t border-slate-100 pt-5 lg:border-t-0 lg:border-l lg:pt-0 lg:pl-10">
        <Stat label="Ventes" value={formatInt(s.sales_count)} hint={basket && `Panier moyen ${formatMoney(basket)}`} />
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

function Balance({
  icon: Icon,
  label,
  value,
  hint,
  alert,
  to,
}: {
  icon: typeof Boxes
  label: string
  value: string
  hint: string
  alert?: boolean
  to?: string
}) {
  const body = (
    <>
      <span
        className={clsx(
          'grid size-9 shrink-0 place-items-center rounded-lg',
          alert ? 'bg-amber-100 text-amber-700' : 'bg-brand-50 text-brand-700',
        )}
      >
        <Icon className="size-[1.125rem]" aria-hidden />
      </span>
      <span className="min-w-0">
        <span className="block text-[0.8125rem] font-semibold text-slate-500">{label}</span>
        <span className="block truncate text-lg font-extrabold tracking-tight text-brand-950 tabular-nums">{value}</span>
        <span className={clsx('block text-xs', alert ? 'font-semibold text-amber-700' : 'text-slate-500')}>{hint}</span>
      </span>
    </>
  )
  const cls = 'flex items-start gap-3 rounded-xl border border-slate-200/90 bg-white p-4'
  return to ? (
    <Link
      to={to}
      className={clsx(cls, 'transition-colors hover:border-brand-300 focus-visible:outline-2 focus-visible:outline-brand-500')}
    >
      {body}
    </Link>
  ) : (
    <div className={cls}>{body}</div>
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
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-5">
        <Balance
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
        />
        <Balance
          icon={Wallet}
          label="Espèces en caisse"
          value={formatMoney(d.open_cash.value)}
          hint={`${formatInt(d.open_cash.count)} caisse(s) ouverte(s)`}
          to="/cash"
        />
        <Balance
          icon={Users}
          label="Créances clients"
          value={formatMoney(d.receivables.value)}
          hint={`${formatInt(d.receivables.count)} client(s), tous dépôts`}
          to="/customers"
        />
        <Balance
          icon={Factory}
          label="Dettes fournisseurs"
          value={formatMoney(d.payables.value)}
          hint={`${formatInt(d.payables.count)} fournisseur(s), tous dépôts`}
          to="/suppliers"
        />
        <Balance
          icon={Container}
          label="Vides au dépôt"
          value={formatMoney(d.containers.empties.value)}
          hint={`${formatMoney(d.containers.held_by_customers.value)} chez les clients`}
          to="/containers"
        />
      </div>
    </section>
  )
}

function SalesChart({ depotId }: { depotId: string }) {
  const period = useMemo(() => lastDays(30), [])
  const q = useSalesReport(depotId, 'day', period.from, period.to)
  const data = useMemo(
    () =>
      (q.data?.rows ?? []).map((r) => ({
        day: r.label.slice(5).split('-').reverse().join('/'),
        revenue: chartNumber(r.revenue),
        label: formatMoney(r.revenue),
        returns: isZero(r.returns) ? null : formatMoney(r.returns),
        count: r.sales_count,
      })),
    [q.data],
  )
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
      title={
        <>
          Chiffre d'affaires net par jour, 30 derniers jours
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
      ) : data.length === 0 ? (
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
              />
              <YAxis
                width={72}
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
              <Bar dataKey="revenue" fill={BAR_COLOR} maxBarSize={28} radius={[5, 5, 0, 0]} />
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
    <Card title="Encaissements par moyen de paiement">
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
                  <dd className="font-bold text-brand-950 tabular-nums">{formatMoney(amount)}</dd>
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
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-left text-xs font-semibold text-slate-500">
              <tr>
                <th className="py-2 font-semibold">Produit</th>
                <th className="py-2 text-right font-medium">Quantité (u.)</th>
                <th className="py-2 text-right font-medium">CA net</th>
                <th className="py-2 text-right font-medium">Marge</th>
              </tr>
            </thead>
            <tbody>
              {d.top_products.map((p, i) => (
                <tr key={p.product_id} className="border-t border-slate-100">
                  <td className="py-2.5 pr-3">
                    <div className="flex items-center gap-3">
                      <span className="grid size-6 shrink-0 place-items-center rounded-md bg-brand-50 text-xs font-bold text-brand-700 tabular-nums">
                        {i + 1}
                      </span>
                      <div className="min-w-0 flex-1">
                        <span className="font-semibold">{p.name}</span>{' '}
                        <span className="text-xs text-slate-500">{p.sku}</span>
                        <div className="mt-1 h-1 max-w-48 overflow-hidden rounded-full bg-slate-100" aria-hidden>
                          <div
                            className="h-full rounded-full bg-brand-400"
                            style={{ width: `${share(p.revenue, d.top_products[0].revenue)}%` }}
                          />
                        </div>
                      </div>
                    </div>
                  </td>
                  <td className="py-2.5 text-right tabular-nums">{formatInt(p.quantity_base)}</td>
                  <td className="py-2.5 text-right font-semibold tabular-nums">{formatMoney(p.revenue)}</td>
                  <td className="py-2.5 text-right tabular-nums">
                    {formatMoney(subtractDecimal(p.revenue, p.cost))}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Card>
  )
}

export function DashboardPage() {
  const depotId = useAuth((s) => s.depotId)
  const depot = useDepots().data?.find((d) => d.id === depotId)
  const [preset, setPreset] = useState<Preset>('today')
  const period = useMemo(
    () => (preset === 'today' ? undefined : lastDays(preset === '7d' ? 7 : 30)),
    [preset],
  )
  const q = useDashboard(depotId, period?.from, period?.to)

  if (!depotId) return <Spinner label="Sélection du dépôt…" />
  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-2xl font-extrabold">Tableau de bord</h1>
          {depot && (
            <p className="text-sm text-slate-500">
              {depot.code}, {depot.name}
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
          <PeriodSummary d={q.data} label={PERIOD_TEXT[preset]} />
          <Situation d={q.data} />
          <SalesChart depotId={depotId} />
          <div className="grid gap-4 lg:grid-cols-3">
            <Payments d={q.data} />
            <div className="lg:col-span-2">
              <TopProducts d={q.data} depotId={depotId} />
            </div>
          </div>
        </>
      )}
    </div>
  )
}
