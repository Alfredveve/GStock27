import { useState } from 'react'
import { useNavigate } from 'react-router'
import { useCreateQuote } from '../../api/queries'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { useCart } from '../pos/cart'
import { useCartSummary } from '../pos/useCartSummary'
import { DEFAULT_VALIDITY_DAYS, localDate, quotePayload } from './quotes'

const input = 'mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

/** Validité et notes, puis création : le panier est vidé et la fiche du devis s'ouvre. */
export function CreateQuoteForm() {
  const depotId = useAuth((s) => s.depotId)
  const cart = useCart()
  const sum = useCartSummary()
  const create = useCreateQuote(depotId)
  const navigate = useNavigate()
  const [validUntil, setValidUntil] = useState(localDate(DEFAULT_VALIDITY_DAYS))
  const [notes, setNotes] = useState('')
  const [errors, setErrors] = useState<Record<string, string>>({})

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        const r = quotePayload(
          { lines: cart.lines, priceType: cart.priceType, customerId: cart.customer?.id, idempotencyKey: cart.idempotencyKey },
          validUntil,
          notes,
        )
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        create.mutate(r.value, {
          onSuccess: (q) => {
            cart.clear()
            navigate(`/quotes/${q.id}`)
          },
        })
      }}
    >
      <p className="flex justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
        <span>
          {sum.itemCount} article(s) · {cart.customer?.name ?? 'sans client'}
        </span>
        <strong className="tabular-nums">{sum.total === null ? '—' : formatMoney(sum.total)}</strong>
      </p>
      <label className="block text-sm font-medium">
        Valable jusqu'au (inclus)
        <input
          type="date"
          required
          min={localDate()}
          max={localDate(366)}
          value={validUntil}
          onChange={(e) => setValidUntil(e.target.value)}
          aria-invalid={!!errors.valid_until}
          className={input}
        />
        {errors.valid_until && <span className="text-xs font-normal text-red-600">{errors.valid_until}</span>}
      </label>
      <label className="block text-sm font-medium">
        Notes (facultatif)
        <textarea maxLength={500} rows={2} value={notes} onChange={(e) => setNotes(e.target.value)} className={`${input} py-2`} />
      </label>
      <p className="text-xs text-slate-500">
        Prix et remises garantis jusqu'à cette date. Consigne des emballages calculée à la vente. Aucun effet sur le stock.
      </p>
      {errors.lines && <p className="text-sm text-red-600">{errors.lines}</p>}
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} className="min-h-12 sm:min-h-10">
          Enregistrer le devis
        </Button>
      </FormActions>
    </form>
  )
}
