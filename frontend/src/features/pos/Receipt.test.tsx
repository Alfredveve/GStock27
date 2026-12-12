import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it } from 'vitest'
import type { SaleResponse } from '../../api/types'
import { INITIAL_CURRENCY, useCurrency } from '../../stores/currency'
import { Receipt } from './Receipt'

afterEach(() => {
  cleanup()
  useCurrency.setState(INITIAL_CURRENCY)
})

const sale = {
  number: 'D1-V2026-000001',
  created_at: '2026-12-12T10:00:00Z',
  seller_name: 'Vendeur',
  customer_name: null,
  subtotal: '1300',
  discount_total: '0',
  total: '1300',
  deposit_total: '0',
  change_due: '0',
  lines: [],
  payments: [{ method: 'cash', amount: '1300' }],
} as unknown as SaleResponse

describe('Receipt', () => {
  it('receipt_shows_currency_label', () => {
    useCurrency.setState({ code: 'GNF', label: 'GNF', decimals: 0, denominations: ['1'] })
    render(
      <QueryClientProvider client={new QueryClient()}>
        <Receipt sale={sale} />
      </QueryClientProvider>,
    )
    expect(screen.getByText('Montants en GNF. Merci de votre visite.')).toBeInTheDocument()
  })
})
