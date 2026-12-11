import { beforeEach, describe, expect, it } from 'vitest'
import type { SyncResult } from '../../api/types'
import { resetOfflineDb } from './db'
import {
  applyResults,
  clearUserData,
  countPending,
  countPendingElsewhere,
  enqueueSale,
  listRejected,
  listRejectedForDepot,
  loadSnapshot,
  pendingFor,
  saveSnapshot,
} from './outbox'
import type { OutboxItem } from './types'

function item(id: string, createdAt: string, userId = 'u1', depotId = 'd1'): OutboxItem {
  return {
    operation_id: id,
    userId,
    depotId,
    createdAt,
    offline_ref: `HL-T-${id}`,
    sale: {
      price_type: 'retail',
      lines: [{ packaging_id: 'p1', quantity: 1, unit_price: '650' }],
      payments: [{ method: 'cash', amount: '650' }],
      containers_returned: [],
    },
  }
}

function res(id: string, status: SyncResult['status'], retryable = false): SyncResult {
  return {
    operation_id: id,
    status,
    sale_id: status === 'rejected' ? null : `s-${id}`,
    number: null,
    shortages: [],
    price_mismatches: [],
    error: status === 'rejected' ? { code: 'X', message: 'non', retryable } : null,
  }
}

beforeEach(async () => {
  await resetOfflineDb()
})

describe('outbox', () => {
  it('enqueue_then_pending_in_order', async () => {
    await enqueueSale(item('b', '2026-12-11T10:00:02Z'))
    await enqueueSale(item('a', '2026-12-11T10:00:01Z'))
    await enqueueSale(item('c', '2026-12-11T10:00:03Z', 'u2'))
    const pending = await pendingFor('u1', 'd1')
    expect(pending.map((p) => p.operation_id)).toEqual(['a', 'b'])
    expect(await countPending('u1', 'd1')).toBe(2)
  })

  it('apply_results_routes_by_status', async () => {
    for (const [id, t] of [['a', 1], ['b', 2], ['c', 3], ['d', 4]] as const) {
      await enqueueSale(item(id, `2026-12-11T10:00:0${t}Z`))
    }
    const summary = await applyResults([
      res('a', 'applied'),
      { ...res('b', 'applied_with_shortage'), shortages: [{ product_id: 'x', packaging_id: 'p1', missing_base: 2 }] },
      res('c', 'rejected', true),
      res('d', 'rejected', false),
    ])
    expect(summary.applied).toBe(2)
    expect(summary.shortages.map((s) => s.operation_id)).toEqual(['b'])
    expect(summary.rejected).toBe(1)
    const pending = await pendingFor('u1', 'd1')
    expect(pending.map((p) => p.operation_id)).toEqual(['c'])
    expect(pending[0].lastError?.retryable).toBe(true)
    const rejected = await listRejected('u1', 'd1')
    expect(rejected.map((r) => r.operation_id)).toEqual(['d'])
    expect(rejected[0].error.code).toBe('X')
  })

  it('manager_sees_rejections_of_every_user_of_the_depot', async () => {
    await enqueueSale(item('a', '2026-12-11T10:00:01Z', 'u1', 'd1'))
    await enqueueSale(item('b', '2026-12-11T10:00:02Z', 'u2', 'd1'))
    await enqueueSale(item('c', '2026-12-11T10:00:03Z', 'u2', 'd2'))
    await applyResults([res('a', 'rejected', false), res('b', 'rejected', false), res('c', 'rejected', false)])
    const list = await listRejectedForDepot('d1')
    expect(list.map((r) => r.operation_id)).toEqual(['a', 'b'])
  })

  it('counts_pending_sales_in_other_depots', async () => {
    await enqueueSale(item('a', '2026-12-11T10:00:01Z', 'u1', 'd1'))
    await enqueueSale(item('b', '2026-12-11T10:00:02Z', 'u1', 'd2'))
    await enqueueSale(item('c', '2026-12-11T10:00:03Z', 'u2', 'd2'))
    expect(await countPendingElsewhere('u1', 'd1')).toBe(1)
    expect(await countPendingElsewhere('u1', 'd2')).toBe(1)
  })

  it('clear_refused_while_pending', async () => {
    await saveSnapshot('u1', 'd1', '"e1"', { depot: { id: 'd1' } } as never)
    await enqueueSale(item('a', '2026-12-11T10:00:01Z'))
    expect(await clearUserData('u1')).toBe(false)
    expect(await loadSnapshot('u1', 'd1')).not.toBeNull()
    await applyResults([res('a', 'applied')])
    expect(await clearUserData('u1')).toBe(true)
    expect(await loadSnapshot('u1', 'd1')).toBeNull()
  })
})
