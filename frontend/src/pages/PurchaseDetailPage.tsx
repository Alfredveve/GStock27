import { DataTable } from '../components/DataTable'
import { ArrowLeft } from 'lucide-react'
import { Link, useLocation, useParams } from 'react-router'
import { useContainers, usePurchase } from '../api/queries'
import type { MarginWarning, PurchaseDetail } from '../api/types'
import { Card, ErrorBox, Spinner } from '../components/ui'
import { isZero } from '../features/pos/totals'
import { errorMessage } from '../lib/api'
import { dateTime, PAYMENT_LABEL } from '../lib/format'
import { formatInt, formatMoney, subtractDecimal } from '../lib/money'

function Detail({ p }: { p: PurchaseDetail }) {
  const containers = useContainers()
  const name = (id: string) => containers.data?.find((c) => c.id === id)?.name ?? 'Emballage'
  const due = subtractDecimal(p.total, p.paid_total) ?? '0'
  const payments = p.ledger.filter((e) => e.entry_type === 'payment')
  return (
    <>
      <header>
        <h1 className="text-2xl font-extrabold">{p.number}</h1>
        <p className="text-sm text-slate-600">
          <Link to={`/suppliers/${p.supplier_id}`} className="text-brand-700 underline">
            {p.supplier_name}
          </Link>
          {p.supplier_reference && ` · réf. ${p.supplier_reference}`}
        </p>
        {p.purchase_order_id && (
          <p className="text-sm text-slate-600">
            Réception de la commande{' '}
            <Link to={`/purchase-orders/${p.purchase_order_id}`} className="text-brand-700 underline">
              {p.purchase_order_number}
            </Link>
          </p>
        )}
        <p className="text-xs text-slate-500">
          {dateTime(p.created_at)} · {p.user_name}
        </p>
      </header>
      <Card title="Produits">
        <DataTable
          bare
          label="Produits"
          rows={p.lines}
          rowKey={(l) => String(l.id)}
          columns={[
            { key: 'product', header: 'Produit', primary: true, cell: (l) => <span className="font-medium">{l.product_name}</span> },
            { key: 'pack', header: 'Conditionnement', cell: (l) => l.packaging_name },
            { key: 'qty', header: 'Quantité', align: 'right', cell: (l) => formatInt(l.quantity) },
            { key: 'cost', header: 'Coût unitaire', align: 'right', cell: (l) => formatMoney(l.unit_cost) },
            { key: 'total', header: 'Total', align: 'right', cell: (l) => <span className="font-semibold">{formatMoney(l.line_total)}</span> },
          ]}
        />
        <dl className="mt-2 space-y-1 border-t border-slate-100 pt-2 text-sm">
          <div className="flex justify-between font-semibold">
            <dt>Total</dt>
            <dd className="tabular-nums">{formatMoney(p.total)}</dd>
          </div>
          <div className="flex justify-between">
            <dt>Payé à la réception</dt>
            <dd className="tabular-nums">{formatMoney(p.paid_total)}</dd>
          </div>
          <div className={isZero(due) ? 'flex justify-between' : 'flex justify-between font-semibold text-red-700'}>
            <dt>À crédit (dette fournisseur)</dt>
            <dd className="tabular-nums">{formatMoney(due)}</dd>
          </div>
        </dl>
      </Card>
      {payments.length > 0 && (
        <Card title="Paiements">
          <ul className="space-y-1 text-sm">
            {payments.map((e) => (
              <li key={e.id} className="flex justify-between gap-3">
                <span>
                  {e.payment_method ? PAYMENT_LABEL[e.payment_method] : 'Paiement'}
                  {e.note && <span className="text-xs text-slate-500"> · réf. {e.note}</span>}
                </span>
                <span className="tabular-nums">{formatMoney(e.amount.replace(/^-/, ''))}</span>
              </li>
            ))}
          </ul>
        </Card>
      )}
      {p.containers.length > 0 && (
        <Card title="Emballages">
          <ul className="space-y-1 text-sm">
            {p.containers.map((m) => (
              <li key={m.id} className="flex justify-between gap-3">
                <span>
                  {name(m.container_id)}{' '}
                  <span className="text-xs text-slate-500">
                    {m.movement_type === 'supplier_in' ? '(reçus, dus au fournisseur)' : '(vides rendus)'}
                  </span>
                </span>
                <span className="tabular-nums">{formatInt(Math.abs(m.party_delta))}</span>
              </li>
            ))}
          </ul>
        </Card>
      )}
      {p.notes && (
        <Card title="Notes">
          <p className="text-sm whitespace-pre-line">{p.notes}</p>
        </Card>
      )}
    </>
  )
}

export function PurchaseDetailPage() {
  const { id } = useParams()
  const q = usePurchase(id)
  // Avertissements de marge remis par la création (navigation `state`, non persistés).
  const warnings = (useLocation().state as { marginWarnings?: MarginWarning[] } | null)?.marginWarnings ?? []
  return (
    <div className="space-y-3">
      <Link to="/purchases" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Achats
      </Link>
      {warnings.length > 0 && (
        <p className="rounded-lg bg-amber-50 p-3 text-sm text-amber-900">
          Sous le seuil de marge après cet achat (CUMP) : {warnings.map((w) => w.name).join(', ')}.
        </p>
      )}
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <Detail p={q.data} />}
    </div>
  )
}
