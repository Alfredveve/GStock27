import { Wallet } from 'lucide-react'
import { type FormEvent, type ReactNode, useState } from 'react'
import { useCashSession, useOpenCashSession } from '../../api/queries'
import { Button, Card, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { parseAmountInput } from '../../lib/money'
import { useAuth } from '../../stores/auth'

/** La vente exige une session de caisse ouverte sur le dépôt courant. */
export function SessionGate({ children }: { children: ReactNode }) {
  const depotId = useAuth((s) => s.depotId)
  const session = useCashSession()
  const open = useOpenCashSession(depotId)
  const [float, setFloat] = useState('0')
  const amount = parseAmountInput(float)

  if (session.isPending) return <Spinner />
  if (session.isError) return <ErrorBox message={errorMessage(session.error)} />
  if (session.data && session.data.depot_id === depotId) return <>{children}</>

  if (session.data) {
    return (
      <Card>
        <p className="text-sm text-slate-600">
          Votre caisse est ouverte sur un autre dépôt. Sélectionnez ce dépôt pour vendre, ou
          clôturez la session en cours.
        </p>
      </Card>
    )
  }

  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (amount !== null) open.mutate(amount)
  }
  return (
    <Card className="mx-auto max-w-sm">
      <form onSubmit={submit} className="space-y-4">
        <div className="flex items-center gap-2">
          <Wallet className="size-5 text-brand-600" aria-hidden />
          <h1 className="font-semibold">Ouvrir la caisse</h1>
        </div>
        {open.isError && <ErrorBox message={errorMessage(open.error)} />}
        <label className="block space-y-1">
          <span className="text-sm font-medium">Fonds de caisse</span>
          <input
            inputMode="decimal"
            value={float}
            onChange={(e) => setFloat(e.target.value)}
            aria-invalid={amount === null}
            className="min-h-10 w-full rounded-lg border border-slate-300 px-3 tabular-nums outline-brand-500 aria-invalid:border-red-400"
          />
        </label>
        <Button type="submit" className="w-full" loading={open.isPending} disabled={amount === null}>
          Ouvrir la caisse
        </Button>
      </form>
    </Card>
  )
}
