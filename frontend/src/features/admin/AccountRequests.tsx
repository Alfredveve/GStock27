import { KeyRound, UserPlus } from 'lucide-react'
import { useState } from 'react'
import { useDismissResetRequest, useRejectRegistration, useResetRequests } from '../../api/queries'
import type { AdminUser, PasswordResetRequest } from '../../api/types'
import { Sheet } from '../../components/Sheet'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { dateTime } from '../../lib/format'
import { ResetPassword, UserForm } from './UserForm'

const panel = 'rounded-xl border border-amber-200 bg-amber-50/60'
const item = 'flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3'

/** Refus en deux temps : le compte en attente est supprimé. */
function RejectButton({ user }: { user: AdminUser }) {
  const reject = useRejectRegistration()
  const [confirm, setConfirm] = useState(false)
  if (reject.isError) return <ErrorBox message={errorMessage(reject.error)} />
  return confirm ? (
    <span className="flex gap-2">
      <Button variant="secondary" onClick={() => setConfirm(false)}>
        Garder
      </Button>
      <Button
        className="bg-red-600 enabled:hover:bg-red-700"
        loading={reject.isPending}
        onClick={() => reject.mutate(user.id)}
      >
        Confirmer le refus
      </Button>
    </span>
  ) : (
    <Button variant="ghost" onClick={() => setConfirm(true)}>
      Refuser
    </Button>
  )
}

function DismissButton({ request }: { request: PasswordResetRequest }) {
  const dismiss = useDismissResetRequest()
  if (dismiss.isError) return <ErrorBox message={errorMessage(dismiss.error)} />
  return (
    <Button variant="ghost" loading={dismiss.isPending} onClick={() => dismiss.mutate(request.id)}>
      Ignorer
    </Button>
  )
}

/** Inscriptions en attente et demandes de mot de passe, au-dessus de la liste des utilisateurs. */
export function AccountRequests({ users }: { users: AdminUser[] }) {
  const requests = useResetRequests()
  const pending = users.filter((u) => u.pending_approval)
  const [approve, setApprove] = useState<AdminUser | null>(null)
  const [reset, setReset] = useState<AdminUser | null>(null)
  const open = requests.data ?? []

  // Les fenêtres restent montées quand la liste se vide (confirmation du mot de passe temporaire).
  return (
    <div className="space-y-3 empty:hidden">
      {pending.length > 0 && (
        <section className={panel} aria-labelledby="pending-title">
          <h2 id="pending-title" className="flex items-center gap-2 px-4 pt-3 text-sm font-bold text-amber-950">
            <UserPlus className="size-4" aria-hidden /> Inscriptions à valider ({pending.length})
          </h2>
          <ul className="divide-y divide-amber-200/70">
            {pending.map((u) => (
              <li key={u.id} className={item}>
                <div className="min-w-0 flex-1">
                  <p className="font-medium">{u.full_name}</p>
                  <p className="text-xs text-slate-600">
                    {u.username}, inscrit le {dateTime(u.created_at)}
                  </p>
                </div>
                <RejectButton user={u} />
                <Button onClick={() => setApprove(u)}>Activer</Button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {open.length > 0 && (
        <section className={panel} aria-labelledby="reset-title">
          <h2 id="reset-title" className="flex items-center gap-2 px-4 pt-3 text-sm font-bold text-amber-950">
            <KeyRound className="size-4" aria-hidden /> Mots de passe oubliés ({open.length})
          </h2>
          <ul className="divide-y divide-amber-200/70">
            {open.map((r) => {
              const u = users.find((x) => x.id === r.user_id)
              return (
                <li key={r.id} className={item}>
                  <div className="min-w-0 flex-1">
                    <p className="font-medium">{r.full_name}</p>
                    <p className="text-xs text-slate-600">
                      {r.username}, demandé le {dateTime(r.created_at)}
                    </p>
                    {r.message && <p className="mt-1 text-sm text-slate-700">« {r.message} »</p>}
                  </div>
                  <DismissButton request={r} />
                  <Button disabled={!u} onClick={() => u && setReset(u)}>
                    Réinitialiser
                  </Button>
                </li>
              )
            })}
          </ul>
        </section>
      )}
      <Sheet open={approve !== null} onOpenChange={(o) => !o && setApprove(null)} title="Activer l'inscription">
        {approve && <UserForm user={approve} approve onDone={() => setApprove(null)} />}
      </Sheet>
      <Sheet
        open={reset !== null}
        onOpenChange={(o) => !o && setReset(null)}
        title={reset ? `Mot de passe de ${reset.full_name}` : 'Mot de passe'}
      >
        {reset && <ResetPassword user={reset} bare />}
      </Sheet>
    </div>
  )
}
