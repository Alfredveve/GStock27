import { ArrowLeft } from 'lucide-react'
import { Link, useParams } from 'react-router'
import { useCashSessionById, useUserNames } from '../api/queries'
import { ErrorBox, Spinner } from '../components/ui'
import { SessionView } from '../features/cash/SessionView'
import { errorMessage } from '../lib/api'
import { useAuth } from '../stores/auth'
import { useCurrency } from '../stores/currency'

/** Une session : la sienne (rapport de clôture) ou celle d'un vendeur (Admin/Superuser). */
export function CashSessionPage() {
  const { id } = useParams()
  const user = useAuth((s) => s.user)
  const q = useCashSessionById(id)
  const names = useUserNames(user?.role === 'admin')
  const currency = useCurrency((s) => s.label)
  return (
    <div className="space-y-3">
      <Link to="/cash" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700 print:hidden">
        <ArrowLeft className="size-4" aria-hidden /> Caisses
      </Link>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <>
          <SessionView session={q.data} owner={names.data?.get(q.data.user_id)} />
          <p className="text-xs text-slate-500">Montants en {currency}.</p>
        </>
      )}
    </div>
  )
}
