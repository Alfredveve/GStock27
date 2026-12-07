import { useState } from 'react'
import { useAllDepots, useResetPassword, useSaveUser } from '../../api/queries'
import type { AdminUser, Role } from '../../api/types'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { useAuth } from '../../stores/auth'
import { Check, Field } from '../catalog/fields'
import { passwordError, ROLE_LABEL, userPayload, type UserForm as Form } from './admin'

const ROLE_HINT: Record<Role, string> = {
  admin: 'Tous les dépôts, utilisateurs et dépôts.',
  superuser: 'Gestion (achats, stock, annulations, rapports) sur ses dépôts.',
  staff: 'Ventes, caisse, clients et comptages sur ses dépôts.',
}

function ResetPassword({ user }: { user: AdminUser }) {
  const reset = useResetPassword(user.id)
  const [pw, setPw] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState<string | null>(null)
  return (
    <form
      className="space-y-3 border-t border-slate-200 pt-4"
      onSubmit={(e) => {
        e.preventDefault()
        const err = passwordError(pw, confirm)
        setError(err)
        if (!err) reset.mutate(pw, { onSuccess: () => { setPw(''); setConfirm('') } })
      }}
    >
      <p className="text-sm font-medium">Réinitialiser le mot de passe</p>
      <div className="grid gap-3 sm:grid-cols-2">
        <Field label="Nouveau" type="password" autoComplete="new-password" value={pw} onChange={(e) => { setPw(e.target.value); reset.reset() }} error={error ?? undefined} />
        <Field label="Confirmation" type="password" autoComplete="new-password" value={confirm} onChange={(e) => { setConfirm(e.target.value); reset.reset() }} />
      </div>
      {reset.isError && <ErrorBox message={errorMessage(reset.error)} />}
      {reset.isSuccess && <p className="text-sm text-emerald-700">Mot de passe réinitialisé (journalisé). Communiquez-le à l'utilisateur.</p>}
      <Button type="submit" variant="secondary" className="w-full" loading={reset.isPending}>
        Réinitialiser
      </Button>
    </form>
  )
}

export function UserForm({ user, onDone }: { user?: AdminUser; onDone: () => void }) {
  const me = useAuth((s) => s.user)
  const self = !!user && user.id === me?.id
  const depots = useAllDepots()
  const save = useSaveUser(user?.id)
  const [f, setF] = useState<Form>({
    username: user?.username ?? '',
    fullName: user?.full_name ?? '',
    password: '',
    confirm: '',
    role: user?.role ?? 'staff',
    isActive: user?.is_active ?? true,
    depotIds: user?.depot_ids ?? [],
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => {
    setF((x) => ({ ...x, ...patch }))
    save.reset()
  }
  const r = userPayload(f, user)
  const unchanged = !!user && r.ok && Object.keys(r.value).length === 0

  return (
    <div className="space-y-4">
      <form
        className="space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (!r.ok) return setErrors(r.errors)
          setErrors({})
          if (unchanged) return onDone()
          save.mutate(r.value, { onSuccess: onDone })
        }}
      >
        {user ? (
          <p className="text-sm text-slate-600">
            Identifiant : <strong>{user.username}</strong>
          </p>
        ) : (
          <Field label="Identifiant" autoComplete="off" value={f.username} onChange={(e) => set({ username: e.target.value })} error={errors.username} />
        )}
        <Field label="Nom complet" value={f.fullName} maxLength={120} onChange={(e) => set({ fullName: e.target.value })} error={errors.fullName} />
        {!user && (
          <div className="grid gap-3 sm:grid-cols-2">
            <Field label="Mot de passe" type="password" autoComplete="new-password" value={f.password} onChange={(e) => set({ password: e.target.value })} error={errors.password} />
            <Field label="Confirmation" type="password" autoComplete="new-password" value={f.confirm} onChange={(e) => set({ confirm: e.target.value })} />
          </div>
        )}
        <label className="block text-sm font-medium">
          Rôle
          <select
            value={f.role}
            disabled={self}
            onChange={(e) => set({ role: e.target.value as Role })}
            className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 disabled:bg-slate-50"
          >
            {(Object.keys(ROLE_LABEL) as Role[]).map((r) => (
              <option key={r} value={r}>
                {ROLE_LABEL[r]}
              </option>
            ))}
          </select>
          <span className="mt-1 block text-xs font-normal text-slate-500">{ROLE_HINT[f.role]}</span>
        </label>
        {f.role !== 'admin' && (
          <fieldset>
            <legend className="text-sm font-medium">Dépôts autorisés</legend>
            <div className="mt-1 grid gap-1 sm:grid-cols-2">
              {(depots.data ?? []).map((d) => (
                <Check
                  key={d.id}
                  label={`${d.code} — ${d.name}${d.is_active ? '' : ' (inactif)'}`}
                  checked={f.depotIds.includes(d.id)}
                  onChange={(v) => set({ depotIds: v ? [...f.depotIds, d.id] : f.depotIds.filter((x) => x !== d.id) })}
                />
              ))}
            </div>
            {errors.depots && <p className="text-xs text-red-600">{errors.depots}</p>}
          </fieldset>
        )}
        {user && (
          <Check
            label="Compte actif"
            checked={f.isActive}
            disabled={self}
            onChange={(v) => set({ isActive: v })}
            hint={self ? 'Vous ne pouvez pas désactiver votre propre compte.' : 'Un compte inactif ne peut plus se connecter.'}
          />
        )}
        {self && <p className="text-xs text-slate-500">Votre rôle Admin et votre activation ne sont pas modifiables ici.</p>}
        {save.isError && <ErrorBox message={errorMessage(save.error)} />}
        <Button type="submit" loading={save.isPending} disabled={unchanged} className="min-h-12 w-full">
          {user ? 'Enregistrer' : "Créer l'utilisateur"}
        </Button>
      </form>
      {user && !self && <ResetPassword user={user} />}
    </div>
  )
}
