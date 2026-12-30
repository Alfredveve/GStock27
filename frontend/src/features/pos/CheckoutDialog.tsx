import clsx from 'clsx'
import { Banknote, CreditCard, Landmark, NotebookPen, Plus, Smartphone, Trash2, X } from 'lucide-react'
import { Dialog } from 'radix-ui'
import { useState } from 'react'
import { useConvertQuote, useCreateSale } from '../../api/queries'
import type { CreateSale, PaymentMethod, SaleResponse } from '../../api/types'
import { Button, ErrorBox } from '../../components/ui'
import { ApiError, errorMessage, isNetworkError } from '../../lib/api'
import { addDecimal, compareDecimal, formatMoney, parseAmountInput } from '../../lib/money'
import { isAdmin, useAuth } from '../../stores/auth'
import { nextOfflineRef } from '../offline/device'
import { canSellOffline, provisionalReceipt, toOfflineSale, unqueueableReason } from '../offline/offlineSale'
import { enqueueSale } from '../offline/outbox'
import { syncNow, useOffline } from '../offline/useOffline'
import { useCart } from './cart'
import { walkInError, walkInPayload } from './walkIn'
import { isZero, paymentEntries, settle } from './totals'
import { useCartSummary } from './useCartSummary'
import { MoneyInput } from '../../components/MoneyInput'

/** Limite serveur (`MAX_PAYMENTS`). */
const MAX_PAYMENTS = 10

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

interface Row {
  id: number
  method: PaymentMethod
  input: string
}

const REASON: Record<string, string> = {
  invalid: 'Un montant est invalide ou nul.',
  insufficient: 'Paiement insuffisant.',
  non_cash_over_due: 'Un paiement hors espèces ne peut pas dépasser le reste dû après les espèces.',
  credit_without_customer: 'Associez un client pour vendre à crédit.',
}

function CheckoutForm({ onDone }: { onDone: (sale: SaleResponse) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const user = useAuth((s) => s.user)
  const { online } = useOffline()
  const [queueError, setQueueError] = useState<string | null>(null)
  const [queueing, setQueueing] = useState(false)
  // Vente à perte : seul un Admin peut la passer, avec un motif (audité côté serveur).
  const [lossReason, setLossReason] = useState('')
  const cart = useCart()
  const sum = useCartSummary()
  const create = useCreateSale(depotId)
  const convert = useConvertQuote(depotId)
  // Devis chargé : transformation aux prix du devis, sinon vente POS.
  const sale = cart.quote ? convert : create
  const lossBlocked = sale.error instanceof ApiError && sale.error.code === 'SALE_AT_LOSS'
  const lossMotif = isAdmin(user) && lossBlocked ? lossReason.trim() : ''
  const due = sum.due ?? '0'
  const [rows, setRows] = useState<Row[]>([{ id: 1, method: 'cash', input: due }])
  // Client de passage : pas de client choisi dans le panier (vente, pas devis).
  const walkIn = cart.customer === null && cart.quote === null
  const [walkPhone, setWalkPhone] = useState('')
  const [walkName, setWalkName] = useState('')
  const walkPhoneError = walkIn && walkPhone.trim() !== '' ? walkInError(walkPhone) : null
  const walkBlocked = walkIn && walkInError(walkPhone) !== null
  // Devis sans client : la transformation exige un client (serveur : CUSTOMER_REQUIRED).
  const quoteWithoutCustomer = cart.quote !== null && cart.customer === null
  const nextId = Math.max(0, ...rows.map((r) => r.id)) + 1

  const entries = paymentEntries(rows)
  const result = settle(due, entries, cart.customer !== null)
  const creditPart = result.ok ? result.credit : '0'
  const creditAfter = cart.customer ? addDecimal(cart.customer.balance, creditPart) : null
  const overLimit =
    cart.customer !== null &&
    creditAfter !== null &&
    compareDecimal(creditPart, '0') > 0 &&
    compareDecimal(creditAfter, cart.customer.credit_limit) > 0
  const used = new Set(rows.map((r) => r.method))
  const cashRow = rows.find((r) => r.method === 'cash')

  const update = (id: number, patch: Partial<Row>) =>
    setRows((rs) => rs.map((r) => (r.id === id ? { ...r, ...patch } : r)))
  const addRow = (method: PaymentMethod) =>
    setRows((rs) => [
      ...rs,
      { id: nextId, method, input: isZero(result.remaining) ? '' : result.remaining },
    ])

  const submit = () => {
    if (!result.ok || overLimit || walkBlocked || quoteWithoutCustomer || (lossBlocked && isAdmin(user) && !lossMotif)) return
    const payments = entries.map((e) => ({ method: e.method, amount: e.amount ?? '0' }))
    const containers_returned = Object.entries(cart.returned).map(([container_id, quantity]) => ({
      container_id,
      quantity,
    }))
    if (cart.quote) {
      convert.mutate(
        {
          quoteId: cart.quote.id,
          idempotency_key: cart.idempotencyKey,
          customer_id: cart.customer?.id,
          payments,
          containers_returned,
          ...(lossMotif ? { loss_override_reason: lossMotif } : {}),
        },
        { onSuccess: onDone },
      )
      return
    }
    const payload: CreateSale = {
        idempotency_key: cart.idempotencyKey,
        price_type: cart.priceType,
        customer_id: cart.customer?.id,
        ...(walkIn ? { walk_in: walkInPayload(walkPhone, walkName) } : {}),
        lines: cart.lines.map((l) => ({
          packaging_id: l.packagingId,
          quantity: l.quantity,
          ...(isZero(l.discount) ? {} : { discount: l.discount }),
        })),
        payments,
        containers_returned,
        ...(lossMotif ? { loss_override_reason: lossMotif } : {}),
      }
    if (!online) {
      void queue(payload)
      return
    }
    create.mutate(payload, {
      onSuccess: onDone,
      // Coupure pendant l'envoi : même clé dans la file (le serveur rejoue si la vente existe).
      onError: (e) => {
        // Refus métier (prix changé, paiement insuffisant…) : instantané rafraîchi, panier repricé.
        if (!isNetworkError(e)) return syncNow()
        const reason = unqueueableReason(payload.payments)
        if (reason) setQueueError(reason)
        else void queue(payload)
      },
    })
  }

  /** Vente mise en file hors ligne : ticket provisoire, envoi à la reconnexion. */
  const queue = async (payload: CreateSale) => {
    if (!user || !depotId) return
    if (!canSellOffline(payload.payments)) {
      setQueueError('Vente à crédit impossible hors ligne.')
      return
    }
    setQueueing(true)
    setQueueError(null)
    try {
      const offlineRef = nextOfflineRef()
      const createdAt = new Date().toISOString()
      const offlineSale = toOfflineSale(payload, cart.lines, cart.priceType)
      await enqueueSale({
        operation_id: payload.idempotency_key,
        userId: user.id,
        depotId,
        createdAt,
        offline_ref: offlineRef,
        sale: offlineSale,
      })
      syncNow()
      onDone(
        provisionalReceipt({
          offlineRef,
          sale: offlineSale,
          cart: cart.lines,
          sellerName: user.full_name,
          customerName:
            cart.customer?.name ?? (payload.walk_in ? payload.walk_in.name ?? 'Client de passage' : null),
          total: sum.total ?? '0',
          discount: sum.discount,
          deposit: sum.deposit,
          createdAt,
          flows: sum.flows,
        }),
      )
    } catch (e) {
      setQueueError(errorMessage(e))
    } finally {
      setQueueing(false)
    }
  }

  // Pas de fermeture pendant l'envoi (la vente pourrait être enregistrée sans reçu).
  const block = (e: Event) => sale.isPending && e.preventDefault()
  return (
    <Dialog.Content
      onEscapeKeyDown={block}
      onPointerDownOutside={block}
      className="fixed inset-x-0 bottom-0 z-50 max-h-[92vh] overflow-y-auto rounded-t-2xl bg-white p-4 shadow-xl sm:inset-auto sm:top-1/2 sm:left-1/2 sm:w-[30rem] sm:-translate-x-1/2 sm:-translate-y-1/2 sm:rounded-2xl"
    >
      <div className="mb-2 flex items-center justify-between">
        <Dialog.Title className="text-lg font-semibold">Encaissement</Dialog.Title>
        <Dialog.Close className="grid size-10 place-items-center rounded-lg hover:bg-slate-100" aria-label="Fermer">
          <X className="size-5" aria-hidden />
        </Dialog.Close>
      </div>
      <Dialog.Description className="mb-4 text-2xl font-bold tabular-nums">{formatMoney(due)}</Dialog.Description>

      <ul className="mb-3 space-y-2" aria-label="Paiements">
        {rows.map((r) => {
          const meta = METHODS.find((m) => m.id === r.method) ?? METHODS[0]
          const Icon = meta.icon
          const invalid = r.input.trim() !== '' && parseAmountInput(r.input) === null
          return (
            <li key={r.id} className="flex items-center gap-2">
              <span className="flex w-36 shrink-0 items-center gap-2 text-sm">
                <Icon className="size-4 text-slate-500" aria-hidden />
                {meta.label}
              </span>
              <MoneyInput
                inputMode="decimal"
                aria-label={`Montant ${meta.label}`}
                aria-invalid={invalid}
                value={r.input}
                onChange={(e) => update(r.id, { input: e.target.value })}
                className="min-h-11 min-w-0 flex-1 rounded-lg border border-slate-300 px-3 text-right tabular-nums outline-brand-500 aria-invalid:border-red-400"
              />
              {rows.length > 1 && (
                <button
                  type="button"
                  aria-label={`Retirer le paiement ${meta.label}`}
                  onClick={() => setRows((rs) => rs.filter((x) => x.id !== r.id))}
                  className="grid size-10 shrink-0 place-items-center rounded-lg text-slate-500 hover:bg-slate-100"
                >
                  <Trash2 className="size-4" aria-hidden />
                </button>
              )}
            </li>
          )
        })}
      </ul>

      <div className="mb-3 flex flex-wrap gap-2">
        {METHODS.filter((m) => !used.has(m.id)).map(({ id, label, icon: Icon }) => {
          const offlineCredit = id === 'credit' && !online
          const disabled = (id === 'credit' && !cart.customer) || offlineCredit
          return (
            <button
              key={id}
              type="button"
              disabled={disabled || rows.length >= MAX_PAYMENTS}
              title={
                offlineCredit
                  ? 'Crédit indisponible hors ligne'
                  : disabled
                    ? 'Associez un client pour vendre à crédit'
                    : undefined
              }
              onClick={() => addRow(id)}
              className="inline-flex min-h-10 items-center gap-1 rounded-lg border border-dashed border-slate-300 px-3 text-sm text-slate-600 hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-40"
            >
              <Plus className="size-4" aria-hidden />
              <Icon className="size-4" aria-hidden />
              {label}
            </button>
          )
        })}
      </div>

      {cashRow && (
        <div className="mb-3 flex flex-wrap gap-2">
          {['500', '1000', '5000', '10000'].map((step) => (
            <Button
              key={step}
              variant="secondary"
              onClick={() =>
                update(cashRow.id, { input: addDecimal(parseAmountInput(cashRow.input) ?? '0', step) })
              }
            >
              Espèces +{formatMoney(step)}
            </Button>
          ))}
        </div>
      )}

      {walkIn && (
        <div className="mb-3 grid grid-cols-2 gap-2 rounded-lg border border-slate-200 p-3">
          <p className="col-span-2 text-sm font-medium text-slate-700">Client de passage</p>
          <label className="block text-sm">
            <span className="mb-1 block text-slate-600">Téléphone *</span>
            <input
              type="tel"
              inputMode="tel"
              autoComplete="tel"
              value={walkPhone}
              onChange={(e) => setWalkPhone(e.target.value)}
              aria-label="Téléphone du client de passage"
              aria-invalid={walkPhoneError !== null}
              className="min-h-11 w-full rounded-lg border border-slate-300 px-3 outline-brand-500 aria-invalid:border-red-400"
            />
          </label>
          <label className="block text-sm">
            <span className="mb-1 block text-slate-600">Nom (facultatif)</span>
            <input
              value={walkName}
              onChange={(e) => setWalkName(e.target.value)}
              aria-label="Nom du client de passage"
              className="min-h-11 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
            />
          </label>
          {walkPhoneError && <p className="col-span-2 text-sm text-red-600">{walkPhoneError}</p>}
        </div>
      )}
      {quoteWithoutCustomer && (
        <p className="mb-3 rounded-lg bg-amber-50 p-2 text-sm text-amber-800">
          Ce devis n'a pas de client : associez-en un dans le panier avant de le transformer en vente.
        </p>
      )}

      <dl className="mb-3 space-y-1 rounded-lg bg-slate-50 p-3 text-sm">
        <div className="flex justify-between">
          <dt className="text-slate-600">Payé</dt>
          <dd className="tabular-nums">{formatMoney(result.paid)}</dd>
        </div>
        {result.ok ? (
          !isZero(result.change) && (
            <div className="flex justify-between text-base font-semibold">
              <dt>Monnaie à rendre</dt>
              <dd className="tabular-nums">{formatMoney(result.change)}</dd>
            </div>
          )
        ) : (
          <>
            {!isZero(result.remaining) && (
              <div className="flex justify-between font-semibold">
                <dt>Reste à payer</dt>
                <dd className="tabular-nums">{formatMoney(result.remaining)}</dd>
              </div>
            )}
            <p className="text-red-600">{REASON[result.reason]}</p>
          </>
        )}
        {cart.customer && creditAfter && !isZero(creditPart) && (
          <p className={clsx(overLimit ? 'text-red-600' : 'text-slate-600')}>
            Encours après vente : {formatMoney(creditAfter)} / plafond {formatMoney(cart.customer.credit_limit)}
            {overLimit && ' — plafond dépassé'}
          </p>
        )}
      </dl>

      {!online && (
        <p className="mb-2 rounded-lg bg-amber-50 p-2 text-sm text-amber-800">
          Hors ligne : la vente sera enregistrée sur cet appareil et envoyée au retour du réseau.
          {cart.quote && ' La transformation d\'un devis exige une connexion.'}
        </p>
      )}
      {lossBlocked && isAdmin(user) && (
        <label className="mb-2 block text-sm">
          <span className="mb-1 block font-medium text-slate-700">Motif de vente à perte</span>
          <input
            value={lossReason}
            onChange={(e) => setLossReason(e.target.value)}
            placeholder="Ex. fin de stock, déstockage"
            className="min-h-11 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
          />
          <span className="mt-1 block text-xs text-slate-500">
            Le prix est sous le coût moyen. La vente sera enregistrée et tracée au journal.
          </span>
        </label>
      )}
      {sale.isError && !queueing && !queueError && !isNetworkError(sale.error) && (
        <ErrorBox message={errorMessage(sale.error)} />
      )}
      {queueError && <ErrorBox message={queueError} />}
      <Button
        onClick={submit}
        loading={sale.isPending || queueing}
        disabled={!result.ok || overLimit || walkBlocked || quoteWithoutCustomer || (lossBlocked && isAdmin(user) && !lossMotif) || (!online && (!!cart.quote || !canSellOffline(entries.map((e) => ({ method: e.method })))))}
        className="mt-2 min-h-12 w-full text-base"
      >
        Valider la vente
      </Button>
    </Dialog.Content>
  )
}
