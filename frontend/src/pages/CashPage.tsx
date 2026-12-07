import { ChevronRight, ShoppingCart } from 'lucide-react'
import { Link } from 'react-router'
import { useCashSession, useOpenSessions, useUserNames } from '../api/queries'
import { Card, ErrorBox, Spinner } from '../components/ui'
import { SessionView } from '../features/cash/SessionView'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

/** Sessions ouvertes du dépôt (supervision Admin/Superuser). */
function DepotSessions({ excludeId }: { excludeId?: string }) {
  const depotId = useAuth((s) => s.depotId)
  const user = useAuth((s) => s.user)
  const sessions = useOpenSessions(depotId, true)
  const names = useUserNames(user?.role === 'admin')
  const others = (sessions.data ?? []).filter((s) => s.id !== excludeId)
  if (sessions.isPending) return null
  return (
    <Card title="Autres caisses ouvertes du dépôt">
      {others.length === 0 ? (
        <p className="text-sm text-slate-500">Aucune.</p>
      ) : (
        <ul className="divide-y divide-slate-100">
          {others.map((s) => (
            <li key={s.id}>
              <Link to={`/cash/${s.id}`} className="flex items-center justify-between gap-2 py-2 text-sm hover:text-brand-700">
                <span>
                  {names.data?.get(s.user_id) ?? 'Vendeur'}{' '}
                  <span className="text-xs text-slate-500">
                    depuis {new Date(s.opened_at).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' })}
                  </span>
                </span>
                <span className="flex items-center gap-1 text-slate-500">
                  fonds {formatMoney(s.opening_float)}
                  <ChevronRight className="size-4" aria-hidden />
                </span>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </Card>
  )
}

export function CashPage() {
  const user = useAuth((s) => s.user)
  const session = useCashSession()
  if (session.isPending) return <Spinner />
  if (session.isError) return <ErrorBox message={errorMessage(session.error)} />
  return (
    <div className="space-y-4">
      {session.data ? (
        <SessionView session={session.data} />
      ) : (
        <Card>
          <div className="flex flex-col items-center gap-2 py-8 text-center">
            <p className="font-medium">Aucune caisse ouverte</p>
            <Link to="/pos" className="inline-flex items-center gap-2 text-sm text-brand-700 hover:underline">
              <ShoppingCart className="size-4" aria-hidden /> Ouvrir la caisse depuis le point de vente
            </Link>
          </div>
        </Card>
      )}
      {isManager(user) && <DepotSessions excludeId={session.data?.id} />}
    </div>
  )
}
