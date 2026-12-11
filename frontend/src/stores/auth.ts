import { create } from 'zustand'
import { type StateStorage, createJSONStorage, persist } from 'zustand/middleware'
import type { Me } from '../api/types'
import { getDevice, setCashierDevice } from '../features/offline/device'

const KEY = 'gstock27-auth'

/**
 * Poste de caisse déclaré : session en localStorage (survit au redémarrage jusqu'à
 * l'expiration du jeton) ; autres appareils : sessionStorage (disparaît avec l'onglet).
 * Choix relu à chaque accès : déclarer/retirer le poste prend effet immédiatement.
 */
const sessionStore = (): Storage => (getDevice().isCashier ? localStorage : sessionStorage)
const deviceStorage: StateStorage = {
  getItem: (name) => sessionStore().getItem(name),
  setItem: (name, value) => sessionStore().setItem(name, value),
  removeItem: (name) => sessionStore().removeItem(name),
}

interface AuthState {
  token: string | null
  /** Expiration du jeton (ms epoch). */
  expiresAt: number | null
  user: Me | null
  /** Dépôt de travail courant. */
  depotId: string | null
  login: (token: string, expiresIn: number, user: Me) => void
  setUser: (user: Me) => void
  setDepot: (depotId: string) => void
  logout: () => void
}

export const useAuth = create<AuthState>()(
  persist(
    (set) => ({
      token: null,
      expiresAt: null,
      user: null,
      depotId: null,
      login: (token, expiresIn, user) =>
        set((s) => ({
          token,
          expiresAt: Date.now() + expiresIn * 1000,
          user,
          // Conserve le dépôt choisi s'il reste autorisé.
          depotId:
            s.depotId && (user.depot_ids.length === 0 || user.depot_ids.includes(s.depotId))
              ? s.depotId
              : (user.depot_ids[0] ?? null),
        })),
      setUser: (user) => set({ user }),
      setDepot: (depotId) => set({ depotId }),
      logout: () => set({ token: null, expiresAt: null, user: null }),
    }),
    {
      name: KEY,
      storage: createJSONStorage(() => deviceStorage),
    },
  ),
)

export function isAuthenticated(s: Pick<AuthState, 'token' | 'expiresAt'>): boolean {
  return !!s.token && !!s.expiresAt && s.expiresAt > Date.now()
}

export function isManager(user: Me | null): boolean {
  return user?.role === 'admin' || user?.role === 'superuser'
}

export function isAdmin(user: Me | null): boolean {
  return user?.role === 'admin'
}

/** Déclare (libellé) ou retire (`null`) le poste de caisse et y déplace la session courante. */
export function applyCashierDevice(label: string | null): void {
  const from = sessionStore()
  const value = from.getItem(KEY)
  setCashierDevice(label)
  const to = sessionStore()
  if (from === to) return
  from.removeItem(KEY)
  if (value !== null) to.setItem(KEY, value)
}
