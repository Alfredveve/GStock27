import { useState } from 'react'
import { useMarginSettings, useSetMarginSettings } from '../../api/queries'
import { Button, ErrorBox, FormActions, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field } from '../catalog/fields'
import { MARGIN_PERCENT } from '../catalog/forms'

/** Seuil de marge minimale global (Admin) : vente à perte refusée, alertes sous le seuil. */
export function MarginForm() {
  const current = useMarginSettings()
  const save = useSetMarginSettings()
  const [draft, setDraft] = useState<string | null>(null)
  const [done, setDone] = useState(false)
  if (current.isPending) return <Spinner />
  if (current.isError) return <ErrorBox message={errorMessage(current.error)} />
  const value = draft ?? current.data.min_margin_percent
  const valid = MARGIN_PERCENT.test(value.trim())
  return (
    <form
      className="space-y-3 rounded-xl border border-slate-200 bg-white p-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!valid) return
        save.mutate(
          { min_margin_percent: value.trim() },
          {
            onSuccess: () => {
              setDraft(null)
              setDone(true)
            },
          },
        )
      }}
    >
      <p className="text-sm text-slate-600">
        Seuil global actuel : <strong>{current.data.min_margin_percent} %</strong>. Il s'applique aux produits sans seuil
        propre (fiche produit). Une vente à perte (prix sous le coût moyen) reste refusée sauf dérogation Admin.
      </p>
      <Field
        label="Seuil de marge minimale (%)"
        inputMode="decimal"
        value={value}
        onChange={(e) => {
          setDraft(e.target.value)
          setDone(false)
          save.reset()
        }}
        error={!valid && value.trim() !== '' ? '0 à 100 %, 4 décimales maximum' : undefined}
      />
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      {done && <p className="text-sm text-emerald-700">Seuil enregistré.</p>}
      <FormActions>
        <Button type="submit" loading={save.isPending} disabled={!valid || draft === null}>
          Enregistrer le seuil
        </Button>
      </FormActions>
    </form>
  )
}
