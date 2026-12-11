import type { SyncResult, SyncSnapshot } from '../../api/types'
import { openOfflineDb } from './db'
import type { OutboxItem, RejectedItem, StoredSnapshot } from './types'

const snapshotKey = (userId: string, depotId: string) => `${userId}:${depotId}`

export async function enqueueSale(item: OutboxItem): Promise<void> {
  const db = await openOfflineDb()
  await db.put('outbox', item)
}

/** Ventes en attente de cet utilisateur dans ce dépôt, dans l'ordre de vente. */
export async function pendingFor(userId: string, depotId: string): Promise<OutboxItem[]> {
  const db = await openOfflineDb()
  const items = await db.getAllFromIndex('outbox', 'by_owner', [userId, depotId])
  return items.sort((a, b) => a.createdAt.localeCompare(b.createdAt))
}

export async function countPending(userId: string, depotId: string): Promise<number> {
  const db = await openOfflineDb()
  return db.countFromIndex('outbox', 'by_owner', [userId, depotId])
}

/** Ventes en attente de cet utilisateur, tous dépôts. */
async function countPendingForUser(userId: string): Promise<number> {
  const db = await openOfflineDb()
  const all = await db.getAll('outbox')
  return all.filter((i) => i.userId === userId).length
}

/** Ventes en attente de cet utilisateur dans les autres dépôts (envoyées depuis ces dépôts). */
export async function countPendingElsewhere(userId: string, depotId: string): Promise<number> {
  const db = await openOfflineDb()
  const all = await db.getAll('outbox')
  return all.filter((i) => i.userId === userId && i.depotId !== depotId).length
}

export interface ApplySummary {
  applied: number
  shortages: SyncResult[]
  rejected: number
}

/**
 * Applique les résultats d'un envoi : appliquées → retirées ; refus relançable → reste en file
 * avec le motif ; refus définitif → déplacée dans « Ventes à traiter ».
 */
export async function applyResults(results: SyncResult[]): Promise<ApplySummary> {
  const db = await openOfflineDb()
  const tx = db.transaction(['outbox', 'rejected'], 'readwrite')
  const outbox = tx.objectStore('outbox')
  const summary: ApplySummary = { applied: 0, shortages: [], rejected: 0 }
  for (const r of results) {
    const item = await outbox.get(r.operation_id)
    if (!item) continue
    if (r.status === 'applied' || r.status === 'applied_with_shortage') {
      await outbox.delete(r.operation_id)
      summary.applied += 1
      if (r.status === 'applied_with_shortage') summary.shortages.push(r)
    } else if (r.error?.retryable) {
      await outbox.put({ ...item, lastError: r.error })
    } else {
      const error = r.error ?? { code: 'UNKNOWN', message: 'Vente refusée', retryable: false }
      const rejected: RejectedItem = { ...item, error, rejectedAt: new Date().toISOString() }
      await tx.objectStore('rejected').put(rejected)
      await outbox.delete(r.operation_id)
      summary.rejected += 1
    }
  }
  await tx.done
  return summary
}

export async function listRejected(userId: string, depotId: string): Promise<RejectedItem[]> {
  const db = await openOfflineDb()
  const items = await db.getAllFromIndex('rejected', 'by_owner', [userId, depotId])
  return items.sort((a, b) => a.createdAt.localeCompare(b.createdAt))
}

/** Ventes refusées de tous les utilisateurs de ce dépôt sur l'appareil (vue du gérant). */
export async function listRejectedForDepot(depotId: string): Promise<RejectedItem[]> {
  const db = await openOfflineDb()
  const items = (await db.getAll('rejected')).filter((r) => r.depotId === depotId)
  return items.sort((a, b) => a.createdAt.localeCompare(b.createdAt))
}

/** Vente à traiter prise en charge (régularisée manuellement) : retirée de la liste. */
export async function dismissRejected(operationId: string): Promise<void> {
  const db = await openOfflineDb()
  await db.delete('rejected', operationId)
}

export async function saveSnapshot(
  userId: string,
  depotId: string,
  etag: string,
  data: SyncSnapshot,
): Promise<void> {
  const db = await openOfflineDb()
  const value: StoredSnapshot = { etag, data, savedAt: new Date().toISOString() }
  await db.put('snapshots', value, snapshotKey(userId, depotId))
}

export async function loadSnapshot(userId: string, depotId: string): Promise<StoredSnapshot | null> {
  const db = await openOfflineDb()
  return (await db.get('snapshots', snapshotKey(userId, depotId))) ?? null
}

/**
 * Déconnexion volontaire : efface les instantanés de l'utilisateur (noms et téléphones
 * clients). Refusé (`false`) tant que des ventes attendent l'envoi.
 */
export async function clearUserData(userId: string): Promise<boolean> {
  if ((await countPendingForUser(userId)) > 0) return false
  const db = await openOfflineDb()
  const tx = db.transaction('snapshots', 'readwrite')
  for (const key of await tx.store.getAllKeys()) {
    if (key.startsWith(`${userId}:`)) await tx.store.delete(key)
  }
  await tx.done
  return true
}
