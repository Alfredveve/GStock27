import { useQueryClient } from '@tanstack/react-query'
import { useEffect } from 'react'
import { create } from 'zustand'
import type { SyncResult } from '../../api/types'
import { probeApi } from '../../lib/api'
import { isAuthenticated, useAuth } from '../../stores/auth'
import { countPending, countPendingElsewhere, listRejected } from './outbox'
import { nextDelay, pushPending, refreshSnapshot } from './sync'

const REFRESH_MS = 120_000
const HEARTBEAT_MS = 30_000
const WAKE = 'gstock27-sync-now'

interface OfflineStatus {
  online: boolean
  syncing: boolean
  pending: number
  /** Ventes en attente du même utilisateur dans ses autres dépôts. */
  pendingElsewhere: number
  rejected: number
  /** Ventes appliquées avec stock manquant lors du dernier envoi (notification). */
  lastShortages: SyncResult[]
  /** Envoi refusé en bloc par le serveur (accès retiré…) : motif affiché, file conservée. */
  blocked: string | null
}

export const useOfflineStatus = create<OfflineStatus>(() => ({
  online: typeof navigator === 'undefined' ? true : navigator.onLine,
  syncing: false,
  pending: 0,
  pendingElsewhere: 0,
  rejected: 0,
  lastShortages: [],
  blocked: null,
}))

/** Réveille la boucle d'envoi (après une mise en file, un clic « Synchroniser »…). */
export function syncNow(): void {
  window.dispatchEvent(new Event(WAKE))
}

/** État de la caisse hors ligne, lu par l'indicateur et les garde-fous. */
export function useOffline() {
  const s = useOfflineStatus()
  return { ...s, syncNow }
}

/** Recompte la file et les ventes à traiter de l'utilisateur courant. */
export async function refreshCounts(userId: string, depotId: string): Promise<void> {
  const [pending, pendingElsewhere, rejected] = await Promise.all([
    countPending(userId, depotId),
    countPendingElsewhere(userId, depotId),
    listRejected(userId, depotId).then((r) => r.length),
  ])
  useOfflineStatus.setState({ pending, pendingElsewhere, rejected })
}

/**
 * Boucle de synchronisation (monter une seule fois, dans la mise en page) : au démarrage, au
 * retour du réseau, toutes les 2 min et après chaque mise en file ; nouvel essai à délai
 * croissant (2 s → 5 min) tant que le serveur est injoignable.
 */
export function useOfflineEngine(): void {
  const qc = useQueryClient()
  const userId = useAuth((s) => s.user?.id ?? null)
  const depotId = useAuth((s) => s.depotId)
  const authed = useAuth((s) => isAuthenticated(s))
  const pending = useOfflineStatus((s) => s.pending)

  // Avertissement à la fermeture de l'onglet tant que des ventes attendent l'envoi.
  useEffect(() => {
    if (pending <= 0) return
    const guard = (e: BeforeUnloadEvent) => {
      e.preventDefault()
      e.returnValue = ''
    }
    window.addEventListener('beforeunload', guard)
    return () => window.removeEventListener('beforeunload', guard)
  }, [pending])

  // Heartbeat vers /health : détecte le retour de l'API même sans événement `online`.
  useEffect(() => {
    let stopped = false
    const beat = async () => {
      const up = await probeApi()
      if (stopped) return
      const was = useOfflineStatus.getState().online
      useOfflineStatus.setState({ online: up })
      if (up && !was) syncNow()
    }
    void beat()
    const id = setInterval(() => void beat(), HEARTBEAT_MS)
    return () => {
      stopped = true
      clearInterval(id)
    }
  }, [])

  useEffect(() => {
    if (!userId || !depotId) return
    let stopped = false
    let timer: ReturnType<typeof setTimeout> | undefined
    let attempt = 0

    const schedule = (ms: number) => {
      clearTimeout(timer)
      timer = setTimeout(() => void run(), ms)
    }

    const run = async () => {
      if (stopped) return
      await refreshCounts(userId, depotId)
      if (!authed) return // file conservée : envoi après reconnexion
      useOfflineStatus.setState({ syncing: true })
      try {
        const out = await pushPending(userId, depotId)
        if (stopped) return
        useOfflineStatus.setState({ blocked: out.status === 'error' ? (out.error ?? 'Envoi impossible') : null })
        if (out.status === 'offline' || out.status === 'error') {
          useOfflineStatus.setState({ online: out.status !== 'offline' })
          schedule(nextDelay(attempt++))
          return
        }
        if (out.status === 'unauthorized') return
        const snap = await refreshSnapshot(userId, depotId)
        // Délai croissant conservé tant que l'instantané reste injoignable (file vide hors ligne).
        if (snap !== 'offline') attempt = 0
        useOfflineStatus.setState({ online: snap !== 'offline' })
        if (out.shortages.length) useOfflineStatus.setState({ lastShortages: out.shortages })
        if (out.applied > 0 || snap === 'updated') {
          void qc.invalidateQueries({ queryKey: ['snapshot', userId, depotId] })
        }
        if (out.applied > 0) {
          void qc.invalidateQueries({ queryKey: ['stock'] })
          void qc.invalidateQueries({ queryKey: ['sales'] })
        }
        schedule(snap === 'offline' ? nextDelay(attempt++) : REFRESH_MS)
      } finally {
        useOfflineStatus.setState({ syncing: false })
        await refreshCounts(userId, depotId)
      }
    }

    const wake = () => {
      attempt = 0
      schedule(0)
    }
    const offline = () => useOfflineStatus.setState({ online: false })
    window.addEventListener('online', wake)
    window.addEventListener('offline', offline)
    window.addEventListener(WAKE, wake)
    schedule(0)
    return () => {
      stopped = true
      clearTimeout(timer)
      window.removeEventListener('online', wake)
      window.removeEventListener('offline', offline)
      window.removeEventListener(WAKE, wake)
    }
  }, [qc, userId, depotId, authed])
}
