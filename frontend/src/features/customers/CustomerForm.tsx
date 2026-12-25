import { useState } from 'react'
import { useSaveCustomer } from '../../api/queries'
import type { Customer } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { isManager, useAuth } from '../../stores/auth'
import { Check, Field } from '../catalog/fields'
import { customerForm, customerPayload } from './credit'

/** Création ou modification ; plafond et activation visibles des Admin/Superuser seulement. */
export function CustomerForm({ customer, onDone }: { customer?: Customer; onDone: (c: Customer) => void }) {
  const manager = isManager(useAuth((s) => s.user))
  const save = useSaveCustomer(customer?.id)
  const [f, setF] = useState(() => customerForm(customer))
  const [errors, setErrors] = useState<Record<string, string>>({})
  const r = customerPayload(f, manager, customer)
  const dirty = !r.ok || Object.keys(r.value).length > 0 || !customer

  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (customer && Object.keys(r.value).length === 0) return onDone(customer)
        save.mutate(r.value, { onSuccess: onDone })
      }}
    >
      <div className="grid grid-cols-[8rem_1fr] gap-3">
        <Field
          label="Code"
          value={f.code}
          onChange={(e) => setF({ ...f, code: e.target.value })}
          error={errors.code}
          autoFocus={!customer}
          disabled={!!customer && !manager}
          title={customer && !manager ? 'Modifiable par un gérant' : undefined}
        />
        <Field label="Nom" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} />
      </div>
      {customer && <p className="text-xs text-slate-500">Code = référence comptable du tiers : figé dès qu'il figure dans un mois clôturé.</p>}
      <Field
        label="Téléphone"
        type="tel"
        inputMode="tel"
        value={f.phone}
        onChange={(e) => setF({ ...f, phone: e.target.value })}
        error={errors.phone}
      />
      <Field label="Adresse" value={f.address} onChange={(e) => setF({ ...f, address: e.target.value })} />
      {manager && (
        <>
          <Field
            label="Plafond de crédit"
            inputMode="decimal"
            value={f.creditLimit}
            onChange={(e) => setF({ ...f, creditLimit: e.target.value })}
            error={errors.creditLimit}
          />
          <p className="-mt-1 text-xs text-slate-500">0 = pas de vente à crédit. Modification journalisée.</p>
          {customer && (
            <Check
              label="Client actif"
              checked={f.isActive}
              onChange={(v) => setF({ ...f, isActive: v })}
              hint="Un client inactif ne peut plus être choisi en caisse."
            />
          )}
        </>
      )}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <FormActions>
        <Button type="submit" loading={save.isPending} disabled={!dirty} className="min-h-12 sm:min-h-10">
          {customer ? 'Enregistrer' : 'Créer le client'}
        </Button>
      </FormActions>
    </form>
  )
}
