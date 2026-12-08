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

  const field =
    'min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 text-[0.9375rem] shadow-xs outline-brand-500 transition-colors hover:border-slate-400'

  return (
    <div className="grid min-h-full lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
      <aside className="relative hidden overflow-hidden bg-brand-950 p-12 text-white lg:flex lg:flex-col">
        <span className="inline-flex items-center gap-2 text-xl font-extrabold tracking-tight">
          <svg viewBox="0 0 24 24" className="size-7" aria-hidden>
            <rect x="2" y="12" width="20" height="10" rx="2.5" fill="currentColor" opacity="0.28" />
            <path
              d="M10 2h4v4.2c1.8.9 3 2.7 3 4.8v9.5a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 7 20.5V11c0-2.1 1.2-3.9 3-4.8V2Z"
              fill="currentColor"
            />
          </svg>
          GStock27
        </span>
        <div className="mt-auto max-w-md">
          <p className="text-4xl leading-tight font-extrabold tracking-tight text-balance">
            Ventes, stock et caisse de vos dépôts de boissons.
          </p>
          <p className="mt-4 text-brand-200">
            Cartons, casiers et bouteilles consignées suivis en temps réel, dépôt par dépôt.
          </p>
        </div>
        {/* Rangées de casiers en filigrane. */}
        <svg
          className="pointer-events-none absolute -top-10 -right-24 h-[34rem] text-white/[0.035]"
          viewBox="0 0 200 200"
          aria-hidden
        >
          {Array.from({ length: 5 }, (_, r) =>
            Array.from({ length: 5 }, (_, c) => (
              <circle key={`${r}-${c}`} cx={20 + c * 40} cy={20 + r * 40} r="15" fill="none" stroke="currentColor" strokeWidth="5" />
            )),
          )}
        </svg>
      </aside>
      <main className="flex items-center justify-center p-6">
        <form onSubmit={submit} className="w-full max-w-sm space-y-5">
          <div className="space-y-1">
            <span className="mb-6 inline-flex items-center gap-2 text-lg font-extrabold tracking-tight text-brand-800 lg:hidden">
              GStock27
            </span>
            <h1 className="text-2xl font-extrabold">Connexion</h1>
            <p className="text-sm text-slate-500">Saisissez l'identifiant et le mot de passe fournis par votre administrateur.</p>
          </div>
          {login.isError && <ErrorBox message={errorMessage(login.error)} />}
          <label className="block space-y-1.5">
            <span className="text-sm font-semibold text-slate-700">Identifiant</span>
            <input
              autoComplete="username"
              required
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              className={field}
            />
          </label>
          <label className="block space-y-1.5">
            <span className="text-sm font-semibold text-slate-700">Mot de passe</span>
            <input
              type="password"
              autoComplete="current-password"
              required
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className={field}
            />
          </label>
          <Button type="submit" loading={login.isPending} className="min-h-11 w-full">
            Se connecter
          </Button>
        </form>
      </main>
    </div>
  )
}
