import { type FormEvent, useState } from 'react'
import { useCashMovement } from '../../api/queries'
import type { CashSession } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { compareDecimal, formatMoney, parseAmountInput } from '../../lib/money'
import { MoneyInput } from '../../components/MoneyInput'

/** Apport ou retrait d'espèces : motif obligatoire (audité). */
export function MovementForm({
  session,
  kind,
  onDone,
}: {
  session: CashSession
  kind: 'cash_in' | 'cash_out'
  onDone: () => void
}) {
  const [amount, setAmount] = useState('')
  const [reason, setReason] = useState('')
  const mutation = useCashMovement(session.id)
  const value = parseAmountInput(amount)
  const tooMuch = kind === 'cash_out' && value !== null && compareDecimal(value, session.current_cash) > 0
  const valid = value !== null && compareDecimal(value, '0') > 0 && !tooMuch && reason.trim().length > 0

  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (valid) mutation.mutate({ kind, amount: value, reason: reason.trim() }, { onSuccess: onDone })
  }
  return (
    <form onSubmit={submit} className="space-y-4">
      {mutation.isError && <ErrorBox message={errorMessage(mutation.error)} />}
      <label className="block space-y-1">
        <span className="text-sm font-medium">Montant</span>
        <MoneyInput
          autoFocus
          inputMode="decimal"
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
          className="min-h-12 w-full rounded-lg border border-slate-300 px-3 text-lg tabular-nums outline-brand-500"
        />
      </label>
      {kind === 'cash_out' && (
        <p className={tooMuch ? 'text-sm text-red-600' : 'text-sm text-slate-500'}>
          Espèces en caisse : {formatMoney(session.current_cash)}
          {tooMuch && ' — retrait supérieur aux espèces disponibles'}
        </p>
      )}
      <label className="block space-y-1">
        <span className="text-sm font-medium">Motif</span>
        <input
          required
          maxLength={255}
          placeholder={kind === 'cash_in' ? 'Ex. : complément de monnaie' : 'Ex. : dépôt en banque'}
          value={reason}
          onChange={(e) => setReason(e.target.value)}
          className="min-h-10 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
        />
      </label>
      <FormActions>
        <Button type="submit" loading={mutation.isPending} disabled={!valid} className="min-h-12 sm:min-h-10">
          {kind === 'cash_in' ? 'Enregistrer l’apport' : 'Enregistrer le retrait'}
        </Button>
      </FormActions>
    </form>
  )
}
