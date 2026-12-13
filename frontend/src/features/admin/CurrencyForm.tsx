import { useState } from 'react'
import { useSetCurrency } from '../../api/queries'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { useCurrency } from '../../stores/currency'
import { Field } from '../catalog/fields'
import { CURRENCY_PRESETS, type CurrencyFormState, currencyForm, currencyPayload } from './currency'

/** Devise de l'installation : préréglages ou saisie libre, confirmation en deux temps. */
export function CurrencyForm() {
  const current = useCurrency()
  const save = useSetCurrency()
  const [f, setF] = useState<CurrencyFormState>(() => currencyForm(current))
  const [confirm, setConfirm] = useState(false)
  const [done, setDone] = useState(false)
  const set = (patch: Partial<CurrencyFormState>) => {
    setF((x) => ({ ...x, ...patch }))
    setConfirm(false)
    setDone(false)
    save.reset()
  }
  const r = currencyPayload(f)
  return (
    <form
      className="space-y-3 rounded-xl border border-slate-200 bg-white p-4"
      onSubmit={(e) => {
        e.preventDefault()
        if ('error' in r) return
        if (!confirm) return setConfirm(true)
        save.mutate(r.value, { onSuccess: () => (setConfirm(false), setDone(true)) })
      }}
    >
      <p className="text-sm text-slate-600">
        Devise actuelle : <strong>{current.label}</strong> ({current.code}, {current.decimals} décimale(s))
      </p>
      <div className="flex flex-wrap gap-2">
        {Object.entries(CURRENCY_PRESETS).map(([k, c]) => (
          <Button key={k} variant="ghost" onClick={() => set(currencyForm(c))}>
            {c.label} ({c.code})
          </Button>
        ))}
      </div>
      <div className="grid grid-cols-3 gap-3">
        <Field label="Code" value={f.code} maxLength={3} onChange={(e) => set({ code: e.target.value })} />
        <Field label="Libellé" value={f.label} maxLength={8} onChange={(e) => set({ label: e.target.value })} />
        <Field label="Décimales" inputMode="numeric" value={f.decimals} onChange={(e) => set({ decimals: e.target.value })} />
      </div>
      <label className="block text-sm font-medium">
        Coupures (une par ligne, de la plus grande à la plus petite)
        <textarea
          rows={6}
          value={f.denominations}
          onChange={(e) => set({ denominations: e.target.value })}
          className="mt-1 block w-full rounded-lg border border-slate-300 px-3 py-2 font-normal tabular-nums outline-brand-500"
        />
      </label>
      {'error' in r && <p className="text-sm text-red-700">{r.error}</p>}
      <p className="text-sm text-amber-800">
        Aucun montant n'est converti : seuls l'affichage et les nouveaux documents changent. Les factures et avoirs déjà
        émis gardent leur devise.
      </p>
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      {done && <p className="text-sm text-emerald-700">Devise enregistrée.</p>}
      <FormActions>
        <Button type="submit" disabled={'error' in r || save.isPending}>
          {confirm ? 'Confirmer le changement de devise' : 'Enregistrer la devise'}
        </Button>
      </FormActions>
    </form>
  )
}
