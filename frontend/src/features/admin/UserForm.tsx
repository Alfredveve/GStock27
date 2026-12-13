import { useState } from 'react'
import { useAllDepots, useResetPassword, useSaveUser } from '../../api/queries'
import type { AdminUser, Role } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { dateTime } from '../../lib/format'
import { useAuth } from '../../stores/auth'
import { Check, Field } from '../catalog/fields'
import { generateTemporaryPassword, passwordError, ROLE_LABEL, userPayload, type UserForm as Form } from './admin'

const ROLE_HINT: Record<Role, string> = {
  admin: 'Tous les dépôts, utilisateurs et dépôts.',
  superuser: 'Gestion (achats, stock, annulations, rapports) sur ses dépôts.',
  staff: 'Ventes, caisse, clients et comptages sur ses dépôts.',
}

/** Réinitialisation par l'Admin : le mot de passe saisi est temporaire (à changer à la connexion). */
export function ResetPassword({ user, bare }: { user: AdminUser; bare?: boolean }) {
  const reset = useResetPassword(user.id)
  const [pw, setPw] = useState('')
  const [confirm, setConfirm] = useState('')
  const [shown, setShown] = useState(false)
  const [done, setDone] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const edit = (fn: (v: string) => void) => (e: { target: { value: string } }) => {
    fn(e.target.value)
    setShown(false)
    reset.reset()
  }
  if (done) {
    return (
      <div className={bare ? 'space-y-3' : 'space-y-3 border-t border-slate-200 pt-4'} role="status">
        <p className="text-sm font-medium text-emerald-800">Mot de passe temporaire enregistré (journalisé).</p>
        <p className="text-sm text-slate-600">
          Communiquez-le à {user.full_name} : il devra le remplacer à sa prochaine connexion.
        </p>
        <p className="rounded-lg bg-slate-100 px-3 py-2 text-center text-lg font-bold tracking-wider text-slate-900 select-all">
          {done}
        </p>
        <Button variant="secondary" className="w-full" onClick={() => setDone(null)}>
          Nouvelle réinitialisation
        </Button>
      </div>
    )
  }
  return (
    <form
      className={bare ? 'space-y-3' : 'space-y-3 border-t border-slate-200 pt-4'}
      onSubmit={(e) => {
        e.preventDefault()
        const err = passwordError(pw, confirm)
        setError(err)
        if (!err)
          reset.mutate(pw, {
            onSuccess: () => {
              setDone(pw)
              setPw('')
              setConfirm('')
              setShown(false)
            },
          })
      }}
    >
      {!bare && <p className="text-sm font-medium">Réinitialiser le mot de passe</p>}
      <p className="text-xs text-slate-500">
        Mot de passe temporaire : l'utilisateur devra en choisir un nouveau à sa connexion.
      </p>
      <div className="grid gap-3 sm:grid-cols-2">
        <Field label="Temporaire" type={shown ? 'text' : 'password'} autoComplete="new-password" value={pw} onChange={edit(setPw)} error={error ?? undefined} />
        <Field label="Confirmation" type={shown ? 'text' : 'password'} autoComplete="new-password" value={confirm} onChange={edit(setConfirm)} />
      </div>
      <Button
        variant="ghost"
        className="w-full"
        onClick={() => {
          const g = generateTemporaryPassword()
          setPw(g)
          setConfirm(g)
          setShown(true)
          setError(null)
          reset.reset()
        }}
      >
        Générer un mot de passe
      </Button>
      {reset.isError && <ErrorBox message={errorMessage(reset.error)} />}
      <Button type="submit" variant={bare ? 'primary' : 'secondary'} className="w-full" loading={reset.isPending}>
        Réinitialiser
      </Button>
    </form>
  )
}

/** `approve` : activation d'une inscription en attente (rôle et dépôts choisis ici). */
export function UserForm({ user, approve, onDone }: { user?: AdminUser; approve?: boolean; onDone: () => void }) {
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
    isActive: approve || (user?.is_active ?? true),
    depotIds: user?.depot_ids ?? [],
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => {
    setF((x) => ({ ...x, ...patch }))
    save.reset()
  }
  const r = userPayload(f, user)
  const unchanged = !!user && r.ok && Object.keys(r.value).length === 0
  const pending = !!user?.pending_approval

  return (
    <div className="space-y-4">
      <form
        className="space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (!r.ok) return setErrors(r.errors)
          setErrors({})
          if (unchanged && !approve) return onDone()
          save.mutate(r.value, { onSuccess: onDone })
        }}
      >
        {user ? (
          <>
            <p className="text-sm text-slate-600">
              Identifiant : <strong>{user.username}</strong>
            </p>
            {pending && (
              <p className="rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-900">
                Inscription du {dateTime(user.created_at)}. Vérifiez l'identité de la personne, choisissez son rôle et
                ses dépôts, puis activez le compte.
              </p>
            )}
          </>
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
        {user && !approve && (
          <Check
            label={pending ? 'Activer le compte' : 'Compte actif'}
            checked={f.isActive}
            disabled={self}
            onChange={(v) => set({ isActive: v })}
            hint={self ? 'Vous ne pouvez pas désactiver votre propre compte.' : 'Un compte inactif ne peut plus se connecter.'}
          />
        )}
        {self && <p className="text-xs text-slate-500">Votre rôle Admin et votre activation ne sont pas modifiables ici.</p>}
        {save.isError && <ErrorBox message={errorMessage(save.error)} />}
        <FormActions>
          <Button type="submit" loading={save.isPending} disabled={unchanged && !approve} className="min-h-12 sm:min-h-10">
            {approve ? 'Activer le compte' : user ? 'Enregistrer' : "Créer l'utilisateur"}
          </Button>
        </FormActions>
      </form>
      {user && !self && !pending && <ResetPassword user={user} />}
    </div>
  )
}
