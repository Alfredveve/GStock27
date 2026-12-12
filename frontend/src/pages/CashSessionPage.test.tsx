import { cleanup, render, screen } from '@testing-library/react'
import { MemoryRouter, Route, Routes } from 'react-router'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { INITIAL_CURRENCY, useCurrency } from '../stores/currency'
import { CashSessionPage } from './CashSessionPage'

vi.mock('../api/queries', () => ({
  useCashSessionById: () => ({ isPending: false, isError: false, data: { id: 's1', user_id: 'u1' } }),
  useUserNames: () => ({ data: undefined }),
}))
vi.mock('../features/cash/SessionView', () => ({ SessionView: () => <p>rapport</p> }))

afterEach(() => {
  cleanup()
  useCurrency.setState(INITIAL_CURRENCY)
})

describe('CashSessionPage', () => {
  it('closing_report_names_currency', () => {
    useCurrency.setState({ code: 'GNF', label: 'GNF', decimals: 0, denominations: ['1'] })
    render(
      <MemoryRouter initialEntries={['/cash/s1']}>
        <Routes>
          <Route path="/cash/:id" element={<CashSessionPage />} />
        </Routes>
      </MemoryRouter>,
    )
    expect(screen.getByText('rapport')).toBeInTheDocument()
    expect(screen.getByText('Montants en GNF.')).toBeInTheDocument()
  })
})
