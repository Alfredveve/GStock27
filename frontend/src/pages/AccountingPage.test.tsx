import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { MemoryRouter, Route, Routes } from 'react-router'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { AccountingPage } from './AccountingPage'

const mutate = vi.fn()

vi.mock('../api/queries', () => ({
  useAccountingPeriods: () => ({
    isPending: false,
    isError: false,
    data: [
      { period: '2026-12', status: 'open', closed_at: null, closed_by_name: null, entry_count: null, closable: false },
      { period: '2026-11', status: 'open', closed_at: null, closed_by_name: null, entry_count: null, closable: false },
      { period: '2026-10', status: 'open', closed_at: null, closed_by_name: null, entry_count: null, closable: true },
    ],
  }),
  useAccountingChecks: () => ({
    isPending: false,
    isError: false,
    data: { period: '2026-10', cash_surpluses: [], suspense_entries: [], offline_shortages: [], party_mismatches: [] },
  }),
  useClosePeriodMutation: () => ({ mutate, isPending: false, isError: false, error: null }),
}))

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'] })
  vi.setSystemTime(new Date(2026, 11, 12, 10))
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
  mutate.mockReset()
})

describe('AccountingPage', () => {
  it('close_button_only_on_oldest_open_finished_period', () => {
    render(
      <MemoryRouter initialEntries={['/accounting?tab=periods']}>
        <Routes>
          <Route path="/accounting" element={<AccountingPage />} />
        </Routes>
      </MemoryRouter>,
    )
    const buttons = screen.getAllByRole('button', { name: /Clôturer/ })
    expect(buttons).toHaveLength(1)
    expect(buttons[0]).toHaveAccessibleName('Clôturer octobre 2026')
    fireEvent.click(buttons[0])
    expect(screen.getByText(/Définitif : les écritures seront numérotées et ne pourront plus changer\./)).toBeInTheDocument()
    expect(mutate).not.toHaveBeenCalled()
    fireEvent.click(screen.getByRole('button', { name: 'Confirmer la clôture' }))
    expect(mutate).toHaveBeenCalledTimes(1)
    expect(mutate.mock.calls[0][0]).toBe('2026-10')
    // Le test prend ~0,3 s seul, mais le premier rendu jsdom peut dépasser
    // le délai par défaut (5 s) quand toute la suite tourne en parallèle.
    // Délai explicite : ne masque pas un blocage réel (le test reste synchrone).
  }, 30_000)
})
