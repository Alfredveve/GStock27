import { AlertTriangle } from 'lucide-react'
import { useState } from 'react'
import { Link } from 'react-router'
import { useCancelSale, useCashSession } from '../../api/queries'
import type { SaleResponse } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { compareDecimal, formatMoney } from '../../lib/money'
import { cancellationEffects } from './refund'

/** Annulation : motif obligatoire, effets annoncés, confirmation en deux temps. */
export function CancelForm({ sale, onDone }: { sale: SaleResponse; onDone: () => void }) {
  const cancel = useCancelSale(sale.id)
  const session = useCashSession()
  const [reason, setReason] = useState('')
  const [confirming, setConfirming] = useState(false)
  const fx = cancellationEffects(sale)
  const needsCash = compareDecimal(fx.cash, '0') > 0
  const noSession = needsCash && session.data === null
  const short =
    needsCash && session.data ? compareDecimal(session.data.current_cash, fx.cash) < 0 : false
  // Le serveur refuse un remboursement supérieur aux espèces de la session.
  const valid = reason.trim().length > 0 && !noSession && !short

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        if (!valid) return
        if (!confirming) return setConfirming(true)
        cancel.mutate(reason.trim(), { onSuccess: onDone })
      }}
      className="space-y-4"
    >
      <ul className="space-y-1 rounded-lg bg-slate-50 p-3 text-sm text-slate-700">
        <li>Les articles reviennent en stock au coût d'origine.</li>
        {needsCash && (
          <li>
            Espèces à rendre depuis votre caisse : <strong className="tabular-nums">{formatMoney(fx.cash)}</strong>
          </li>
        )}
        {compareDecimal(fx.credit, '0') > 0 && (
          <li>
            Dette du client annulée : <strong className="tabular-nums">{formatMoney(fx.credit)}</strong>
          </li>
        )}
        {compareDecimal(fx.other, '0') > 0 && (
          <li>
            Mobile money / carte / virement ({formatMoney(fx.other)}) : remboursement hors caisse, à faire
            manuellement.
          </li>
        )}
        {sale.containers.length > 0 && <li>Les mouvements d'emballages sont inversés.</li>}
      </ul>

      {noSession && (
        <p role="alert" className="flex gap-2 text-sm text-red-700">
          <AlertTriangle className="size-4 shrink-0" aria-hidden />
          <span>
            Ouvrez votre caisse pour rendre les espèces.{' '}
            <Link to="/pos" className="underline">
              Point de vente
            </Link>
          </span>
        </p>
      )}
      {short && session.data && (
        <p role="alert" className="flex gap-2 text-sm text-red-700">
          <AlertTriangle className="size-4 shrink-0" aria-hidden />
          Espèces en caisse : {formatMoney(session.data.current_cash)}, insuffisantes pour rendre {formatMoney(fx.cash)}
          (faites un apport depuis « Ma caisse »).
        </p>
      )}

      <label className="block text-sm font-medium">
        Motif
        <textarea
          required
          maxLength={500}
          rows={2}
          value={reason}
          onChange={(e) => {
            setReason(e.target.value)
            setConfirming(false)
          }}
          className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 font-normal outline-brand-500"
        />
      </label>

      {confirming && (
        <p role="alert" className="rounded-lg bg-red-50 p-3 text-sm text-red-800">
          L'annulation est définitive et journalisée. Confirmez pour annuler la vente {sale.number}.
        </p>
      )}
      {cancel.isError && <ErrorBox message={errorMessage(cancel.error)} />}
      <FormActions>
        <Button
          type="submit"
          disabled={!valid}
          loading={cancel.isPending}
          className={confirming ? 'min-h-12 sm:min-h-10 bg-red-600 hover:bg-red-700' : 'min-h-12 sm:min-h-10'}
        >
          {confirming ? "Confirmer l'annulation" : 'Annuler la vente'}
        </Button>
      </FormActions>
    </form>
  )
}
