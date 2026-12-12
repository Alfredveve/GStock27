import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it } from 'vitest'
import type { CashSession } from '../../api/types'
import { INITIAL_CURRENCY, useCurrency } from '../../stores/currency'
import { CloseForm } from './CloseForm'

afterEach(() => {
  cleanup()
  useCurrency.setState(INITIAL_CURRENCY)
})

describe('CloseForm', () => {
  it('close_form_uses_configured_denominations', () => {
    useCurrency.setState({ code: 'USD', label: '$', decimals: 2, denominations: ['100', '0.25', '0.01'] })
    render(
      <QueryClientProvider client={new QueryClient()}>
        <CloseForm session={{ id: 's1', current_cash: '0' } as CashSession} onDone={() => {}} />
      </QueryClientProvider>,
    )
    expect(screen.getByLabelText('nombre de 100')).toBeInTheDocument()
    expect(screen.getByLabelText('nombre de 0.25')).toBeInTheDocument()
    expect(screen.getByLabelText('nombre de 0.01')).toBeInTheDocument()
    expect(screen.queryByLabelText('nombre de 10000')).toBeNull()
  })
})
