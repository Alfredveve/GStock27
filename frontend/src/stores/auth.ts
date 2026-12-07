import { create } from 'zustand'
import { createJSONStorage, persist } from 'zustand/middleware'
import type { Me } from '../api/types'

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
      name: 'gstock27-auth',
      // sessionStorage : le jeton disparaît à la fermeture de l'onglet.
      storage: createJSONStorage(() => sessionStorage),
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
