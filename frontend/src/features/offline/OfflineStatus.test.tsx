import { cleanup, render, screen } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { logoutBlockReason, pendingBlockReason } from './guards'
import { OfflineStatus } from './OfflineStatus'
import { useOfflineStatus } from './useOffline'

beforeEach(() => {
  useOfflineStatus.setState({ online: true, syncing: false, pending: 0, pendingElsewhere: 0, rejected: 0, lastShortages: [], blocked: null })
})

afterEach(cleanup)

const show = () =>
  render(
    <MemoryRouter>
      <OfflineStatus />
    </MemoryRouter>,
  )

describe('OfflineStatus', () => {
  it('status_shows_pending_count', () => {
    useOfflineStatus.setState({ online: false, pending: 2 })
    show()
    expect(screen.getByText('Hors ligne — 2 ventes en attente')).toBeInTheDocument()
  })

  it('shows online and syncing states', () => {
    show()
    expect(screen.getByText('En ligne')).toBeInTheDocument()
    cleanup()
    useOfflineStatus.setState({ syncing: true, pending: 1 })
    show()
    expect(screen.getByText('Synchronisation…')).toBeInTheDocument()
  })

  it('links rejected sales to process', () => {
    useOfflineStatus.setState({ rejected: 3 })
    show()
    expect(screen.getByRole('link', { name: '3 ventes à traiter' })).toBeInTheDocument()
  })

  it('shows why sending is blocked', () => {
    useOfflineStatus.setState({ pending: 2, blocked: 'accès au dépôt refusé' })
    show()
    expect(screen.getByText("Envoi bloqué : accès au dépôt refusé. Prévenez le gérant.")).toBeInTheDocument()
  })

  it('logout_blocked_while_pending', () => {
    expect(pendingBlockReason(0)).toBeNull()
    expect(pendingBlockReason(1)).toBe("1 vente en attente d'envoi")
    expect(pendingBlockReason(4)).toBe("4 ventes en attente d'envoi")
  })

  it('logout_blocked_by_sales_pending_in_another_depot', () => {
    expect(logoutBlockReason(0, 0)).toBeNull()
    expect(logoutBlockReason(2, 1)).toBe("2 ventes en attente d'envoi")
    expect(logoutBlockReason(0, 3)).toBe(
      "3 ventes en attente d'envoi dans un autre dépôt : sélectionnez-le pour les envoyer",
    )
  })
})
