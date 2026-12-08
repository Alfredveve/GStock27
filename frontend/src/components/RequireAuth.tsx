import { Navigate, Outlet, useLocation } from 'react-router'
import { PasswordForm } from '../features/account/PasswordForm'
import { isAuthenticated, useAuth } from '../stores/auth'
import { AuthHeading, AuthShell } from './AuthShell'
import { Button } from './ui'

/** Mot de passe temporaire : rien d'autre n'est accessible (l'API refuse aussi, 403). */
function TemporaryPassword() {
  const logout = useAuth((s) => s.logout)
  const name = useAuth((s) => s.user?.full_name)
  return (
    <AuthShell>
      <div className="space-y-5">
        <AuthHeading title="Choisissez votre mot de passe">
          {name ? `${name}, votre` : 'Votre'} administrateur vous a donné un mot de passe temporaire. Remplacez-le par
          un mot de passe personnel pour continuer.
        </AuthHeading>
        <PasswordForm temporary />
        <Button variant="ghost" className="w-full" onClick={logout}>
          Se déconnecter
        </Button>
      </div>
    </AuthShell>
  )
}

export function RequireAuth() {
  const ok = useAuth(isAuthenticated)
  const mustChange = useAuth((s) => !!s.user?.must_change_password)
  const location = useLocation()
  if (!ok) return <Navigate to="/login" replace state={{ from: location.pathname }} />
  if (mustChange) return <TemporaryPassword />
  return <Outlet />
}
