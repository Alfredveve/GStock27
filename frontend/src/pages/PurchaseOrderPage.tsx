import { ArrowLeft, Ban, PackageCheck, PackageX } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useClosePurchaseOrder, usePurchaseOrder } from '../api/queries'
import type { PurchaseOrderDetail } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, FormActions, Spinner } from '../components/ui'
import { day, isPending } from '../features/purchases/order'
import { OrderBadge } from '../features/purchases/OrderList'
import { ReceiptForm } from '../features/purchases/ReceiptForm'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'

type Finish = 'close' | 'cancel'

const FINISH = {
  close: {
    title: 'Solder',
    help: 'Le reste à livrer est abandonné : la commande est close, les réceptions déjà faites restent inchangées.',
    confirm: 'Solder la commande',
  },
  cancel: {
    title: 'Annuler',
    help: "Rien n'a été reçu : la commande est annulée, sans aucun effet sur le stock ni la dette fournisseur.",
    confirm: 'Annuler la commande',
  },
} as const

function FinishForm({ order, action, onDone }: { order: PurchaseOrderDetail; action: Finish; onDone: () => void }) {
  const finish = useClosePurchaseOrder(order.id, action)
  const [reason, setReason] = useState('')
  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (reason.trim()) finish.mutate(reason.trim(), { onSuccess: onDone })
      }}
    >
      <p className="text-sm text-slate-600">{FINISH[action].help}</p>
      <label className="block text-sm font-medium">
        Motif (journalisé)
        <textarea
          required
          maxLength={500}
          rows={2}
          value={reason}
          onChange={(e) => setReason(e.target.value)}
          className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 font-normal outline-brand-500"
        />
      </label>
      {finish.isError && <ErrorBox message={errorMessage(finish.error)} />}
      <FormActions>
        <Button type="submit" disabled={!reason.trim()} loading={finish.isPending} className="min-h-12 sm:min-h-10">
          {FINISH[action].confirm}
        </Button>
      </FormActions>
    </form>
  )
}

function OrderView({ order }: { order: PurchaseOrderDetail }) {
  const [receiving, setReceiving] = useState(false)
  const [finishing, setFinishing] = useState<Finish | null>(null)
  const pending = isPending(order.status)
  return (
    <>
      <header className="space-y-1">
        <div className="flex flex-wrap items-center gap-2">
          <h1 className="text-2xl font-extrabold">{order.number}</h1>
          <OrderBadge status={order.status} />
        </div>
        <p className="text-sm text-slate-600">
          <Link to={`/suppliers/${order.supplier_id}`} className="text-brand-700 underline">
            {order.supplier_name}
          </Link>
          {order.expected_date && ` · livraison prévue le ${day(order.expected_date)}`}
        </p>
        <p className="text-xs text-slate-500">
          {dateTime(order.created_at)} · {order.user_name}
        </p>
        {order.closed_at && (
          <p className="text-sm text-slate-700">
            {order.status === 'cancelled' ? 'Annulée' : 'Soldée'} le {dateTime(order.closed_at)}
            {order.closed_by_name && ` par ${order.closed_by_name}`} · motif : {order.close_reason}
          </p>
        )}
      </header>

      {pending && !receiving && (
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => setReceiving(true)}>
            <PackageCheck className="size-4" aria-hidden /> Réceptionner
          </Button>
          {order.status === 'partially_received' ? (
            <Button variant="secondary" onClick={() => setFinishing('close')}>
              <PackageX className="size-4" aria-hidden /> Solder
            </Button>
          ) : (
            <Button variant="secondary" onClick={() => setFinishing('cancel')}>
              <Ban className="size-4" aria-hidden /> Annuler
            </Button>
          )}
        </div>
      )}

      <Card title="Produits">
        <div className="table-frame">
          <table className="w-full text-sm">
            <thead className="text-left text-xs text-slate-500">
              <tr>
                <th className="py-2 font-medium">Produit</th>
                <th className="py-2 text-right font-medium">Commandé</th>
                <th className="py-2 text-right font-medium">Reçu</th>
                <th className="py-2 text-right font-medium">Reste</th>
                <th className="py-2 text-right font-medium">Coût prévu</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 tabular-nums">
              {order.lines.map((l) => (
                <tr key={l.id}>
                  <td className="py-2">
                    <p className="font-medium">{l.product_name}</p>
                    <p className="text-xs text-slate-500">
                      {l.packaging_name}
                      {l.units_per_package > 1 && ` (${l.units_per_package})`}
                    </p>
                  </td>
                  <td className="py-2 text-right">{formatInt(l.quantity)}</td>
                  <td className="py-2 text-right">{formatInt(l.received_quantity)}</td>
                  <td className={l.remaining_quantity > 0 && pending ? 'py-2 text-right font-semibold text-amber-800' : 'py-2 text-right'}>
                    {formatInt(l.remaining_quantity)}
                  </td>
                  <td className="py-2 text-right">{formatMoney(l.unit_cost)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="mt-2 flex justify-between border-t border-slate-100 pt-2 text-sm font-semibold">
          <span>Total estimatif</span>
          <span className="tabular-nums">{formatMoney(order.total)}</span>
        </p>
        {order.notes && <p className="mt-2 text-sm whitespace-pre-line text-slate-700">Notes : {order.notes}</p>}
      </Card>

      {receiving && (
        <section className="space-y-3">
          <div className="flex items-center justify-between">
            <h2 className="text-lg font-bold">Réception</h2>
            <Button variant="ghost" onClick={() => setReceiving(false)}>
              Fermer
            </Button>
          </div>
          <ReceiptForm order={order} />
        </section>
      )}

      <Card title="Réceptions">
        {order.receipts.length === 0 ? (
          <p className="text-sm text-slate-500">Aucune réception pour l'instant.</p>
        ) : (
          <ul className="divide-y divide-slate-100 text-sm">
            {order.receipts.map((r) => (
              <li key={r.id}>
                <Link to={`/purchases/${r.id}`} className="flex justify-between gap-3 py-2 hover:text-brand-700">
                  <span>
                    <span className="font-medium">{r.number}</span>
                    <span className="block text-xs text-slate-500">
                      {dateTime(r.created_at)} · {r.user_name}
                      {r.supplier_reference && ` · réf. ${r.supplier_reference}`}
                    </span>
                  </span>
                  <span className="font-semibold tabular-nums">{formatMoney(r.total)}</span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <Sheet open={finishing !== null} onOpenChange={(o) => !o && setFinishing(null)} title={finishing ? `${FINISH[finishing].title} ${order.number}` : ''}>
        {finishing && <FinishForm order={order} action={finishing} onDone={() => setFinishing(null)} />}
      </Sheet>
    </>
  )
}

export function PurchaseOrderPage() {
  const { id } = useParams()
  const q = usePurchaseOrder(id)
  return (
    <div className="space-y-3 pb-4">
      <Link to="/purchases?tab=orders" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Commandes
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <OrderView key={q.data.updated_at} order={q.data} />}
    </div>
  )
}
