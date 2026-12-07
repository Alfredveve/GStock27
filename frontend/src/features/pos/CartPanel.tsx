import clsx from 'clsx'
import { Package, Trash2 } from 'lucide-react'
import { Stepper } from '../../components/Stepper'
import { Button } from '../../components/ui'
import { formatMoney, mulDecimalInt } from '../../lib/money'
import { unitPrice, useCart } from './cart'
import { CustomerPicker } from './CustomerPicker'
import { isZero } from './totals'
import { useCartSummary } from './useCartSummary'

export function CartPanel({ onCheckout }: { onCheckout: () => void }) {
  const lines = useCart((s) => s.lines)
  const priceType = useCart((s) => s.priceType)
  const customer = useCart((s) => s.customer)
  const setPriceType = useCart((s) => s.setPriceType)
  const setQuantity = useCart((s) => s.setQuantity)
  const setReturned = useCart((s) => s.setReturned)
  const clear = useCart((s) => s.clear)
  const sum = useCartSummary()

  const canCheckout =
    lines.length > 0 && sum.total !== null && !sum.returnedInvalid && !sum.containersLoading

  return (
    <div className="flex h-full flex-col gap-3">
      <div className="flex items-center justify-between gap-2">
        <div role="group" aria-label="Type de prix" className="inline-flex rounded-lg border border-slate-300 bg-white p-0.5">
          {(['retail', 'wholesale'] as const).map((t) => (
            <button
              key={t}
              type="button"
              aria-pressed={priceType === t}
              onClick={() => setPriceType(t)}
              className={clsx(
                'min-h-9 rounded-md px-3 text-sm',
                priceType === t ? 'bg-brand-600 text-white' : 'text-slate-600',
              )}
            >
              {t === 'retail' ? 'Détail' : 'Gros'}
            </button>
          ))}
        </div>
        {lines.length > 0 && (
          <Button variant="ghost" onClick={clear} aria-label="Vider le panier">
            <Trash2 className="size-4" aria-hidden /> Vider
          </Button>
        )}
      </div>

      <CustomerPicker />

      <ul className="min-h-0 flex-1 space-y-2 overflow-y-auto">
        {lines.length === 0 && (
          <li className="py-8 text-center text-sm text-slate-500">Panier vide.</li>
        )}
        {lines.map((l) => {
          const price = unitPrice(l, priceType)
          return (
            <li key={l.packagingId} className="rounded-lg border border-slate-200 bg-white p-2">
              <div className="flex items-start justify-between gap-2">
                <div className="min-w-0">
                  <p className="truncate text-sm font-medium">{l.productName}</p>
                  <p className="text-xs text-slate-500">
                    {l.packagingName}
                    {l.unitsPerPackage > 1 && ` ×${l.unitsPerPackage}`} ·{' '}
                    {price === null ? (
                      <span className="text-red-600">pas de prix {priceType === 'retail' ? 'détail' : 'gros'}</span>
                    ) : (
                      formatMoney(price)
                    )}
                  </p>
                </div>
                <p className="text-sm font-semibold tabular-nums">
                  {price === null ? '—' : formatMoney(mulDecimalInt(price, l.quantity))}
                </p>
              </div>
              <div className="mt-2 flex justify-end">
                <Stepper
                  label={`quantité ${l.productName} ${l.packagingName}`}
                  value={l.quantity}
                  onChange={(v) => setQuantity(l.packagingId, v)}
                />
              </div>
            </li>
          )
        })}
      </ul>

      {sum.flows.length > 0 && (
        <section className="rounded-lg border border-slate-200 bg-white p-2">
          <h3 className="mb-2 flex items-center gap-1 text-xs font-semibold text-slate-600 uppercase">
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
              Client anonyme : pas plus de vides rendus que d'emballages vendus. Associez un client
              ou utilisez le remboursement de consigne.
            </p>
          )}
        </section>
      )}
      {sum.containersError && (
        <p className="text-xs text-amber-700">Consignes indisponibles : le montant final sera calculé par le serveur.</p>
      )}

      <dl className="space-y-1 border-t border-slate-200 pt-2 text-sm">
        <div className="flex justify-between">
          <dt className="text-slate-600">Marchandise</dt>
          <dd className="tabular-nums">{sum.total === null ? '—' : formatMoney(sum.total)}</dd>
        </div>
        {!isZero(sum.deposit) && (
          <div className="flex justify-between">
            <dt className="text-slate-600">Consigne</dt>
            <dd className="tabular-nums">{formatMoney(sum.deposit)}</dd>
          </div>
        )}
        <div className="flex justify-between text-lg font-semibold">
          <dt>À payer</dt>
          <dd className="tabular-nums">{sum.due === null ? '—' : formatMoney(sum.due)}</dd>
        </div>
      </dl>
      <Button onClick={onCheckout} disabled={!canCheckout} className="min-h-12 w-full text-base">
        Encaisser
      </Button>
    </div>
  )
}
