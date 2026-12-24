import clsx from 'clsx'
import { type FormEvent, useState } from 'react'
import { useCloseCashSession } from '../../api/queries'
import type { CashSession } from '../../api/types'
import { Stepper } from '../../components/Stepper'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney, mulDecimalInt, parseAmountInput, subtractDecimal } from '../../lib/money'
import { useCurrency } from '../../stores/currency'
import { countTotal, differenceKind } from './summary'
import { DifferenceBadge } from './DifferenceBadge'
import { MoneyInput } from '../../components/MoneyInput'

/**
 * Clôture : comptage des espèces (billetage ou saisie directe). L'écart affiché est indicatif ;
 * le serveur fige l'attendu au moment de la clôture (des ventes peuvent arriver entre-temps).
 */
export function CloseForm({
  session,
  onDone,
}: {
  session: CashSession
  onDone: (closed: CashSession) => void
}) {
  const [mode, setMode] = useState<'count' | 'total'>('count')
  const [counts, setCounts] = useState<Record<string, number>>({})
  const [typed, setTyped] = useState('')
  const [note, setNote] = useState('')
  const [confirm, setConfirm] = useState(false)
  const mutation = useCloseCashSession(session.id)
  const denominations = useCurrency((s) => s.denominations)

  const counted = mode === 'count' ? countTotal(counts) : parseAmountInput(typed)
  const difference = counted === null ? null : subtractDecimal(counted, session.current_cash)
  const kind = difference === null ? null : differenceKind(difference)
  // Un écart doit être expliqué.
  const noteRequired = kind !== null && kind !== 'balanced'
  const valid = counted !== null && (!noteRequired || note.trim().length > 0)

  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (!valid || counted === null) return
    if (!confirm) {
      setConfirm(true)
      return
    }
    mutation.mutate(
      { counted_cash: counted, note: note.trim() || undefined },
      { onSuccess: onDone },
    )
  }

  return (
    <form onSubmit={submit} className="space-y-4">
      {mutation.isError && <ErrorBox message={errorMessage(mutation.error)} />}
      <div role="group" aria-label="Mode de comptage" className="inline-flex rounded-lg border border-slate-300 p-0.5">
        {(
          [
            ['count', 'Billetage'],
            ['total', 'Montant total'],
          ] as const
        ).map(([m, label]) => (
          <button
            key={m}
            type="button"
            aria-pressed={mode === m}
            onClick={() => {
              setMode(m)
              setConfirm(false)
            }}
            className={clsx(
              'min-h-9 rounded-md px-3 text-sm',
              mode === m ? 'bg-brand-600 text-white' : 'text-slate-600',
            )}
          >
            {label}
          </button>
        ))}
      </div>

      {mode === 'count' ? (
        <ul className="divide-y divide-slate-100 rounded-lg border border-slate-200">
          {denominations.map((d) => {
            const n = counts[d] ?? 0
            return (
              <li key={d} className="flex items-center justify-between gap-2 px-3 py-1.5">
                <span className="w-16 text-sm font-medium tabular-nums">{formatMoney(d)}</span>
                <Stepper
                  label={`nombre de ${d}`}
                  value={n}
                  onChange={(v) => {
                    setCounts((c) => ({ ...c, [d]: v }))
                    setConfirm(false)
                  }}
                />
                <span className="w-24 text-right text-sm text-slate-600 tabular-nums">
                  {n > 0 ? formatMoney(mulDecimalInt(d, n)) : '—'}
                </span>
              </li>
            )
          })}
        </ul>
      ) : (
        <label className="block space-y-1">
          <span className="text-sm font-medium">Espèces comptées</span>
          <MoneyInput
            autoFocus
            inputMode="decimal"
            value={typed}
            onChange={(e) => {
              setTyped(e.target.value)
              setConfirm(false)
            }}
            className="min-h-12 w-full rounded-lg border border-slate-300 px-3 text-lg tabular-nums outline-brand-500"
          />
        </label>
      )}

      <dl className="space-y-1 rounded-lg bg-slate-50 p-3 text-sm">
        <div className="flex justify-between">
          <dt className="text-slate-600">Espèces attendues</dt>
          <dd className="tabular-nums">{formatMoney(session.current_cash)}</dd>
        </div>
        <div className="flex justify-between">
          <dt className="text-slate-600">Espèces comptées</dt>
          <dd className="font-semibold tabular-nums">{counted === null ? '—' : formatMoney(counted)}</dd>
        </div>
        <div className="flex items-center justify-between">
          <dt className="text-slate-600">Écart</dt>
          <dd>{difference !== null && <DifferenceBadge difference={difference} />}</dd>
        </div>
      </dl>

      <label className="block space-y-1">
        <span className="text-sm font-medium">
          Note {noteRequired ? <span className="text-red-600">(obligatoire en cas d’écart)</span> : '(facultative)'}
        </span>
        <textarea
          maxLength={500}
          rows={2}
          value={note}
          onChange={(e) => setNote(e.target.value)}
          className="w-full rounded-lg border border-slate-300 px-3 py-2 outline-brand-500"
        />
      </label>

      {confirm && (
        <p role="alert" className="rounded-lg border border-amber-200 bg-amber-50 p-3 text-sm text-amber-800">
          La clôture est définitive : la session ne pourra plus recevoir de ventes. Confirmez pour
          clôturer avec {counted !== null && formatMoney(counted)} comptés.
        </p>
      )}
      <FormActions>
        <Button
          type="submit"
          loading={mutation.isPending}
          disabled={!valid}
          className={clsx('min-h-12 sm:min-h-10', confirm && 'bg-red-600 hover:bg-red-700')}
        >
          {confirm ? 'Confirmer la clôture' : 'Clôturer la caisse'}
        </Button>
      </FormActions>
    </form>
  )
}
