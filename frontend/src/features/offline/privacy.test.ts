import { beforeEach, describe, expect, it } from 'vitest'
import type { Me } from '../../api/types'
import { useAuth } from '../../stores/auth'
import { resetOfflineDb } from './db'
import { countPending, enqueueSale, loadSnapshot, saveSnapshot } from './outbox'
import { installSnapshotPurge, purgeSnapshots } from './privacy'

const me: Me = { id: 'u1', username: 'c', full_name: 'C', role: 'staff', depot_ids: ['d1'], must_change_password: false }

beforeEach(async () => {
  await resetOfflineDb()
  sessionStorage.clear()
  localStorage.clear()
})

const snap = () => saveSnapshot('u1', 'd1', '"e"', { depot: { id: 'd1' } } as never)

describe('privacy', () => {
  it('purge_removes_snapshots_but_keeps_queued_sales', async () => {
    await snap()
    await enqueueSale({
      operation_id: 'op1', userId: 'u1', depotId: 'd1', createdAt: '2026-12-11T10:00:00Z', offline_ref: 'HL-T-1',
      sale: { price_type: 'retail', lines: [], payments: [], containers_returned: [] },
    })
    await purgeSnapshots()
    expect(await loadSnapshot('u1', 'd1')).toBeNull()
    expect(await countPending('u1', 'd1')).toBe(1)
  })

  it('snapshot_purged_when_session_ends_without_explicit_logout', async () => {
    useAuth.getState().login('jeton', 3600, me)
    await snap()
    const stop = installSnapshotPurge()
    useAuth.getState().logout() // 401 forcé / expiration
    await new Promise((r) => setTimeout(r, 50))
    expect(await loadSnapshot('u1', 'd1')).toBeNull()
    stop()
  })

  it('snapshot_purged_at_startup_without_session', async () => {
    useAuth.getState().logout()
    await snap()
    const stop = installSnapshotPurge()
    await new Promise((r) => setTimeout(r, 50))
    expect(await loadSnapshot('u1', 'd1')).toBeNull()
    stop()
  })
})
