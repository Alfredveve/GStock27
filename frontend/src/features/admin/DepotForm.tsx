import { useState } from 'react'
import { useSaveDepot } from '../../api/queries'
import type { DepotDetail } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Check, Field } from '../catalog/fields'
import { depotPayload, type DepotForm as Form } from './admin'

export function DepotForm({ depot, onDone }: { depot?: DepotDetail; onDone: () => void }) {
  const save = useSaveDepot(depot?.id)
  const [f, setF] = useState<Form>({
    code: depot?.code ?? '',
    name: depot?.name ?? '',
    kind: depot?.kind === 'magasin' ? 'magasin' : 'depot',
    address: depot?.address ?? '',
    phone: depot?.phone ?? '',
    isActive: depot?.is_active ?? true,
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => {
    setF((x) => ({ ...x, ...patch }))
    save.reset()
  }
  const r = depotPayload(f, depot)
  const unchanged = !!depot && r.ok && Object.keys(r.value).length === 0
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (unchanged) return onDone()
        save.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <div className="grid grid-cols-[7rem_1fr] gap-3">
        <Field label="Code" value={f.code} onChange={(e) => set({ code: e.target.value })} error={errors.code} />
        <Field label="Nom" value={f.name} onChange={(e) => set({ name: e.target.value })} error={errors.name} />
      </div>
      {depot && f.code.trim() !== depot.code && (
        <p className="-mt-1 text-xs text-amber-700">Le code préfixe les numéros des prochains documents ; les documents existants gardent le leur.</p>
      )}
      <label className="block text-sm font-medium">
        Type
        <select
          value={f.kind}
          onChange={(e) => set({ kind: e.target.value as Form['kind'] })}
          className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500"
        >
          <option value="depot">Dépôt</option>
          <option value="magasin">Magasin</option>
        </select>
      </label>
      <Field label="Adresse" value={f.address} onChange={(e) => set({ address: e.target.value })} />
      <Field label="Téléphone" type="tel" value={f.phone} onChange={(e) => set({ phone: e.target.value })} />
      {depot && (
        <Check
          label="Dépôt actif"
          checked={f.isActive}
          onChange={(v) => set({ isActive: v })}
          hint="Un dépôt inactif n'accepte plus d'opérations ; son historique reste consultable."
        />
      )}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <FormActions>
        <Button type="submit" loading={save.isPending} disabled={unchanged} className="min-h-12 sm:min-h-10">
          {depot ? 'Enregistrer' : 'Créer le dépôt'}
        </Button>
      </FormActions>
    </form>
  )
}
