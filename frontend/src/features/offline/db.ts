import { type DBSchema, type IDBPDatabase, deleteDB, openDB } from 'idb'
import type { OutboxItem, RejectedItem, StoredSnapshot } from './types'

export interface OfflineSchema extends DBSchema {
  /** Clé `${userId}:${depotId}`. */
  snapshots: { key: string; value: StoredSnapshot }
  outbox: { key: string; value: OutboxItem; indexes: { by_owner: [string, string] } }
  rejected: { key: string; value: RejectedItem; indexes: { by_owner: [string, string] } }
  meta: { key: string; value: unknown }
}

const NAME = 'gstock27-offline'
let dbPromise: Promise<IDBPDatabase<OfflineSchema>> | null = null

export function openOfflineDb(): Promise<IDBPDatabase<OfflineSchema>> {
  dbPromise ??= openDB<OfflineSchema>(NAME, 1, {
    upgrade(db) {
      db.createObjectStore('snapshots')
      const outbox = db.createObjectStore('outbox', { keyPath: 'operation_id' })
      outbox.createIndex('by_owner', ['userId', 'depotId'])
      const rejected = db.createObjectStore('rejected', { keyPath: 'operation_id' })
      rejected.createIndex('by_owner', ['userId', 'depotId'])
      db.createObjectStore('meta')
    },
  })
  return dbPromise
}

/** Tests : supprime la base locale. */
export async function resetOfflineDb(): Promise<void> {
  if (dbPromise) (await dbPromise).close()
  dbPromise = null
  await deleteDB(NAME)
}
