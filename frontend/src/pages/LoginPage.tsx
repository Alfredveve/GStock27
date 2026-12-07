import { type FormEvent, useState } from 'react'
import { Navigate, useLocation } from 'react-router'
import { useLogin } from '../api/queries'
import { Button, ErrorBox } from '../components/ui'
import { errorMessage } from '../lib/api'
import { isAuthenticated, isManager, useAuth } from '../stores/auth'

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

  return (
    <div className="flex min-h-full items-center justify-center p-4">
      <form
        onSubmit={submit}
        className="w-full max-w-sm space-y-4 rounded-2xl border border-slate-200 bg-white p-6 shadow-sm"
      >
        <div>
          <h1 className="text-2xl font-bold text-brand-700">GStock27</h1>
          <p className="text-sm text-slate-500">Connexion à votre espace</p>
        </div>
        {login.isError && <ErrorBox message={errorMessage(login.error)} />}
        <label className="block space-y-1">
          <span className="text-sm font-medium">Identifiant</span>
          <input
            autoComplete="username"
            required
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            className="min-h-10 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
          />
        </label>
        <label className="block space-y-1">
          <span className="text-sm font-medium">Mot de passe</span>
          <input
            type="password"
            autoComplete="current-password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            className="min-h-10 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
          />
        </label>
        <Button type="submit" loading={login.isPending} className="w-full">
          Se connecter
        </Button>
      </form>
    </div>
  )
}
