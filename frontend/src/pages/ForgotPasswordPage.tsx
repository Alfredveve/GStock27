import { type FormEvent, useState } from 'react'
import { Link, useLocation } from 'react-router'
import { useRequestPasswordReset } from '../api/queries'
import { AuthField, AuthHeading, AuthNotice, AuthShell } from '../components/AuthShell'
import { Button, ErrorBox } from '../components/ui'
import { RESET_MESSAGE_MAX, resetRequestPayload } from '../features/account/account'
import { errorMessage } from '../lib/api'

const link = 'font-semibold text-brand-700 underline-offset-2 hover:underline'

export function ForgotPasswordPage() {
  const initial = (useLocation().state as { username?: string } | null)?.username ?? ''
  const request = useRequestPasswordReset()
  const [username, setUsername] = useState(initial)
  const [message, setMessage] = useState('')
  const [errors, setErrors] = useState<Record<string, string>>({})

  const submit = (e: FormEvent) => {
    e.preventDefault()
    const r = resetRequestPayload(username, message)
    if (!r.ok) return setErrors(r.errors)
    setErrors({})
    request.mutate(r.value)
  }

  if (request.isSuccess) {
    return (
      <AuthShell>
        <div className="space-y-5">
          <AuthHeading title="Demande transmise" />
          <AuthNotice title="Votre administrateur a été prévenu">
            <p>Si ce compte existe et est actif, la demande apparaît dans son écran d'administration.</p>
            <p>
              Il vous communiquera un mot de passe temporaire. À la connexion, vous devrez le remplacer par un mot de
              passe personnel.
            </p>
          </AuthNotice>
          <Link to="/login" className={link}>
            Retour à la connexion
          </Link>
        </div>
      </AuthShell>
    )
  }

  return (
    <AuthShell>
      <form onSubmit={submit} className="space-y-5" noValidate>
        <AuthHeading title="Mot de passe oublié">
          Votre administrateur reçoit la demande et vous donne un mot de passe temporaire.
        </AuthHeading>
        {request.isError && <ErrorBox message={errorMessage(request.error)} />}
        <AuthField
          label="Identifiant"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          error={errors.username}
        />
        <label className="block space-y-1.5">
          <span className="text-sm font-semibold text-slate-700">
            Message pour l'administrateur <span className="font-normal text-slate-500">(facultatif)</span>
          </span>
          <textarea
            rows={3}
            maxLength={RESET_MESSAGE_MAX}
            value={message}
            onChange={(e) => setMessage(e.target.value)}
            placeholder="Par exemple : caisse du dépôt principal, joignable au 07…"
            className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-[0.9375rem] shadow-xs outline-brand-500 hover:border-slate-400"
          />
          {errors.message && <span className="block text-xs text-red-600">{errors.message}</span>}
        </label>
        <Button type="submit" loading={request.isPending} className="min-h-11 w-full">
          Envoyer la demande
        </Button>
        <p className="border-t border-slate-200 pt-5 text-center text-sm">
          <Link to="/login" className={link}>
            Retour à la connexion
          </Link>
        </p>
      </form>
    </AuthShell>
  )
}
