import { type FormEvent, useState } from 'react'
import { Link, Navigate, useLocation } from 'react-router'
import { useLogin } from '../api/queries'
import { AuthField, AuthHeading, AuthShell } from '../components/AuthShell'
import { Button, ErrorBox } from '../components/ui'
import { ApiError, errorMessage } from '../lib/api'
import { isAuthenticated, isManager, useAuth } from '../stores/auth'

const link = 'font-semibold text-brand-700 underline-offset-2 hover:underline'

export function LoginPage() {
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const login = useLogin()
  const ok = useAuth(isAuthenticated)
  const user = useAuth((s) => s.user)
  const from = (useLocation().state as { from?: string } | null)?.from

  if (ok) return <Navigate to={from ?? (isManager(user) ? '/' : '/pos')} replace />

  const submit = (e: FormEvent) => {
    e.preventDefault()
    login.mutate({ username: username.trim(), password })
  }
  const pending = login.error instanceof ApiError && login.error.code === 'ACCOUNT_PENDING'

  return (
    <AuthShell>
      <form onSubmit={submit} className="space-y-5">
        <AuthHeading title="Connexion">Saisissez votre identifiant et votre mot de passe.</AuthHeading>
        {pending ? (
          <div role="alert" className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2.5 text-sm text-amber-900">
            Votre compte attend son activation par un administrateur. Réessayez une fois qu'il vous l'a confirmée.
          </div>
        ) : (
          login.isError && <ErrorBox message={errorMessage(login.error)} />
        )}
        <AuthField
          label="Identifiant"
          autoComplete="username"
          required
          value={username}
          onChange={(e) => setUsername(e.target.value)}
        />
        <div className="space-y-1.5">
          <AuthField
            label="Mot de passe"
            type="password"
            autoComplete="current-password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
          <p className="text-right text-sm">
            <Link to="/forgot-password" state={{ username: username.trim() }} className={link}>
              Mot de passe oublié ?
            </Link>
          </p>
        </div>
        <Button type="submit" loading={login.isPending} className="min-h-11 w-full">
          Se connecter
        </Button>
        <p className="border-t border-slate-200 pt-5 text-center text-sm text-slate-600">
          Nouveau dans l'équipe ?{' '}
          <Link to="/register" className={link}>
            Créer un compte
          </Link>
        </p>
      </form>
    </AuthShell>
  )
}
