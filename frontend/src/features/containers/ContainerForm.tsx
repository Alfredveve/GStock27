import { useState } from 'react'
import { useSaveContainer } from '../../api/queries'
import type { Container } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Check, Field } from '../catalog/fields'
import { containerPayload } from './containers'

export function ContainerForm({ container, onDone }: { container?: Container; onDone: () => void }) {
  const save = useSaveContainer(container?.id)
  const [f, setF] = useState({
    code: container?.code ?? '',
    name: container?.name ?? '',
    price: container?.deposit_price ?? '',
    isActive: container?.is_active ?? true,
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const r = containerPayload(f, container)
  const dirty = !container || !r.ok || Object.keys(r.value).length > 0
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (Object.keys(r.value).length === 0) return onDone()
        save.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <div className="grid grid-cols-[7rem_1fr] gap-3">
        <Field label="Code" value={f.code} onChange={(e) => setF({ ...f, code: e.target.value })} error={errors.code} />
        <Field label="Nom" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} />
      </div>
      <Field
        label="Prix de consigne"
        inputMode="decimal"
        value={f.price}
        onChange={(e) => setF({ ...f, price: e.target.value })}
        error={errors.price}
      />
      <p className="-mt-1 text-xs text-slate-500">
        S'applique aux prochaines ventes et remboursements ; les opérations passées gardent leur prix. Changement journalisé.
      </p>
      {container && <Check label="Emballage actif" checked={f.isActive} onChange={(v) => setF({ ...f, isActive: v })} />}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <FormActions>
        <Button type="submit" loading={save.isPending} disabled={!dirty} className="min-h-12 sm:min-h-10">
          {container ? 'Enregistrer' : "Créer l'emballage"}
        </Button>
      </FormActions>
    </form>
  )
}
