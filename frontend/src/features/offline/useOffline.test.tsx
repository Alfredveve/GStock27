import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { act, cleanup, renderHook } from '@testing-library/react'
import type { ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { Me } from '../../api/types'
import { useAuth } from '../../stores/auth'
import { useOfflineEngine } from './useOffline'

const sync = vi.hoisted(() => ({
  pushPending: vi.fn(),
  refreshSnapshot: vi.fn(),
}))

vi.mock('./sync', async (orig) => ({ ...(await orig<typeof import('./sync')>()), ...sync }))
vi.mock('./outbox', () => ({
  countPending: vi.fn(async () => 0),
  countPendingElsewhere: vi.fn(async () => 0),
  listRejected: vi.fn(async () => []),
}))

const wrapper = ({ children }: { children: ReactNode }) => (
  <QueryClientProvider client={new QueryClient()}>{children}</QueryClientProvider>
)

beforeEach(() => {
  vi.useFakeTimers()
  sync.pushPending.mockReset()
  sync.refreshSnapshot.mockReset()
  useAuth.setState({
    token: 't',
    expiresAt: Date.now() + 3_600_000,
    user: { id: 'u1' } as Me,
    depotId: 'd1',
  })
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

describe('useOfflineEngine', () => {
  it('backs_off_snapshot_refresh_while_offline_with_empty_outbox', async () => {
    sync.pushPending.mockResolvedValue({ status: 'done', applied: 0, shortages: [], rejected: 0 })
    sync.refreshSnapshot.mockResolvedValue('offline')
    renderHook(() => useOfflineEngine(), { wrapper })

    // Délais attendus : 0 (démarrage), puis 2 s, 4 s, 8 s.
    await act(() => vi.advanceTimersByTimeAsync(0))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(1)
    await act(() => vi.advanceTimersByTimeAsync(2_000))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(2)
    await act(() => vi.advanceTimersByTimeAsync(3_999))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(2)
    await act(() => vi.advanceTimersByTimeAsync(1))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(3)
    await act(() => vi.advanceTimersByTimeAsync(7_999))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(3)
  })

  it('resets_backoff_once_snapshot_refresh_succeeds', async () => {
    sync.pushPending.mockResolvedValue({ status: 'done', applied: 0, shortages: [], rejected: 0 })
    sync.refreshSnapshot
      .mockResolvedValueOnce('offline')
      .mockResolvedValueOnce('offline')
      .mockResolvedValue('unchanged')
    renderHook(() => useOfflineEngine(), { wrapper })

    await act(() => vi.advanceTimersByTimeAsync(0)) // échec, prochain essai à 2 s
    await act(() => vi.advanceTimersByTimeAsync(2_000)) // échec, prochain à 4 s
    await act(() => vi.advanceTimersByTimeAsync(4_000)) // succès : rafraîchissement à 2 min
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(3)
    await act(() => vi.advanceTimersByTimeAsync(119_999))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(3)
    await act(() => vi.advanceTimersByTimeAsync(1))
    expect(sync.refreshSnapshot).toHaveBeenCalledTimes(4)
  })
})
