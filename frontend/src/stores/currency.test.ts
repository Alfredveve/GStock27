import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { resetOfflineDb } from '../features/offline/db'
import { refreshSnapshot } from '../features/offline/sync'
import { useAuth } from './auth'
import { INITIAL_CURRENCY, useCurrency } from './currency'

const GNF = { code: 'GNF', label: 'GNF', decimals: 0, denominations: ['20000', '1'] }

beforeEach(async () => {
  await resetOfflineDb()
  useCurrency.setState(INITIAL_CURRENCY)
  useAuth.setState({ token: 't', expiresAt: Date.now() + 3_600_000 })
})
afterEach(() => vi.unstubAllGlobals())

describe('useCurrency', () => {
  it('starts with fcfa', () => {
    expect(useCurrency.getState()).toMatchObject({ code: 'XOF', label: 'FCFA', decimals: 0 })
    expect(useCurrency.getState().denominations[0]).toBe('10000')
    expect(useCurrency.getState().denominations).toHaveLength(12)
  })

  it('snapshot_updates_currency_store', async () => {
    const data = { depot: { id: 'd1' }, products: [], currency: GNF }
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => new Response(JSON.stringify(data), { status: 200, headers: { ETag: '"e1"', 'Content-Type': 'application/json' } })),
    )
    expect(await refreshSnapshot('u1', 'd1')).toBe('updated')
    expect(useCurrency.getState().code).toBe('GNF')
  })
})
