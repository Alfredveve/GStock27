import type { AdminUser, DepotDetail, Role } from '../../api/types'

export const ROLE_LABEL: Record<Role, string> = { admin: 'Admin', superuser: 'Superuser', staff: 'Vendeur' }
export const PASSWORD_MIN = 8
export const PASSWORD_MAX = 128

type Result = { ok: true; value: Record<string, unknown> } | { ok: false; errors: Record<string, string> }

/** Mot de passe : longueur minimale du serveur et confirmation identique. */
export function passwordError(pw: string, confirm: string): string | null {
  if ([...pw].length < PASSWORD_MIN) return `${PASSWORD_MIN} caractères minimum.`
  if ([...pw].length > PASSWORD_MAX) return `${PASSWORD_MAX} caractères maximum.`
  if (pw !== confirm) return 'Les deux saisies diffèrent.'
  return null
}

export interface UserForm {
  username: string
  fullName: string
  password: string
  confirm: string
  role: Role
  isActive: boolean
  depotIds: string[]
}

const sameSet = (a: string[], b: string[]) => a.length === b.length && a.every((x) => b.includes(x))

/** Création complète, ou correctif minimal (seuls les champs changés). Admin = tous les dépôts. */
export function userPayload(f: UserForm, orig?: AdminUser): Result {
  const errors: Record<string, string> = {}
  const username = f.username.trim()
  const fullName = f.fullName.trim()
  if (!orig && !/^[A-Za-z0-9._-]{3,50}$/.test(username)) errors.username = '3 à 50 caractères : lettres, chiffres, . _ -'
  if (!fullName) errors.fullName = 'Nom requis.'
  else if ([...fullName].length > 120) errors.fullName = '120 caractères maximum.'
  if (!orig) {
    const pw = passwordError(f.password, f.confirm)
    if (pw) errors.password = pw
  }
  if (f.role !== 'admin' && f.depotIds.length === 0) errors.depots = 'Au moins un dépôt.'
  if (Object.keys(errors).length) return { ok: false, errors }
  const depots = f.role === 'admin' ? [] : [...f.depotIds].sort()
  if (!orig) {
    return { ok: true, value: { username, full_name: fullName, password: f.password, role: f.role, depot_ids: depots } }
  }
  const out: Record<string, unknown> = {}
  if (fullName !== orig.full_name) out.full_name = fullName
  if (f.role !== orig.role) out.role = f.role
  if (f.isActive !== orig.is_active) out.is_active = f.isActive
  if (f.role !== 'admin' && (f.role !== orig.role || !sameSet(depots, orig.depot_ids))) out.depot_ids = depots
  return { ok: true, value: out }
}

export interface DepotForm {
  code: string
  name: string
  kind: 'depot' | 'magasin'
  address: string
  phone: string
  isActive: boolean
}

/** Création, ou correctif minimal ; adresse/téléphone vidés = `''` (effacement côté serveur). */
export function depotPayload(f: DepotForm, orig?: DepotDetail): Result {
  const errors: Record<string, string> = {}
  const code = f.code.trim()
  const name = f.name.trim()
  if (!code) errors.code = 'Code requis.'
  if (!name) errors.name = 'Nom requis.'
  if (Object.keys(errors).length) return { ok: false, errors }
  const address = f.address.trim()
  const phone = f.phone.trim()
  if (!orig) {
    return {
      ok: true,
      value: { code, name, kind: f.kind, ...(address ? { address } : {}), ...(phone ? { phone } : {}) },
    }
  }
  const out: Record<string, unknown> = {}
  if (code !== orig.code) out.code = code
  if (name !== orig.name) out.name = name
  if (f.kind !== orig.kind) out.kind = f.kind
  if (address !== (orig.address ?? '')) out.address = address
  if (phone !== (orig.phone ?? '')) out.phone = phone
  if (f.isActive !== orig.is_active) out.is_active = f.isActive
  return { ok: true, value: out }
}

/** Sans caractères ambigus (0/O, 1/l/I) : se dicte et se recopie sans erreur. */
const TEMP_ALPHABET = 'abcdefghjkmnpqrstuvwxyzABCDEFGHJKMNPQRSTUVWXYZ23456789'

/** Mot de passe temporaire aléatoire (crypto), à communiquer à l'utilisateur. */
export function generateTemporaryPassword(length = 10): string {
  const bytes = new Uint32Array(length)
  crypto.getRandomValues(bytes)
  return Array.from(bytes, (b) => TEMP_ALPHABET[b % TEMP_ALPHABET.length]).join('')
}
