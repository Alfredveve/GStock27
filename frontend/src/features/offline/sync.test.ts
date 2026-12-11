import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuth } from '../../stores/auth'
import { resetOfflineDb } from './db'
import { countPending, enqueueSale, listRejected, loadSnapshot, saveSnapshot } from './outbox'
import { nextDelay, pushPending, refreshSnapshot } from './sync'
import type { OutboxItem } from './types'

function item(n: number): OutboxItem {
  return {
    operation_id: `op-${String(n).padStart(4, '0')}`,
    userId: 'u1',
    depotId: 'd1',
    createdAt: new Date(Date.UTC(2026, 11, 11, 10, 0, 0, n)).toISOString(),
    offline_ref: `HL-T-${n}`,
    sale: {
      price_type: 'retail',
      lines: [{ packaging_id: 'p1', quantity: 1, unit_price: '650' }],
      payments: [{ method: 'cash', amount: '650' }],
      containers_returned: [],
    },
  }
}

function json(status: number, body: unknown, headers: Record<string, string> = {}): Response {
  return new Response(body === undefined ? null : JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json', ...headers },
  })
}

/** Serveur simulé : applique toutes les opérations reçues. */
function applyAll(calls: unknown[][]) {
  return vi.fn(async (_url: string, init?: RequestInit) => {
    const body = JSON.parse(String(init?.body)) as { operations: { operation_id: string }[] }
    calls.push(body.operations)
    return json(200, {
      results: body.operations.map((o) => ({
        operation_id: o.operation_id,
        status: 'applied',
        sale_id: 's',
        number: 'D1-V2026-000001',
        shortages: [],
        price_mismatches: [],
        error: null,
      })),
    })
  })
}

beforeEach(async () => {
  await resetOfflineDb()
  useAuth.setState({ token: 'jeton', expiresAt: Date.now() + 3_600_000, user: null, depotId: 'd1' })
})

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('sync', () => {
  it('push_sends_batches_of_50', async () => {
    for (let i = 0; i < 120; i++) await enqueueSale(item(i))
    const calls: unknown[][] = []
    vi.stubGlobal('fetch', applyAll(calls))
    const out = await pushPending('u1', 'd1')
    expect(calls.map((c) => c.length)).toEqual([50, 50, 20])
    expect(out).toMatchObject({ status: 'done', applied: 120, rejected: 0 })
    expect(await countPending('u1', 'd1')).toBe(0)
  })

  it('push_on_401_keeps_outbox', async () => {
    await enqueueSale(item(1))
    vi.stubGlobal('fetch', vi.fn(async () => json(401, { error: { code: 'UNAUTHORIZED', message: 'non' } })))
    const out = await pushPending('u1', 'd1')
    expect(out.status).toBe('unauthorized')
    expect(await countPending('u1', 'd1')).toBe(1)
  })

  it('push_offline_on_503', async () => {
    await enqueueSale(item(1))
    vi.stubGlobal('fetch', vi.fn(async () => json(503, undefined)))
    expect((await pushPending('u1', 'd1')).status).toBe('offline')
    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    expect((await pushPending('u1', 'd1')).status).toBe('offline')
    expect(await countPending('u1', 'd1')).toBe(1)
  })

  it('next_delay_caps_at_5_minutes', () => {
    expect(nextDelay(0)).toBe(2000)
    expect(nextDelay(1)).toBe(4000)
    expect(nextDelay(2)).toBe(8000)
    expect(nextDelay(20)).toBe(300000)
  })

  it('snapshot_uses_etag_and_handles_304', async () => {
    const data = { depot: { id: 'd1' }, products: [] }
    const fetchMock = vi.fn(async () => json(200, data, { ETag: '"e1"' }))
    vi.stubGlobal('fetch', fetchMock)
    expect(await refreshSnapshot('u1', 'd1')).toBe('updated')
    expect((await loadSnapshot('u1', 'd1'))?.etag).toBe('"e1"')

    const notModified = vi.fn(async (_url: string, init?: RequestInit) => {
      expect(new Headers(init?.headers).get('If-None-Match')).toBe('"e1"')
      return new Response(null, { status: 304 })
    })
    vi.stubGlobal('fetch', notModified)
    expect(await refreshSnapshot('u1', 'd1')).toBe('unchanged')
    expect(notModified).toHaveBeenCalledOnce()

    vi.stubGlobal('fetch', vi.fn(async () => Promise.reject(new TypeError('Failed to fetch'))))
    expect(await refreshSnapshot('u1', 'd1')).toBe('offline')
    await saveSnapshot('u1', 'd1', '"e2"', data as never)
  })

  it('poison_operation_moved_to_rejected', async () => {
    for (const n of [1, 2, 3]) await enqueueSale(item(n))
    vi.stubGlobal(
      'fetch',
      vi.fn(async (_url: string, init?: RequestInit) => {
        const body = JSON.parse(String(init?.body)) as { operations: { operation_id: string }[] }
        const bad = body.operations.some((o) => o.operation_id === 'op-0002')
        if (bad) return json(400, { error: { code: 'BAD_REQUEST', message: 'montant invalide' } })
        return applyAll([]).getMockImplementation()!(_url, init)
      }),
    )
    const out = await pushPending('u1', 'd1')
    expect(out.status).toBe('done')
    expect(out.applied).toBe(2)
    expect(await countPending('u1', 'd1')).toBe(0)
    const rejected = await listRejected('u1', 'd1')
    expect(rejected.map((r) => r.operation_id)).toEqual(['op-0002'])
    expect(rejected[0].error.message).toBe('montant invalide')
  })

  it('forbidden_batch_reports_blocked_reason', async () => {
    await enqueueSale(item(1))
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => json(403, { error: { code: 'FORBIDDEN', message: 'accès au dépôt refusé' } })),
    )
    const out = await pushPending('u1', 'd1')
    expect(out.status).toBe('error')
    expect(out.error).toBe('accès au dépôt refusé')
    expect(await countPending('u1', 'd1')).toBe(1)
  })
})
