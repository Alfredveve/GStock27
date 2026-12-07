import clsx from 'clsx'
import { Banknote, CreditCard, Landmark, NotebookPen, Smartphone, X } from 'lucide-react'
import { Dialog } from 'radix-ui'
import { useState } from 'react'
import { useCreateSale } from '../../api/queries'
import type { PaymentMethod, SaleResponse } from '../../api/types'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { addDecimal, compareDecimal, formatMoney, parseAmountInput, subtractDecimal } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { useCart } from './cart'
import { useCartSummary } from './useCartSummary'

const METHODS: { id: PaymentMethod; label: string; icon: typeof Banknote }[] = [
  { id: 'cash', label: 'Espèces', icon: Banknote },
  { id: 'mobile_money', label: 'Mobile money', icon: Smartphone },
  { id: 'card', label: 'Carte', icon: CreditCard },
  { id: 'bank_transfer', label: 'Virement', icon: Landmark },
  { id: 'credit', label: 'Crédit client', icon: NotebookPen },
]

export function CheckoutDialog({
  open,
  onOpenChange,
  onDone,
}: {
  open: boolean
  onOpenChange: (o: boolean) => void
  onDone: (sale: SaleResponse) => void
}) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-slate-900/40" />
        {/* Contenu monté à chaque ouverture : état du formulaire neuf, sans effet. */}
        <CheckoutForm onDone={onDone} />
      </Dialog.Portal>
    </Dialog.Root>
  )
}

function CheckoutForm({ onDone }: { onDone: (sale: SaleResponse) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const cart = useCart()
  const sum = useCartSummary()
  const sale = useCreateSale(depotId)
  const due = sum.due ?? '0'
  const [method, setMethod] = useState<PaymentMethod>('cash')
  const [received, setReceived] = useState(due)

  const cash = method === 'cash'
  const amount = cash ? parseAmountInput(received) : due
  const enough = amount !== null && compareDecimal(amount, due) >= 0
  const change = cash && amount !== null && enough ? subtractDecimal(amount, due) : null
  const creditAfter = cart.customer ? addDecimal(cart.customer.balance, due) : null
  const overLimit =
    method === 'credit' &&
    cart.customer !== null &&
    creditAfter !== null &&
    compareDecimal(creditAfter, cart.customer.credit_limit) > 0
  const methodOk = method !== 'credit' || cart.customer !== null

  const submit = () => {
    if (!amount || !enough || !methodOk) return
    sale.mutate(
      {
        idempotency_key: cart.idempotencyKey,
        price_type: cart.priceType,
        customer_id: cart.customer?.id,
        lines: cart.lines.map((l) => ({ packaging_id: l.packagingId, quantity: l.quantity })),
        payments: [{ method, amount }],
        containers_returned: Object.entries(cart.returned).map(([container_id, quantity]) => ({
          container_id,
          quantity,
        })),
      },
      { onSuccess: onDone },
    )
  }

  // Pas de fermeture pendant l'envoi (la vente pourrait être enregistrée sans reçu).
  const block = (e: Event) => sale.isPending && e.preventDefault()
  return (
        <Dialog.Content
          onEscapeKeyDown={block}
          onPointerDownOutside={block}
          className="fixed inset-x-0 bottom-0 z-50 max-h-[92vh] overflow-y-auto rounded-t-2xl bg-white p-4 shadow-xl sm:inset-auto sm:top-1/2 sm:left-1/2 sm:w-[28rem] sm:-translate-x-1/2 sm:-translate-y-1/2 sm:rounded-2xl">
          <div className="mb-4 flex items-center justify-between">
            <Dialog.Title className="text-lg font-semibold">Encaissement</Dialog.Title>
            <Dialog.Close className="grid size-10 place-items-center rounded-lg hover:bg-slate-100" aria-label="Fermer">
              <X className="size-5" aria-hidden />
            </Dialog.Close>
          </div>
          <Dialog.Description className="mb-4 text-3xl font-bold tabular-nums">
            {formatMoney(due)}
          </Dialog.Description>

          <div role="radiogroup" aria-label="Mode de paiement" className="mb-4 grid grid-cols-2 gap-2 sm:grid-cols-3">
            {METHODS.map(({ id, label, icon: Icon }) => {
              const disabled = id === 'credit' && !cart.customer
              return (
                <button
                  key={id}
                  type="button"
                  role="radio"
                  aria-checked={method === id}
                  disabled={disabled}
                  title={disabled ? 'Associez un client pour vendre à crédit' : undefined}
                  onClick={() => setMethod(id)}
                  className={clsx(
                    'flex min-h-14 flex-col items-center justify-center gap-1 rounded-lg border text-sm',
                    method === id
                      ? 'border-brand-600 bg-brand-50 text-brand-700'
                      : 'border-slate-200 text-slate-600 hover:bg-slate-50',
                    'disabled:cursor-not-allowed disabled:opacity-40',
                  )}
                >
                  <Icon className="size-5" aria-hidden />
                  {label}
                </button>
              )
            })}
          </div>

          {cash && (
            <div className="mb-4 space-y-2">
              <label className="block space-y-1">
                <span className="text-sm font-medium">Montant reçu</span>
                <input
                  autoFocus
                  inputMode="decimal"
                  value={received}
                  onChange={(e) => setReceived(e.target.value)}
                  aria-invalid={!enough}
                  className="min-h-12 w-full rounded-lg border border-slate-300 px-3 text-lg tabular-nums outline-brand-500 aria-invalid:border-red-400"
                />
              </label>
              <div className="flex flex-wrap gap-2">
                <Button variant="secondary" onClick={() => setReceived(due)}>
                  Montant exact
                </Button>
                {['500', '1000', '5000', '10000'].map((step) => (
                  <Button
                    key={step}
                    variant="secondary"
                    onClick={() => setReceived(addDecimal(parseAmountInput(received) ?? due, step))}
                  >
                    +{formatMoney(step)}
                  </Button>
                ))}
              </div>
              <p className="text-sm">
                {change !== null ? (
                  <>
                    Monnaie à rendre :{' '}
                    <span className="text-lg font-semibold tabular-nums">{formatMoney(change)}</span>
                  </>
                ) : (
                  <span className="text-red-600">Montant insuffisant ou invalide.</span>
                )}
              </p>
            </div>
          )}
          {method === 'credit' && cart.customer && creditAfter && (
            <p className={clsx('mb-4 text-sm', overLimit ? 'text-red-600' : 'text-slate-600')}>
              Encours après vente : {formatMoney(creditAfter)} / plafond{' '}
              {formatMoney(cart.customer.credit_limit)}
              {overLimit && ' — plafond dépassé'}
            </p>
          )}

          {sale.isError && <ErrorBox message={errorMessage(sale.error)} />}
          <Button
            onClick={submit}
            loading={sale.isPending}
            disabled={!enough || !methodOk || overLimit}
            className="mt-4 min-h-12 w-full text-base"
          >
            Valider la vente
          </Button>
        </Dialog.Content>
  )
}
