import { isAuthenticated, useAuth } from '../../stores/auth'
import { openOfflineDb } from './db'

/**
 * Données personnelles locales (noms et téléphones des clients dans l'instantané) : effacées
 * dès qu'aucune session n'est ouverte — onglet fermé sur un appareil ordinaire, jeton expiré,
 * déconnexion forcée. Les ventes en attente et les ventes à traiter sont conservées.
 */
export async function purgeSnapshots(): Promise<void> {
  const db = await openOfflineDb()
  await db.clear('snapshots')
}

/** Purge au démarrage sans session, puis à chaque fin de session. Renvoie le désabonnement. */
export function installSnapshotPurge(): () => void {
  const purge = () => void purgeSnapshots().catch(() => undefined)
  if (!isAuthenticated(useAuth.getState())) purge()
  return useAuth.subscribe((s, prev) => {
    if (prev.token && !s.token) purge()
  })
}
