import { useState } from 'react'
import { useCommissionRates, useSetCommissionRate } from '../../api/queries'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { ratePayload } from './commission'

/** Admin : taux de commission (% de la marge) d'un utilisateur et historique. */
export function RateForm({ userId }: { userId: string }) {
  const rates = useCommissionRates(userId)
  const save = useSetCommissionRate(userId)
  const [rate, setRate] = useState('')
  const [from, setFrom] = useState('')
  const [error, setError] = useState('')
  return (
    <form
      className="space-y-3 border-t border-slate-200 pt-4"
      onSubmit={(e) => {
        e.preventDefault()
        const p = ratePayload(rate, from)
        if ('error' in p) return setError(p.error)
        setError('')
        save.mutate(p, { onSuccess: () => (setRate(''), setFrom('')) })
      }}
    >
      <h3 className="text-sm font-bold">Commission (% de la marge)</h3>
      {rates.data && rates.data.length > 0 ? (
        <ul className="text-sm text-slate-600">
          {rates.data.map((r) => (
            <li key={r.id}>
              {r.rate.replace('.', ',')} % depuis le {new Date(`${r.effective_from}T00:00:00`).toLocaleDateString('fr-FR')}
              <span className="text-slate-400"> · {r.set_by_name}</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="text-sm text-slate-500">Aucun taux : pas de commission.</p>
      )}
      <div className="grid grid-cols-2 gap-2">
        <label className="block text-sm font-medium">
          Nouveau taux (%)
          <input
            value={rate}
            inputMode="decimal"
            onChange={(e) => setRate(e.target.value)}
            className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
          />
        </label>
        <label className="block text-sm font-medium">
          À partir du (défaut : aujourd'hui)
          <input
            type="date"
            value={from}
            onChange={(e) => setFrom(e.target.value)}
            className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
          />
        </label>
      </div>
      {error && <p className="text-sm text-red-700">{error}</p>}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <Button type="submit" variant="secondary" loading={save.isPending}>
        Enregistrer le taux
      </Button>
    </form>
  )
}
