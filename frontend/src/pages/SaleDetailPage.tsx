import { ArrowLeft, Ban, Printer } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useContainers, useSale } from '../api/queries'
import type { SaleResponse } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { CancelForm } from '../features/sales/CancelForm'
import { StatusBadge } from '../features/sales/StatusBadge'
import { errorMessage } from '../lib/api'
import { dateTime, PAYMENT_LABEL } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

function Row({ label, value, strong }: { label: string; value: string; strong?: boolean }) {
  return (
    <div className={strong ? 'flex justify-between text-base font-semibold' : 'flex justify-between text-slate-600'}>
      <dt>{label}</dt>
      <dd className="tabular-nums">{value}</dd>
    </div>
  )
}

function SaleView({ sale }: { sale: SaleResponse }) {
  const manager = isManager(useAuth((s) => s.user))
  const containers = useContainers()
  const names = new Map((containers.data ?? []).map((c) => [c.id, c.name]))
  const [cancelling, setCancelling] = useState(false)
  const cancelled = sale.status === 'cancelled'

  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="flex flex-wrap items-center gap-2 text-xl font-semibold">
            {sale.number} <StatusBadge status={sale.status} />
          </h1>
          <p className="text-sm text-slate-500">{dateTime(sale.created_at)}</p>
          <p className="text-sm text-slate-500">
            {sale.customer_name ?? 'Client anonyme'} · vendeur : {sale.seller_name}
          </p>
        </div>
        <div className="flex gap-2 print:hidden">
          <Button variant="secondary" onClick={() => window.print()}>
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
          {manager && !cancelled && (
            <Button variant="secondary" className="text-red-700!" onClick={() => setCancelling(true)}>
              <Ban className="size-4" aria-hidden /> Annuler
            </Button>
          )}
        </div>
      </header>

      {cancelled && (
        <div role="status" className="rounded-xl border border-red-200 bg-red-50 p-4 text-sm text-red-800">
          <p className="font-medium">
            Annulée le {sale.cancelled_at && dateTime(sale.cancelled_at)}
            {sale.cancelled_by_name && ` par ${sale.cancelled_by_name}`}
          </p>
          {sale.cancel_reason && <p>Motif : {sale.cancel_reason}</p>}
        </div>
      )}

      <Card title="Articles">
        <ul className="divide-y divide-slate-100">
          {sale.lines.map((l) => (
            <li key={l.id} className="flex justify-between gap-3 py-2">
              <div className="min-w-0">
                <p className="font-medium">{l.product_name}</p>
                <p className="text-sm text-slate-500">
                  {formatInt(l.quantity)} {l.packaging_name} × {formatMoney(l.unit_price)}
                  {!isZero(l.discount) && ` · remise ${formatMoney(l.discount)}`}
                </p>
              </div>
              <p className="font-semibold tabular-nums">{formatMoney(l.line_total)}</p>
            </li>
          ))}
        </ul>
        <dl className="mt-3 space-y-1 border-t border-slate-100 pt-3 text-sm">
          {!isZero(sale.discount_total) && (
            <>
              <Row label="Sous-total" value={formatMoney(sale.subtotal)} />
              <Row label="Remises" value={`−${formatMoney(sale.discount_total)}`} />
            </>
          )}
          <Row label="Total" value={formatMoney(sale.total)} strong />
          {!isZero(sale.deposit_total) && <Row label="Consigne" value={formatMoney(sale.deposit_total)} />}
        </dl>
      </Card>

      <Card title="Paiements">
        <dl className="space-y-1 text-sm">
          {sale.payments.map((p, i) => (
            <Row
              key={i}
              label={PAYMENT_LABEL[p.method] + (p.reference ? ` (${p.reference})` : '')}
              value={formatMoney(p.amount)}
            />
          ))}
          <Row label="Payé" value={formatMoney(sale.paid_total)} strong />
          {!isZero(sale.change_due) && <Row label="Monnaie rendue" value={formatMoney(sale.change_due)} />}
        </dl>
      </Card>

      {sale.containers.length > 0 && (
        <Card title="Emballages">
          <table className="w-full text-sm">
            <thead className="text-left text-slate-500">
              <tr>
                <th className="py-1 font-medium">Emballage</th>
                <th className="py-1 text-right font-medium">Partis</th>
                <th className="py-1 text-right font-medium">Rendus</th>
                <th className="py-1 text-right font-medium">Consigne</th>
              </tr>
            </thead>
            <tbody className="tabular-nums">
              {sale.containers.map((c) => (
                <tr key={c.container_id} className="border-t border-slate-100">
                  <td className="py-1">{names.get(c.container_id) ?? '—'}</td>
                  <td className="py-1 text-right">{formatInt(c.quantity_out)}</td>
                  <td className="py-1 text-right">{formatInt(c.quantity_returned)}</td>
                  <td className="py-1 text-right">{formatMoney(c.deposit_amount)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
      )}

      <Sheet open={cancelling} onOpenChange={setCancelling} title={`Annuler ${sale.number}`}>
        <CancelForm sale={sale} onDone={() => setCancelling(false)} />
      </Sheet>
    </>
  )
}

export function SaleDetailPage() {
  const { id } = useParams()
  const q = useSale(id)
  return (
    <div className="space-y-3">
      <Link to="/sales" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700 print:hidden">
        <ArrowLeft className="size-4" aria-hidden /> Ventes
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <SaleView sale={q.data} />}
    </div>
  )
}
