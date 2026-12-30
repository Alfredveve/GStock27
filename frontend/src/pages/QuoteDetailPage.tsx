import { DataTable } from '../components/DataTable'
import { ArrowLeft, Ban, Printer, ShoppingCart } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import { useCancelQuote, useCustomer, useDepots, useQuote } from '../api/queries'
import type { QuoteResponse } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, FormActions, Spinner } from '../components/ui'
import { PRICE_TYPE_LABEL, useCart } from '../features/pos/cart'
import { isZero } from '../features/pos/totals'
import { QuoteBadge } from '../features/quotes/QuoteBadge'
import { quoteState } from '../features/quotes/quotes'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

const day = (d: string) => d.split('-').reverse().join('/')

function CancelQuoteForm({ quote, onDone }: { quote: QuoteResponse; onDone: () => void }) {
  const cancel = useCancelQuote(quote.id)
  const [reason, setReason] = useState('')
  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (reason.trim()) cancel.mutate(reason.trim(), { onSuccess: onDone })
      }}
    >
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
      {cancel.isError && <ErrorBox message={errorMessage(cancel.error)} />}
      <FormActions>
        <Button type="submit" disabled={!reason.trim()} loading={cancel.isPending} className="min-h-12 sm:min-h-10">
          Annuler le devis
        </Button>
      </FormActions>
    </form>
  )
}

function QuoteView({ quote }: { quote: QuoteResponse }) {
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const depots = useDepots()
  const customer = useCustomer(quote.customer_id ?? undefined)
  const cart = useCart()
  const navigate = useNavigate()
  const [cancelling, setCancelling] = useState(false)
  const [replacing, setReplacing] = useState(false)
  const state = quoteState(quote)
  const depot = depots.data?.find((d) => d.id === quote.depot_id)
  const canCancel = quote.status === 'open' && (isManager(user) || user?.id === quote.user_id)
  const sameDepot = depotId === quote.depot_id
  const customerReady = quote.customer_id === null || customer.data !== undefined

  const toSale = () => {
    if (!depotId) return
    // Panier en cours (hors ce devis) : confirmation avant remplacement.
    if (cart.lines.length > 0 && cart.quote?.id !== quote.id && !replacing) return setReplacing(true)
    const c = customer.data
    cart.loadQuote(depotId, quote, c ? { id: c.id, code: c.code, name: c.name, balance: c.balance, credit_limit: c.credit_limit } : null)
    navigate('/pos')
  }

  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="hidden text-sm print:block">
            {depot ? `${depot.code} — ${depot.name}` : ''}
          </p>
          <h1 className="flex flex-wrap items-center gap-2 text-2xl font-extrabold">
            Devis {quote.number} <QuoteBadge quote={quote} />
          </h1>
          <p className="text-sm text-slate-500">
            Émis le {dateTime(quote.created_at)} par {quote.user_name}
          </p>
          <p className="text-sm text-slate-500">Valable jusqu'au {day(quote.valid_until)} inclus</p>
          <p className="text-sm text-slate-700">
            {quote.customer_name ?? 'Sans client'}
            {customer.data?.phone && ` · ${customer.data.phone}`}
            {customer.data?.address && ` · ${customer.data.address}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2 print:hidden">
          <Button variant="secondary" onClick={() => window.print()}>
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
          {state === 'open' && sameDepot && (
            <Button onClick={toSale} disabled={!customerReady}>
              <ShoppingCart className="size-4" aria-hidden /> Transformer en vente
            </Button>
          )}
          {canCancel && (
            <Button variant="secondary" className="text-red-700!" onClick={() => setCancelling(true)}>
              <Ban className="size-4" aria-hidden /> Annuler
            </Button>
          )}
        </div>
      </header>

      {replacing && (
        <div role="alert" className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-amber-300 bg-amber-50 p-3 text-sm text-amber-900 print:hidden">
          Le panier de la caisse contient des articles : ils seront remplacés par ce devis.
          <div className="flex gap-2">
            <Button variant="secondary" onClick={() => setReplacing(false)}>
              Garder le panier
            </Button>
            <Button onClick={toSale}>Remplacer</Button>
          </div>
        </div>
      )}
      {state === 'open' && !sameDepot && (
        <p className="text-sm text-amber-700 print:hidden">Sélectionnez le dépôt du devis pour le transformer en vente.</p>
      )}
      {state === 'expired' && (
        <p role="status" className="rounded-xl border border-amber-200 bg-amber-50 p-3 text-sm text-amber-900">
          Validité dépassée : les prix ne sont plus garantis, établissez un nouveau devis.
        </p>
      )}
      {quote.status === 'converted' && quote.sale_id && (
        <p role="status" className="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-900">
          Transformé en vente{' '}
          <Link to={`/sales/${quote.sale_id}`} className="font-medium underline">
            {quote.sale_number}
          </Link>
          {quote.closed_at && ` le ${dateTime(quote.closed_at)}`}
          {quote.closed_by_name && ` par ${quote.closed_by_name}`}.
        </p>
      )}
      {quote.status === 'cancelled' && (
        <div role="status" className="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-800">
          <p className="font-medium">
            Annulé{quote.closed_at && ` le ${dateTime(quote.closed_at)}`}
            {quote.closed_by_name && ` par ${quote.closed_by_name}`}
          </p>
          {quote.cancel_reason && <p>Motif : {quote.cancel_reason}</p>}
        </div>
      )}

      <Card title={`Articles · prix ${PRICE_TYPE_LABEL[quote.price_type]}`}>
        <DataTable
          bare
          label="Articles"
          rows={quote.lines}
          rowKey={(l) => String(l.id)}
          columns={[
            { key: 'product', header: 'Produit', primary: true, cell: (l) => <span className="font-medium">{l.product_name}</span> },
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
          {!isZero(quote.discount_total) && (
            <>
              <div className="flex justify-between text-slate-600">
                <dt>Sous-total</dt>
                <dd className="tabular-nums">{formatMoney(quote.subtotal)}</dd>
              </div>
              <div className="flex justify-between text-slate-600">
                <dt>Remises</dt>
                <dd className="tabular-nums">−{formatMoney(quote.discount_total)}</dd>
              </div>
            </>
          )}
          <div className="flex justify-between text-base font-semibold">
            <dt>Total</dt>
            <dd className="tabular-nums">{formatMoney(quote.total)}</dd>
          </div>
        </dl>
        <p className="mt-2 text-xs text-slate-500">Hors consigne des emballages, facturée à la livraison selon les vides rendus.</p>
        {quote.notes && <p className="mt-2 text-sm text-slate-700">Notes : {quote.notes}</p>}
      </Card>

      <Sheet open={cancelling} onOpenChange={setCancelling} title={`Annuler ${quote.number}`}>
        {cancelling && <CancelQuoteForm quote={quote} onDone={() => setCancelling(false)} />}
      </Sheet>
    </>
  )
}

export function QuoteDetailPage() {
  const { id } = useParams()
  const q = useQuote(id)
  return (
    <div className="space-y-3">
      <Link to="/quotes" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700 print:hidden">
        <ArrowLeft className="size-4" aria-hidden /> Devis
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <QuoteView quote={q.data} />}
    </div>
  )
}
