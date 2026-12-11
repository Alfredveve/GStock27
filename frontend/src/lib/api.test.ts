import { afterEach, describe, expect, it, vi } from 'vitest'
import { api, isNetworkError } from './api'

afterEach(() => {
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

/** Lien à moitié mort : la requête ne répond jamais, seul l'abandon la termine. */
function hangingFetch() {
  return vi.fn(
    (_url: string, init?: RequestInit) =>
      new Promise<Response>((_resolve, reject) => {
        init?.signal?.addEventListener('abort', () => reject(init.signal?.reason))
      }),
  )
}

describe('api timeout', () => {
  it('post_with_timeout_fails_as_network_error', async () => {
    vi.useFakeTimers()
    vi.stubGlobal('fetch', hangingFetch())
    const p = api.post('/depots/d1/sales', { a: 1 }, { timeoutMs: 15_000 })
    const caught = p.catch((e: unknown) => e)
    await vi.advanceTimersByTimeAsync(15_001)
    const e = await caught
    expect(isNetworkError(e)).toBe(true)
  })
})
