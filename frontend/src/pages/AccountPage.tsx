import { useState } from 'react'
import { useChangePassword } from '../api/queries'
import { Button, Card, ErrorBox } from '../components/ui'
import { passwordError, ROLE_LABEL } from '../features/admin/admin'
import { Field } from '../features/catalog/fields'
import { errorMessage } from '../lib/api'
import { useAuth } from '../stores/auth'

export function AccountPage() {
  const user = useAuth((s) => s.user)
  const change = useChangePassword()
  const [current, setCurrent] = useState('')
  const [pw, setPw] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState<string | null>(null)
  if (!user) return null
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Mon compte</h1>
      <Card>
        <p className="font-medium">{user.full_name}</p>
        <p className="text-sm text-slate-500">
          {user.username} · {ROLE_LABEL[user.role]}
        </p>
      </Card>
      <Card title="Changer mon mot de passe">
        <form
          className="space-y-3"
          onSubmit={(e) => {
            e.preventDefault()
            const err = passwordError(pw, confirm)
            setError(err)
            if (err || !current) return
            change.mutate(
              { current_password: current, new_password: pw },
              { onSuccess: () => { setCurrent(''); setPw(''); setConfirm('') } },
            )
          }}
        >
          <Field label="Mot de passe actuel" type="password" autoComplete="current-password" value={current} onChange={(e) => { setCurrent(e.target.value); change.reset() }} />
          <Field label="Nouveau mot de passe" type="password" autoComplete="new-password" value={pw} onChange={(e) => { setPw(e.target.value); change.reset() }} error={error ?? undefined} />
          <Field label="Confirmation" type="password" autoComplete="new-password" value={confirm} onChange={(e) => { setConfirm(e.target.value); change.reset() }} />
          {change.isError && <ErrorBox message={errorMessage(change.error)} />}
          {change.isSuccess && <p className="text-sm text-emerald-700">Mot de passe modifié.</p>}
          <Button type="submit" loading={change.isPending} disabled={!current || !pw} className="min-h-12 w-full">
            Changer le mot de passe
          </Button>
        </form>
      </Card>
    </div>
  )
}
