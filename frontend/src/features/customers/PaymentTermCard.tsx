import { useState } from 'react'
import { usePaymentTerm, useSetPaymentTerm } from '../../api/queries'
import { Button, Card, ErrorBox, FormActions, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field } from '../catalog/fields'
import { termPayload } from './paymentTerm'

/** Délai de paiement du client (gérant) : au-delà, la dette non soldée est en retard. */
export function PaymentTermCard({ customerId }: { customerId: string }) {
  const q = usePaymentTerm(customerId)
  const save = useSetPaymentTerm(customerId)
  const [editing, setEditing] = useState(false)
  const [value, setValue] = useState('')
  const [error, setError] = useState<string | null>(null)

  const start = () => {
    setValue(q.data?.payment_term_days?.toString() ?? '')
    setError(null)
    save.reset()
    setEditing(true)
  }

  const submit = () => {
    const r = termPayload(value)
    if (!r.ok) return setError('Saisissez un nombre de jours entier entre 0 et 3650, ou laissez vide.')
    save.mutate(r.days, { onSuccess: () => setEditing(false) })
  }

  return (
    <Card title="Délai de paiement">
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : editing ? (
        <form
          className="space-y-3"
          onSubmit={(e) => {
            e.preventDefault()
            submit()
          }}
        >
          <Field
            label="Délai (jours)"
            inputMode="numeric"
            value={value}
            onChange={(e) => {
              setValue(e.target.value)
              setError(null)
            }}
            error={error ?? undefined}
            placeholder="Vide = aucun suivi"
          />
          {save.isError && <ErrorBox message={errorMessage(save.error)} />}
          <FormActions>
            <Button variant="secondary" onClick={() => setEditing(false)}>
              Annuler
            </Button>
            <Button type="submit" loading={save.isPending}>
              Enregistrer
            </Button>
          </FormActions>
        </form>
      ) : (
        <div className="flex flex-wrap items-center justify-between gap-3">
          <p className="text-sm">
            {q.data.payment_term_days === null
              ? "Aucun suivi d'échéance : ce client n'apparaît pas dans les relances."
              : `${q.data.payment_term_days} jour(s) après la dette : au-delà, la dette non soldée est en retard.`}
          </p>
          <Button variant="secondary" onClick={start}>
            Modifier
          </Button>
        </div>
      )}
    </Card>
  )
}
