import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useCancelExpense, useExpense } from '../api/queries'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { input } from '../features/treasury/fields'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'

function Cancel({ id }: { id: string }) {
  const cancel = useCancelExpense(id)
  const [reason, setReason] = useState('')
  const [confirm, setConfirm] = useState(false)
  return (
    <Card title="Annuler la dépense">
      <p className="mb-2 text-sm text-slate-600">Le montant est rendu au compte payeur. L'annulation est définitive.</p>
      <input aria-label="Motif d'annulation" placeholder="Motif" value={reason} maxLength={255} onChange={(e) => setReason(e.target.value)} className={input} />
      {cancel.isError && <ErrorBox message={errorMessage(cancel.error)} />}
      <div className="mt-3 flex gap-2">
        {confirm ? (
          <>
            <Button variant="secondary" onClick={() => setConfirm(false)}>
              Retour
            </Button>
            <Button loading={cancel.isPending} onClick={() => cancel.mutate(reason.trim())}>
              Confirmer l'annulation
            </Button>
          </>
        ) : (
          <Button variant="secondary" disabled={!reason.trim()} onClick={() => setConfirm(true)}>
            Annuler la dépense
          </Button>
        )}
      </div>
    </Card>
  )
}

export function ExpensePage() {
  const { id } = useParams()
  const e = useExpense(id)
  if (e.isPending) return <Spinner />
  if (e.isError) return <ErrorBox message={errorMessage(e.error)} />
  const x = e.data
  return (
    <div className="space-y-3">
      <Link to="/treasury?tab=expenses" className="text-sm text-brand-700 underline">
        Dépenses
      </Link>
      <h1 className="text-2xl font-extrabold">Dépense {x.number}</h1>
      <Card>
        <dl className="grid grid-cols-2 gap-3 text-sm">
          {[
            ['Montant', formatMoney(x.amount)],
            ['Catégorie', x.category_name],
            ['Bénéficiaire', x.payee],
            ['Motif', x.reason],
            ['Payé depuis', x.account_name],
            ['N° de reçu', x.receipt_ref ?? '—'],
            ['Saisie', `${dateTime(x.created_at)} par ${x.user_name}`],
          ].map(([k, v]) => (
            <div key={k}>
              <dt className="text-slate-500">{k}</dt>
              <dd className="font-medium">{v}</dd>
            </div>
          ))}
        </dl>
      </Card>
      {x.status === 'cancelled' ? (
        <p className="rounded-lg bg-slate-100 p-3 text-sm text-slate-700">
          Annulée le {x.cancelled_at && dateTime(x.cancelled_at)} par {x.cancelled_by_name} : {x.cancel_reason}
        </p>
      ) : (
        <Cancel id={x.id} />
      )}
    </div>
  )
}
