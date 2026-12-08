import clsx from 'clsx'
import { Download } from 'lucide-react'
import { useMemo, useState } from 'react'
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'
import { useDashboard, useSalesReport } from '../api/queries'
import type { Dashboard } from '../api/types'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { api, errorMessage } from '../lib/api'
import { chartNumber, formatInt, formatMoney, subtractDecimal } from '../lib/money'
import { useAuth } from '../stores/auth'

const BAR_COLOR = '#1d6676' // pétrole de la marque (brand-600 éclairci), contraste ≥ 3:1 sur blanc

type Preset = 'today' | '7d' | '30d'
const PRESETS: { id: Preset; label: string }[] = [
  { id: 'today', label: "Aujourd'hui" },
  { id: '7d', label: '7 jours' },
  { id: '30d', label: '30 jours' },
]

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

function Kpi({ label, value, hint }: { label: string; value: string; hint?: string | null }) {
  return (
    <Card>
      <p className="text-[0.8125rem] font-semibold text-slate-500">{label}</p>
      <p className="mt-1.5 text-[1.75rem] leading-none font-extrabold tracking-tight text-brand-950 tabular-nums">{value}</p>
      {hint && <p className="mt-2 text-xs text-slate-500">{hint}</p>}
    </Card>
  )
}

function Kpis({ d }: { d: Dashboard }) {
  const s = d.sales
  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
      <Kpi
        label="Chiffre d'affaires net"
        value={formatMoney(s.revenue)}
        hint={
          `${formatInt(s.sales_count)} vente(s) · ${formatInt(s.cancelled_count)} annulée(s)` +
          (s.returns_count > 0 ? ` · ${formatInt(s.returns_count)} retour(s) −${formatMoney(s.returns_total)}` : '')
        }
      />
      <Kpi
        label="Marge"
        value={formatMoney(s.margin)}
        hint={rate(s.margin, s.revenue) && `Taux de marge ${rate(s.margin, s.revenue)}`}
      />
      <Kpi
        label="Valeur du stock"
        value={formatMoney(d.stock.stock_value)}
        hint={`${formatInt(d.stock.products_in_stock)} produit(s) · ${formatInt(d.stock.low_stock_count)} sous le seuil`}
      />
      <Kpi
        label="Caisses ouvertes"
        value={formatMoney(d.open_cash.value)}
        hint={`${formatInt(d.open_cash.count)} session(s) · espèces attendues`}
      />
      <Kpi
        label="Créances clients"
        value={formatMoney(d.receivables.value)}
        hint={`${formatInt(d.receivables.count)} client(s) · tous dépôts`}
      />
      <Kpi
        label="Dettes fournisseurs"
        value={formatMoney(d.payables.value)}
        hint={`${formatInt(d.payables.count)} fournisseur(s) · tous dépôts`}
      />
      <Kpi
        label="Achats"
        value={formatMoney(d.purchases.value)}
        hint={`${formatInt(d.purchases.count)} réception(s) sur la période`}
      />
      <Kpi
        label="Consignes"
        value={formatMoney(d.containers.empties.value)}
        hint={`Vides au dépôt · ${formatMoney(d.containers.held_by_customers.value)} chez les clients`}
      />
    </div>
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
      title="Chiffre d'affaires net par jour (30 jours)"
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
              <CartesianGrid vertical={false} stroke="#e2e8f0" />
              <XAxis
                dataKey="day"
                tickLine={false}
                axisLine={{ stroke: '#cbd5e1' }}
                tick={{ fontSize: 12, fill: '#64748b' }}
              />
              <YAxis
                width={72}
                tickLine={false}
                axisLine={false}
                tick={{ fontSize: 12, fill: '#64748b' }}
                tickFormatter={(v: number) => v.toLocaleString('fr-FR')}
              />
              <Tooltip
                cursor={{ fill: '#f1f5f9' }}
                content={({ active, payload }) => {
                  const p = payload?.[0]?.payload as (typeof data)[number] | undefined
                  if (!active || !p) return null
                  return (
                    <div className="rounded-lg border border-slate-200 bg-white px-3 py-2 text-sm shadow">
                      <p className="font-medium">{p.day}</p>
                      <p className="tabular-nums">{p.label}</p>
                      {p.returns && <p className="text-xs text-slate-500 tabular-nums">dont retours −{p.returns}</p>}
                      <p className="text-xs text-slate-500">{p.count} vente(s)</p>
                    </div>
                  )
                }}
              />
              <Bar dataKey="revenue" fill={BAR_COLOR} maxBarSize={24} radius={[4, 4, 0, 0]} />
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
  return (
    <Card title="Encaissements">
      {entries.length === 0 ? (
        <p className="text-sm text-slate-500">Aucun encaissement.</p>
      ) : (
        <dl className="space-y-2 text-sm">
          {entries.map(([method, amount]) => (
            <div key={method} className="flex justify-between gap-2">
              <dt className="text-slate-600">{METHOD_LABEL[method] ?? method}</dt>
              <dd className="font-medium tabular-nums">{formatMoney(amount)}</dd>
            </div>
          ))}
          {Object.entries(d.sales.refunds).map(([method, amount]) => (
            <div key={`r-${method}`} className="flex justify-between gap-2 text-slate-600">
              <dt>Retours remboursés {REFUNDED[method] ?? method}</dt>
              <dd className="tabular-nums">−{formatMoney(amount)}</dd>
            </div>
          ))}
          {d.sales.deposit_total !== '0' && (
            <div className="flex justify-between gap-2 border-t border-slate-100 pt-2">
              <dt className="text-slate-600">dont consignes (hors CA)</dt>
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
        <p className="text-sm text-slate-500">Aucune vente sur la période.</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-left text-xs text-slate-500">
              <tr>
                <th className="py-2 font-medium">Produit</th>
                <th className="py-2 text-right font-medium">Quantité (u.)</th>
                <th className="py-2 text-right font-medium">CA net</th>
                <th className="py-2 text-right font-medium">Marge</th>
              </tr>
            </thead>
            <tbody>
              {d.top_products.map((p) => (
                <tr key={p.product_id} className="border-t border-slate-100">
                  <td className="py-2">
                    <span className="font-medium">{p.name}</span>{' '}
                    <span className="text-xs text-slate-500">{p.sku}</span>
                  </td>
                  <td className="py-2 text-right tabular-nums">{formatInt(p.quantity_base)}</td>
                  <td className="py-2 text-right tabular-nums">{formatMoney(p.revenue)}</td>
                  <td className="py-2 text-right tabular-nums">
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
  const [preset, setPreset] = useState<Preset>('today')
  const period = useMemo(
    () => (preset === 'today' ? undefined : lastDays(preset === '7d' ? 7 : 30)),
    [preset],
  )
  const q = useDashboard(depotId, period?.from, period?.to)

  if (!depotId) return <Spinner label="Sélection du dépôt…" />
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">Tableau de bord</h1>
        <div role="group" aria-label="Période" className="inline-flex rounded-lg border border-slate-300 bg-white p-0.5">
          {PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              aria-pressed={preset === p.id}
              onClick={() => setPreset(p.id)}
              className={clsx(
                'min-h-9 rounded-md px-3 text-sm',
                preset === p.id ? 'bg-brand-600 text-white' : 'text-slate-600 hover:bg-slate-100',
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
          <Kpis d={q.data} />
          <SalesChart depotId={depotId} />
          <div className="grid gap-3 lg:grid-cols-3">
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
