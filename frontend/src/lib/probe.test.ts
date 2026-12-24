import { afterEach, describe, expect, it, vi } from 'vitest'
import { probeApi } from './api'

describe('probeApi', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('answers true when /health responds 200', async () => {
    const fetchMock = vi.fn().mockResolvedValue(new Response('{"status":"ok"}', { status: 200 }))
    vi.stubGlobal('fetch', fetchMock)
    expect(await probeApi()).toBe(true)
    expect(fetchMock.mock.calls[0][0]).toBe('/api/v1/health')
  })

  it('answers false on network failure', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')))
    expect(await probeApi()).toBe(false)
  })

  it('answers false when the database is down (503)', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{}', { status: 503 })))
    expect(await probeApi()).toBe(false)
  })
})
