import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { BalanceTab } from './BalanceTab'
import { LedgerTab } from './LedgerTab'

const state = vi.hoisted(() => ({ provisional: true, placeholder: false }))

vi.mock('../../api/queries', () => ({
  useAccounts: () => ({ data: [] }),
  useLedger: () => ({
    isPending: false,
    isError: false,
    isPlaceholderData: state.placeholder,
    data: {
      account: '411',
      account_label: 'Clients',
      auxiliary: null,
      opening: '0',
      lines: [],
      debit_total: '0',
      credit_total: '0',
      closing: '0',
      provisional: state.provisional,
    },
  }),
  useBalance: () => ({
    isPending: false,
    isError: false,
    isPlaceholderData: state.placeholder,
    data: {
      rows: [{ account: '411', account_label: 'Clients', auxiliary: null, opening: '0', debit: '650', credit: '0', closing: '650' }],
      totals: { opening: '0', debit: '650', credit: '0', closing: '650' },
      provisional: state.provisional,
    },
  }),
  downloadLedger: vi.fn(),
  downloadBalance: vi.fn(),
}))

beforeEach(() => {
  state.provisional = true
  state.placeholder = false
})

afterEach(() => {
  cleanup()
  vi.useRealTimers()
})

describe('bandeau Provisoire', () => {
  it('balance et grand livre : affiché si un mois de la plage est ouvert', () => {
    render(<BalanceTab />)
    expect(screen.getByText(/Provisoire — la période comprend un mois ouvert/)).toBeInTheDocument()
    cleanup()
    render(<LedgerTab />)
    expect(screen.getByText(/Provisoire — la période comprend un mois ouvert/)).toBeInTheDocument()
  })
  it('absent quand toute la plage est close', () => {
    state.provisional = false
    render(<BalanceTab />)
    expect(screen.queryByText(/Provisoire/)).not.toBeInTheDocument()
    cleanup()
    render(<LedgerTab />)
    expect(screen.queryByText(/Provisoire/)).not.toBeInTheDocument()
  })
})

describe('résultat périmé', () => {
  it('grand livre : signalé pendant la saisie, jusqu’à application des filtres', () => {
    vi.useFakeTimers()
    render(<LedgerTab />)
    expect(screen.queryByText('Mise à jour…')).not.toBeInTheDocument()
    fireEvent.change(screen.getByPlaceholderText('Tous'), { target: { value: 'C1' } })
    expect(screen.getByText('Mise à jour…')).toBeInTheDocument()
    expect(screen.getByTestId('report-result')).toHaveAttribute('aria-busy', 'true')
    act(() => {
      vi.advanceTimersByTime(400)
    })
    expect(screen.queryByText('Mise à jour…')).not.toBeInTheDocument()
    expect(screen.getByTestId('report-result')).toHaveAttribute('aria-busy', 'false')
  })
  it('balance : signalée tant que l’ancien résultat est affiché', () => {
    state.placeholder = true
    render(<BalanceTab />)
    expect(screen.getByText('Mise à jour…')).toBeInTheDocument()
    expect(screen.getByTestId('report-result')).toHaveAttribute('aria-busy', 'true')
  })
})
