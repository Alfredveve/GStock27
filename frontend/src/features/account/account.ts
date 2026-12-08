import { passwordError } from '../admin/admin'

type Result<T> = { ok: true; value: T } | { ok: false; errors: Record<string, string> }

export const USERNAME_RE = /^[A-Za-z0-9._-]{3,50}$/
export const RESET_MESSAGE_MAX = 500

export interface RegisterForm {
  fullName: string
  username: string
  password: string
  confirm: string
}

/** Inscription : mêmes règles que le serveur (identifiant, nom ≤ 120, mot de passe 8 à 128). */
export function registerPayload(f: RegisterForm): Result<{ username: string; full_name: string; password: string }> {
  const errors: Record<string, string> = {}
  const username = f.username.trim()
  const fullName = f.fullName.trim()
  if (!fullName) errors.fullName = 'Nom requis.'
  else if ([...fullName].length > 120) errors.fullName = '120 caractères maximum.'
  if (!USERNAME_RE.test(username)) errors.username = '3 à 50 caractères : lettres, chiffres, . _ -'
  const pw = passwordError(f.password, f.confirm)
  if (pw) errors.password = pw
  if (Object.keys(errors).length) return { ok: false, errors }
  return { ok: true, value: { username, full_name: fullName, password: f.password } }
}

/** Demande de réinitialisation : identifiant requis, message facultatif (omis si vide). */
export function resetRequestPayload(username: string, message: string): Result<{ username: string; message?: string }> {
  const u = username.trim()
  const m = message.trim()
  const errors: Record<string, string> = {}
  if (!u) errors.username = 'Identifiant requis.'
  if ([...m].length > RESET_MESSAGE_MAX) errors.message = `${RESET_MESSAGE_MAX} caractères maximum.`
  if (Object.keys(errors).length) return { ok: false, errors }
  return { ok: true, value: m ? { username: u, message: m } : { username: u } }
}

/** Changement de mot de passe : actuel requis, nouveau valide et différent de l'actuel. */
export function changePasswordError(current: string, pw: string, confirm: string): string | null {
  const err = passwordError(pw, confirm)
  if (err) return err
  if (current && pw === current) return "Choisissez un mot de passe différent de l'actuel."
  return null
}
