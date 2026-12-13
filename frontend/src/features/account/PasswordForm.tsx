import { useState } from 'react'
import { useChangePassword } from '../../api/queries'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field } from '../catalog/fields'
import { changePasswordError } from './account'

/** Changement de son mot de passe ; `temporary` : libellés du remplacement obligatoire. */
export function PasswordForm({ temporary, onDone }: { temporary?: boolean; onDone?: () => void }) {
  const change = useChangePassword()
  const [current, setCurrent] = useState('')
  const [pw, setPw] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState<string | null>(null)
  const edit = (fn: (v: string) => void) => (e: { target: { value: string } }) => {
    fn(e.target.value)
    change.reset()
  }
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        const err = changePasswordError(current, pw, confirm)
        setError(err)
        if (err || !current) return
        change.mutate(
          { current_password: current, new_password: pw },
          {
            onSuccess: () => {
              setCurrent('')
              setPw('')
              setConfirm('')
              onDone?.()
            },
          },
        )
      }}
    >
      <Field
        label={temporary ? 'Mot de passe temporaire' : 'Mot de passe actuel'}
        type="password"
        autoComplete="current-password"
        value={current}
        onChange={edit(setCurrent)}
      />
      <Field
        label="Nouveau mot de passe"
        type="password"
        autoComplete="new-password"
        value={pw}
        onChange={edit(setPw)}
        error={error ?? undefined}
      />
      <Field label="Confirmation" type="password" autoComplete="new-password" value={confirm} onChange={edit(setConfirm)} />
      {change.isError && <ErrorBox message={errorMessage(change.error)} />}
      {change.isSuccess && !temporary && <p className="text-sm text-emerald-700">Mot de passe modifié.</p>}
      <FormActions>
        <Button type="submit" loading={change.isPending} disabled={!current || !pw} className="min-h-12 sm:min-h-10">
          {temporary ? 'Enregistrer mon mot de passe' : 'Changer le mot de passe'}
        </Button>
      </FormActions>
    </form>
  )
}
