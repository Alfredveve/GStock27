import clsx from 'clsx'
import { FileText, Package, Percent, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Stepper } from '../../components/Stepper'
import { Button } from '../../components/ui'
import { formatMoney, parseAmountInput } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'
import { usePosStock } from '../offline/posData'
import { useOffline } from '../offline/useOffline'
import { packagingCap } from './availability'
import { PRICE_TYPE_LABEL, type CartLine, priceTypeOf, unitPrice, useCart } from './cart'
import { CustomerPicker } from './CustomerPicker'
import { discountValid, isZero, lineGross, lineNet } from './totals'
import { useCartSummary } from './useCartSummary'
import { MoneyInput } from '../../components/MoneyInput'

/** Remise en montant sur une ligne (Admin/Superuser) ; le serveur revérifie le rôle. */
function DiscountEditor({ line }: { line: CartLine }) {
  const priceType = useCart((s) => s.priceType)
  const setDiscount = useCart((s) => s.setDiscount)
  const [open, setOpen] = useState(!isZero(line.discount))
  const [input, setInput] = useState(isZero(line.discount) ? '' : line.discount)
  const invalid = !discountValid(line, priceType)

  if (!open) {
    return (
      <button
        type="button"
        onClick={() => setOpen(true)}
        className="inline-flex min-h-10 items-center gap-1 rounded-lg px-2 text-xs text-brand-700 hover:bg-brand-50"
      >
        <Percent className="size-3.5" aria-hidden /> Remise
      </button>
    )
  }
  return (
    <label className="flex items-center gap-1 text-xs text-slate-600">
      Remise
      <MoneyInput
        autoFocus
        inputMode="decimal"
        aria-label={`Remise ${line.productName} ${line.packagingName}`}
        aria-invalid={invalid}
        value={input}
        onChange={(e) => {
          setInput(e.target.value)
          const v = e.target.value.trim() === '' ? '0' : parseAmountInput(e.target.value)
          // Saisie invalide conservée telle quelle pour bloquer l'encaissement.
          setDiscount(line.packagingId, v ?? e.target.value)
        }}
        onBlur={() => {
          if (input.trim() === '') setOpen(false)
        }}
        className="min-h-10 w-24 rounded-md border border-slate-300 px-2 text-right text-sm tabular-nums outline-brand-500 aria-invalid:border-red-400"
      />
    </label>
  )
}

/**
 * Panier : `sale` = encaissement (POS), `quote` = création de devis (sans emballages ni consigne).
 * Un devis chargé (transformation) fige lignes, prix, remises et type de prix.
 */
export function CartPanel({ onCheckout, mode = 'sale' }: { onCheckout: () => void; mode?: 'sale' | 'quote' }) {
  const lines = useCart((s) => s.lines)
  const quote = useCart((s) => s.quote)
  const priceType = useCart((s) => s.priceType)
  const customer = useCart((s) => s.customer)
  const setPriceType = useCart((s) => s.setPriceType)
  const setQuantity = useCart((s) => s.setQuantity)
  const setReturned = useCart((s) => s.setReturned)
  const clear = useCart((s) => s.clear)
  const sum = useCartSummary()
  const manager = isManager(useAuth((s) => s.user))
  const stock = usePosStock()
  const { online } = useOffline()
  // Plafond en ligne : quantité maximale de cette ligne, sans dépasser le stock du produit.
  const cap = (l: CartLine) =>
    packagingCap(lines, stock.data, { ...l, quantity: 0 }, l.trackStock !== false)

  const isQuote = mode === 'quote'
  const frozen = quote !== null
  const canCheckout =
    lines.length > 0 &&
    sum.total !== null &&
    // Vente : client optionnel (sinon passage, saisi à l'encaissement) ; devis : client requis à la transformation (CheckoutDialog).
    (isQuote ? !frozen : !sum.returnedInvalid && !sum.containersLoading)

  return (
    <div className="flex h-full flex-col gap-3">
      {frozen && (
        <div className="flex items-center justify-between gap-2 rounded-lg border border-brand-200 bg-brand-50 p-2 text-sm">
          <p className="flex min-w-0 items-center gap-2 text-brand-800">
            <FileText className="size-4 shrink-0" aria-hidden />
            <span>Devis {quote.number}<br /><span className="text-xs">prix garantis</span></span>
          </p>
          <Button variant="ghost" onClick={clear}>
            Abandonner
          </Button>
        </div>
      )}
      <div className="flex items-center justify-between gap-2">
        <div role="group" aria-label="Type de prix" className="inline-flex rounded-lg border border-slate-300 bg-white p-0.5">
          {(['retail', 'wholesale', 'mixed'] as const).map((t) => {
            // Impossible de passer à ce type si une ligne n'a pas de prix dans ce type.
            const blocked =
              priceType !== t && lines.some((l) => l.prices[priceTypeOf(l.unitsPerPackage, t)] === null)
            return (
            <button
              key={t}
              type="button"
              aria-pressed={priceType === t}
              disabled={frozen || blocked}
              title={blocked ? 'Le panier contient un produit sans ce prix : videz le panier pour changer' : undefined}
              onClick={() => setPriceType(t)}
              className={clsx(
                'min-h-9 rounded-md px-3 text-sm',
                priceType === t ? 'bg-brand-600 text-white' : 'text-slate-600',
              )}
            >
              {t === 'retail' ? 'Détail' : t === 'wholesale' ? 'Gros' : 'Mixte'}
            </button>
            )
          })}
        </div>
        {lines.length > 0 && !frozen && (
          <Button variant="ghost" onClick={clear} aria-label="Vider le panier">
            <Trash2 className="size-4" aria-hidden /> Vider
          </Button>
        )}
      </div>

      <CustomerPicker quote={isQuote} />

      <ul className="min-h-0 flex-1 space-y-2 overflow-y-auto">
        {lines.length === 0 && (
          <li className="py-8 text-center text-sm text-slate-500">Panier vide.</li>
        )}
        {lines.map((l) => {
          const price = unitPrice(l, priceType)
          const gross = lineGross(l, priceType)
          const net = lineNet(l, priceType)
          const discounted = !isZero(l.discount) && gross !== null
          return (
            <li key={l.packagingId} className="rounded-lg border border-slate-200 bg-white p-2">
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <p className="truncate text-sm font-medium">{l.productName}</p>
                  <p className="text-xs text-slate-500">
                    {l.packagingName}
                    {l.unitsPerPackage > 1 && ` ×${l.unitsPerPackage}`} ·{' '}
                    {price === null ? (
                      <span className="text-red-600">pas de prix {PRICE_TYPE_LABEL[priceTypeOf(l.unitsPerPackage, priceType)]}</span>
                    ) : (
                      formatMoney(price)
                    )}
                  </p>
                </div>
                <div className="text-right tabular-nums">
                  {discounted && (
                    <p className="text-xs text-slate-400 line-through">{formatMoney(gross)}</p>
                  )}
                  <p className="text-sm font-semibold">{net === null ? '—' : formatMoney(net)}</p>
                </div>
              </div>
              {discounted && net === null && (
                <p className="mt-1 text-xs text-red-600">Remise invalide (supérieure au montant ou trop de décimales).</p>
              )}
              <div className="mt-2 flex items-center justify-between gap-2">
                {manager && !frozen ? <DiscountEditor line={l} /> : <span />}
                {frozen ? (
                  <span className="text-sm text-slate-600 tabular-nums">× {l.quantity}</span>
                ) : (
                  <Stepper
                    label={`quantité ${l.productName} ${l.packagingName}`}
                    value={l.quantity}
                    max={online ? (cap(l) ?? undefined) : undefined}
                    onChange={(v) => setQuantity(l.packagingId, v)}
                  />
                )}
              </div>
            </li>
          )
        })}
      </ul>

      {!isQuote && sum.flows.length > 0 && (
        <section className="rounded-lg border border-slate-200 bg-white p-2">
          <h3 className="mb-2 flex items-center gap-1 text-[0.8125rem] font-bold text-slate-700">
            <Package className="size-3.5" aria-hidden /> Emballages — vides rendus
          </h3>
          <ul className="space-y-2">
            {sum.flows.map((f) => (
              <li key={f.containerId} className="flex items-center justify-between gap-2 text-sm">
                <div className="min-w-0">
                  <p className="truncate">{f.name}</p>
                  <p className="text-xs text-slate-500">
                    {f.out} parti(s)
                    {customer === null && !isZero(f.deposit) && ` · consigne ${formatMoney(f.deposit)}`}
                  </p>
                </div>
                <Stepper
                  label={`vides rendus ${f.name}`}
                  value={f.returned}
                  onChange={(v) => setReturned(f.containerId, v)}
                />
              </li>
            ))}
          </ul>
          {sum.returnedInvalid && (
            <p className="mt-2 text-xs text-red-600">
              Pas plus de vides rendus que d'emballages vendus.
            </p>
          )}
        </section>
      )}
      {!isQuote && sum.containersError && (
        <p className="text-xs text-amber-700">Consignes indisponibles : le montant final sera calculé par le serveur.</p>
      )}

      <dl className="space-y-1 border-t border-slate-200 pt-2 text-sm">
        {!isZero(sum.discount) && (
          <div className="flex justify-between">
            <dt className="text-slate-600">Remises</dt>
            <dd className="tabular-nums">−{formatMoney(sum.discount)}</dd>
          </div>
        )}
        <div className="flex justify-between">
          <dt className="text-slate-600">Marchandise (net)</dt>
          <dd className="tabular-nums">{sum.total === null ? '—' : formatMoney(sum.total)}</dd>
        </div>
        {!isQuote && !isZero(sum.deposit) && (
          <div className="flex justify-between">
            <dt className="text-slate-600">Consigne</dt>
            <dd className="tabular-nums">{formatMoney(sum.deposit)}</dd>
          </div>
        )}
        <div className="flex justify-between text-lg font-semibold">
          <dt>{isQuote ? 'Total du devis' : 'À payer'}</dt>
          <dd className="tabular-nums">
            {(isQuote ? sum.total : sum.due) === null ? '—' : formatMoney((isQuote ? sum.total : sum.due) ?? '0')}
          </dd>
        </div>
      </dl>
      {isQuote && frozen && (
        <p className="text-xs text-amber-700">Un devis est en cours de transformation : abandonnez-le pour en créer un nouveau.</p>
      )}
      <Button onClick={onCheckout} disabled={!canCheckout} className="min-h-12 w-full text-base">
        {isQuote ? 'Créer le devis' : 'Encaisser'}
      </Button>
    </div>
  )
}
