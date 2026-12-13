import { DataTable } from '../components/DataTable'
import { ArrowLeft, Ban, Download, FileCheck2, Printer, ReceiptText, Undo2 } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { downloadCreditNote, downloadInvoice, useContainers, useSale, useSaleReturns } from '../api/queries'
import type { SaleResponse } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { ReceiptDialog } from '../features/pos/ReceiptDialog'
import { isZero } from '../features/pos/totals'
import { IssueInvoiceForm } from '../features/invoices/IssueInvoiceForm'
import { CancelForm } from '../features/sales/CancelForm'
import { ReturnForm } from '../features/sales/ReturnForm'
import { REFUND_LABEL, refundedByLine, type SaleReturn } from '../features/sales/returns'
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

function Returns({ returns, manager }: { returns: SaleReturn[]; manager: boolean }) {
  return (
    <Card title={`Retours (${returns.length})`}>
      <ul className="divide-y divide-slate-100 text-sm">
        {returns.map((r) => (
          <li key={r.id} className="py-2">
            <div className="flex justify-between gap-3">
              <p className="font-medium">{r.number}</p>
              <p className="font-semibold tabular-nums">−{formatMoney(r.refund_total)}</p>
            </div>
            <p className="text-xs text-slate-500">
              {dateTime(r.created_at)} · {r.user_name} · {REFUND_LABEL[r.refund_method]}
            </p>
            <ul className="mt-1 text-xs text-slate-600">
              {r.lines.map((l) => (
                <li key={l.id}>
                  {formatInt(l.quantity)} {l.packaging_name} {l.product_name}
                  {l.restocked ? ' · remis en stock' : ' · non remis en stock'}
                  {manager && ` · ${formatMoney(l.refund_amount)}`}
                </li>
              ))}
            </ul>
            <p className="text-xs text-slate-600 italic">Motif : {r.reason}</p>
            {r.credit_note_id && (
              <button
                type="button"
                onClick={() => r.credit_note_id && downloadCreditNote(r.credit_note_id)}
                className="mt-1 inline-flex min-h-9 items-center gap-1 text-xs font-medium text-brand-700 hover:underline"
              >
                <Download className="size-3.5" aria-hidden /> Avoir {r.credit_note_number} (PDF)
              </button>
            )}
          </li>
        ))}
      </ul>
    </Card>
  )
}

function SaleView({ sale }: { sale: SaleResponse }) {
  const manager = isManager(useAuth((s) => s.user))
  const containers = useContainers()
  const names = new Map((containers.data ?? []).map((c) => [c.id, c.name]))
  const [cancelling, setCancelling] = useState(false)
  const [returning, setReturning] = useState(false)
  const [invoicing, setInvoicing] = useState(false)
  const [receipt, setReceipt] = useState(false)
  const cancelled = sale.status === 'cancelled'
  const returns = useSaleReturns(sale.id)
  const hasReturns = sale.lines.some((l) => l.returned_quantity > 0)
  const returnable = !cancelled && sale.lines.some((l) => l.quantity > l.returned_quantity)

  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="flex flex-wrap items-center gap-2 text-2xl font-extrabold">
            {sale.number} <StatusBadge status={sale.status} />
          </h1>
          <p className="text-sm text-slate-500">{dateTime(sale.created_at)}</p>
          {sale.is_offline && (
            <p className="text-sm text-amber-800">
              Vendue hors ligne ({sale.offline_ref})
              {sale.client_created_at && `, le ${dateTime(sale.client_created_at)} sur l'appareil`}
            </p>
          )}
          <p className="text-sm text-slate-500">
            {sale.customer_name ?? 'Client anonyme'} · vendeur : {sale.seller_name}
          </p>
        </div>
        <div className="flex flex-wrap gap-2 print:hidden">
          <Button variant="secondary" onClick={() => setReceipt(true)}>
            <ReceiptText className="size-4" aria-hidden /> Reçu
          </Button>
          <Button variant="secondary" onClick={() => window.print()}>
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
          {manager && returnable && (
            <Button variant="secondary" onClick={() => setReturning(true)}>
              <Undo2 className="size-4" aria-hidden /> Retour
            </Button>
          )}
          {!cancelled && !hasReturns && !sale.invoice_id && (
            <Button variant="secondary" onClick={() => setInvoicing(true)}>
              <FileCheck2 className="size-4" aria-hidden /> Facturer
            </Button>
          )}
          {manager && !cancelled && !hasReturns && !sale.invoice_id && (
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

      {sale.invoice_id && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-900 print:hidden">
          <span>
            Facture <strong>{sale.invoice_number}</strong> émise (figée)
          </span>
          <Button variant="secondary" onClick={() => sale.invoice_id && downloadInvoice(sale.invoice_id)}>
            <Download className="size-4" aria-hidden /> PDF
          </Button>
        </div>
      )}

      <Card title="Articles">
        <DataTable
          bare
          label="Articles"
          rows={sale.lines}
          rowKey={(l) => String(l.id)}
          columns={[
            {
              key: 'product',
              header: 'Produit',
              primary: true,
              cell: (l) => (
                <>
                  <span className="font-medium">{l.product_name}</span>
                  {l.returned_quantity > 0 && (
                    <span className="block text-xs text-amber-700">{formatInt(l.returned_quantity)} retourné(s)</span>
                  )}
                  {(l.shortage_base ?? 0) > 0 && (
                    <span className="block text-xs text-red-700">
                      {formatInt(l.shortage_base ?? 0)} unité(s) vendue(s) sans stock, à régulariser
                    </span>
                  )}
                  {l.price_mismatch && <span className="block text-xs text-amber-700">Prix différent du catalogue</span>}
                </>
              ),
            },
            { key: 'pack', header: 'Conditionnement', cell: (l) => l.packaging_name },
            { key: 'qty', header: 'Quantité', align: 'right', cell: (l) => formatInt(l.quantity) },
            { key: 'price', header: 'Prix unitaire', align: 'right', cell: (l) => formatMoney(l.unit_price) },
            {
              key: 'discount',
              header: 'Remise',
              align: 'right',
              hideOnMobile: true,
              cell: (l) => (isZero(l.discount) ? '—' : formatMoney(l.discount)),
            },
            { key: 'total', header: 'Total', align: 'right', cell: (l) => <span className="font-semibold">{formatMoney(l.line_total)}</span> },
          ]}
        />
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
          <div className="table-frame">
            <table className="w-full text-sm">
              <thead className="text-left text-slate-500">
                <tr>
                  <th className="py-2 font-medium">Emballage</th>
                  <th className="py-2 text-right font-medium">Partis</th>
                  <th className="py-2 text-right font-medium">Rendus</th>
                  <th className="py-2 text-right font-medium">Consigne</th>
                </tr>
              </thead>
              <tbody className="tabular-nums">
                {sale.containers.map((c) => (
                  <tr key={c.container_id}>
                    <td className="py-2">{names.get(c.container_id) ?? '—'}</td>
                    <td className="py-2 text-right">{formatInt(c.quantity_out)}</td>
                    <td className="py-2 text-right">{formatInt(c.quantity_returned)}</td>
                    <td className="py-2 text-right">{formatMoney(c.deposit_amount)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}

      {returns.data && returns.data.length > 0 && <Returns returns={returns.data} manager={manager} />}

      <Sheet open={returning} onOpenChange={setReturning} title={`Retour sur ${sale.number}`}>
        {returning && returns.data && (
          <ReturnForm sale={sale} refunded={refundedByLine(returns.data)} onDone={() => setReturning(false)} />
        )}
      </Sheet>

      <Sheet open={invoicing} onOpenChange={setInvoicing} title={`Facturer ${sale.number}`}>
        {invoicing && <IssueInvoiceForm sale={sale} onDone={() => setInvoicing(false)} />}
      </Sheet>

      <Sheet open={cancelling} onOpenChange={setCancelling} title={`Annuler ${sale.number}`}>
        <CancelForm sale={sale} onDone={() => setCancelling(false)} />
      </Sheet>
      <ReceiptDialog sale={receipt ? sale : null} mode="duplicate" onClose={() => setReceipt(false)} />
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
