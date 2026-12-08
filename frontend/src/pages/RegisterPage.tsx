import { type FormEvent, useState } from 'react'
import { Link } from 'react-router'
import { useRegister } from '../api/queries'
import { AuthField, AuthHeading, AuthNotice, AuthShell } from '../components/AuthShell'
import { Button, ErrorBox } from '../components/ui'
import { registerPayload, type RegisterForm } from '../features/account/account'
import { errorMessage } from '../lib/api'

const link = 'font-semibold text-brand-700 underline-offset-2 hover:underline'

export function RegisterPage() {
  const register = useRegister()
  const [f, setF] = useState<RegisterForm>({ fullName: '', username: '', password: '', confirm: '' })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<RegisterForm>) => {
    setF((x) => ({ ...x, ...patch }))
    register.reset()
  }

  const submit = (e: FormEvent) => {
    e.preventDefault()
    const r = registerPayload(f)
    if (!r.ok) return setErrors(r.errors)
    setErrors({})
    register.mutate(r.value)
  }

  if (register.isSuccess) {
    return (
      <AuthShell>
        <div className="space-y-5">
          <AuthHeading title="Demande envoyée" />
          <AuthNotice title={`Compte « ${register.data.username} » en attente d'activation`}>
            <p>Un administrateur doit l'activer et vous attribuer vos dépôts. Prévenez-le de votre inscription.</p>
            <p>Vous pourrez ensuite vous connecter avec le mot de passe que vous venez de choisir.</p>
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
        <AuthHeading title="Créer un compte">
          Votre compte sera utilisable après activation par un administrateur.
        </AuthHeading>
        {register.isError && <ErrorBox message={errorMessage(register.error)} />}
        <AuthField
          label="Nom complet"
          autoComplete="name"
          maxLength={120}
          value={f.fullName}
          onChange={(e) => set({ fullName: e.target.value })}
          error={errors.fullName}
        />
        <AuthField
          label="Identifiant"
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          value={f.username}
          onChange={(e) => set({ username: e.target.value })}
          error={errors.username}
          hint="3 à 50 caractères : lettres, chiffres, point, tiret."
        />
        <AuthField
          label="Mot de passe"
          type="password"
          autoComplete="new-password"
          value={f.password}
          onChange={(e) => set({ password: e.target.value })}
          error={errors.password}
          hint="8 caractères minimum."
        />
        <AuthField
          label="Confirmation du mot de passe"
          type="password"
          autoComplete="new-password"
          value={f.confirm}
          onChange={(e) => set({ confirm: e.target.value })}
        />
        <Button type="submit" loading={register.isPending} className="min-h-11 w-full">
          Envoyer la demande
        </Button>
        <p className="border-t border-slate-200 pt-5 text-center text-sm text-slate-600">
          Déjà un compte ?{' '}
          <Link to="/login" className={link}>
            Se connecter
          </Link>
        </p>
      </form>
    </AuthShell>
  )
}
