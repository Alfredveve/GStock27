import { useState } from 'react'
import { useSaveSupplier } from '../../api/queries'
import type { Supplier } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Check, Field } from '../catalog/fields'
import { supplierForm, supplierPayload } from './purchase'

export function SupplierForm({ supplier, onDone }: { supplier?: Supplier; onDone: (s: Supplier) => void }) {
  const save = useSaveSupplier(supplier?.id)
  const [f, setF] = useState(() => supplierForm(supplier))
  const [errors, setErrors] = useState<Record<string, string>>({})
  const r = supplierPayload(f, supplier)
  const dirty = !supplier || !r.ok || Object.keys(r.value).length > 0
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (supplier && Object.keys(r.value).length === 0) return onDone(supplier)
        save.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <div className="grid grid-cols-[8rem_1fr] gap-3">
        <Field label="Code" value={f.code} onChange={(e) => setF({ ...f, code: e.target.value })} error={errors.code} autoFocus={!supplier} />
        <Field label="Nom" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} />
      </div>
      {supplier && <p className="text-xs text-slate-500">Code = référence comptable du tiers : figé dès qu'il figure dans un mois clôturé.</p>}
      <Field label="Téléphone" type="tel" inputMode="tel" value={f.phone} onChange={(e) => setF({ ...f, phone: e.target.value })} />
      <Field label="Adresse" value={f.address} onChange={(e) => setF({ ...f, address: e.target.value })} />
      {supplier && (
        <Check
          label="Fournisseur actif"
          checked={f.isActive}
          onChange={(v) => setF({ ...f, isActive: v })}
          hint="Un fournisseur inactif ne peut plus recevoir d'achat."
        />
      )}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <FormActions>
        <Button type="submit" loading={save.isPending} disabled={!dirty} className="min-h-12 sm:min-h-10">
          {supplier ? 'Enregistrer' : 'Créer le fournisseur'}
        </Button>
      </FormActions>
    </form>
  )
}
