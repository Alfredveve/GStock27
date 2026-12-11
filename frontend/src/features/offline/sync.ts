import type { SyncOperation, SyncResult, SyncSnapshot } from '../../api/types'
import { ApiError, api, isNetworkError } from '../../lib/api'
import { applyResults, loadSnapshot, pendingFor, saveSnapshot } from './outbox'
import type { OutboxItem } from './types'

export const BATCH_SIZE = 50
const MAX_DELAY_MS = 300_000

export interface PushOutcome {
  status: 'done' | 'offline' | 'unauthorized' | 'error'
  applied: number
  shortages: SyncResult[]
  rejected: number
}

/** Délai avant le nouvel essai n° `attempt` : 2 s, 4 s, 8 s… plafonné à 5 min. */
export function nextDelay(attempt: number): number {
  return Math.min(2000 * 2 ** Math.max(0, attempt), MAX_DELAY_MS)
}

function toOperation(i: OutboxItem): SyncOperation {
  return {
    operation_id: i.operation_id,
    kind: 'sale',
    client_created_at: i.createdAt,
    offline_ref: i.offline_ref,
    sale: i.sale,
  }
}

/** Un seul onglet envoie à la fois (Web Locks), repli sans verrou si indisponible. */
async function exclusive<T>(fn: () => Promise<T>): Promise<T> {
  const locks = typeof navigator !== 'undefined' ? navigator.locks : undefined
  if (!locks) return fn()
  return locks.request('gstock27-sync', fn) as Promise<T>
}

/**
 * Envoie la file de l'utilisateur pour ce dépôt par lots de 50 et applique les résultats.
 * 401 : la file reste intacte (envoi après reconnexion du même utilisateur).
 */
export function pushPending(userId: string, depotId: string): Promise<PushOutcome> {
  return exclusive(async () => {
    const out: PushOutcome = { status: 'done', applied: 0, shortages: [], rejected: 0 }
    const pending = await pendingFor(userId, depotId)
    for (let i = 0; i < pending.length; i += BATCH_SIZE) {
      const batch = pending.slice(i, i + BATCH_SIZE)
      let results: SyncResult[]
      try {
        const res = await api.post<{ results: SyncResult[] }>(`/depots/${depotId}/sync/push`, {
          operations: batch.map(toOperation),
        })
        results = res.results
      } catch (e) {
        if (isNetworkError(e)) out.status = 'offline'
        else if (e instanceof ApiError && e.status === 401) out.status = 'unauthorized'
        else out.status = 'error'
        return out
      }
      const s = await applyResults(results)
      out.applied += s.applied
      out.rejected += s.rejected
      out.shortages.push(...s.shortages)
    }
    return out
  })
}

/** Rafraîchit l'instantané local (ETag → 304 si inchangé). */
export async function refreshSnapshot(
  userId: string,
  depotId: string,
): Promise<'updated' | 'unchanged' | 'offline'> {
  const current = await loadSnapshot(userId, depotId)
  try {
    const res = await api.getIfChanged<SyncSnapshot>(`/depots/${depotId}/sync/snapshot`, current?.etag ?? null)
    if (!res) return 'unchanged'
    await saveSnapshot(userId, depotId, res.etag ?? '', res.data)
    return 'updated'
  } catch (e) {
    if (isNetworkError(e)) return 'offline'
    throw e
  }
}
