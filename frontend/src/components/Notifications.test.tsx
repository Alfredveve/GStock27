import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { ActivityMovement, AppNotification } from '../api/types'
import { NotificationBell } from './Notifications'

// Données des hooks et de l'état utilisateur, réglées par test.
const data = vi.hoisted(() => ({
  activity: [] as unknown[],
  users: [] as { pending_approval: boolean }[],
  resets: [] as unknown[],
  dashboard: undefined as undefined | { stock: { to_regularize: number; low_stock_count: number } },
  persisted: { unread_count: 0, items: [] as unknown[], limit: 50, offset: 0 },
  pending: 0,
  rejected: 0,
  role: 'Admin' as 'Admin' | 'Staff',
}))

const markRead = vi.hoisted(() => vi.fn())
const markAllRead = vi.hoisted(() => vi.fn())

vi.mock('../api/queries', () => ({
  useStockActivity: () => ({ data: { items: data.activity }, isSuccess: true }),
  useUsers: (enabled = true) => ({ data: enabled ? data.users : undefined }),
  useResetRequests: (enabled = true) => ({ data: enabled ? data.resets : undefined }),
  useDashboard: (depotId: string | null) => ({ data: depotId ? data.dashboard : undefined }),
  useNotifications: () => ({ data: data.persisted }),
  useMarkNotificationRead: () => ({ mutate: markRead }),
  useMarkAllNotificationsRead: () => ({ mutate: markAllRead }),
}))

vi.mock('../features/offline/useOffline', () => ({
  useOffline: () => ({ pending: data.pending, rejected: data.rejected }),
}))

vi.mock('../stores/auth', () => {
  const user = () => ({ id: 'u1', role: data.role })
  return {
    useAuth: (sel: (s: { user: unknown; depotId: string }) => unknown) => sel({ user: user(), depotId: 'd1' }),
    isAdmin: () => data.role === 'Admin',
    isManager: () => data.role === 'Admin',
  }
})

const SEEN_KEY = 'gstock27-activity-seen:u1'

function movement(i: number, at: string): ActivityMovement {
  return {
    id: i,
    operation_id: `op-${i}`,
    product_id: `p-${i}`,
    packaging_id: `k-${i}`,
    movement_type: 'sale',
    quantity: -1,
    quantity_base: -1,
    value_delta: '0',
    reference_type: null,
    reference_id: null,
    reason: null,
    created_at: at,
    product_name: `Produit ${i}`,
    packaging_name: 'Bouteille',
    user_name: 'Vendeur',
    depot_id: 'd1',
    depot_code: 'D1',
    depot_name: 'Dépôt 1',
  }
}

/** `n` opérations distinctes, la plus récente en premier. */
function operations(n: number): ActivityMovement[] {
  return Array.from({ length: n }, (_, i) =>
    movement(i + 1, new Date(Date.UTC(2026, 11, 25, 12, 0, 0) - i * 60_000).toISOString()),
  )
}

function alert(over: Partial<AppNotification> & { id: string }): AppNotification {
  return {
    depot_id: 'd1',
    kind: 'low_stock',
    title: 'Stock faible',
    message: '« Bière » : 2 unité(s) de base restante(s), seuil d’alerte 5.',
    link: '/stock',
    read_at: null,
    created_at: new Date(Date.UTC(2026, 11, 25, 11, 0, 0)).toISOString(),
    ...over,
  }
}

/** Relance client : le seul type d'alerte persistée affiché dans la cloche. */
function relance(over: Partial<AppNotification> & { id: string }): AppNotification {
  return alert({
    kind: 'overdue_receivable',
    title: 'Relance client',
    message: '« Client » (C1) : 500 en retard ; échéance la plus ancienne le 2026-11-01.',
    link: '/customers/c1',
    ...over,
  })
}

const show = () =>
  render(
    <MemoryRouter>
      <NotificationBell />
    </MemoryRouter>,
  )

beforeEach(() => {
  localStorage.clear()
  markRead.mockClear()
  markAllRead.mockClear()
  data.activity = []
  data.users = []
  data.resets = []
  data.dashboard = undefined
  data.persisted = { unread_count: 0, items: [], limit: 50, offset: 0 }
  data.pending = 0
  data.rejected = 0
  data.role = 'Admin'
})

afterEach(cleanup)

describe('NotificationBell', () => {
  it('shows no badge on the first visit, even with existing history', () => {
    data.activity = operations(3)
    show()
    expect(screen.getByRole('button', { name: 'Notifications' })).toBeInTheDocument()
  })

  it('counts every unseen operation and lists all of them, beyond the 10 most recent', () => {
    // Dernier passage il y a longtemps : 15 opérations sont nouvelles.
    localStorage.setItem(SEEN_KEY, '2026-01-01T00:00:00.000Z')
    data.activity = operations(15)
    show()

    const trigger = screen.getByRole('button', { name: 'Notifications (15 nouveautés)' })
    expect(trigger).toHaveTextContent('15')

    fireEvent.click(trigger)
    const recent = screen.getByRole('region', { name: 'Activité récente' })
    expect(within(recent).getAllByText('nouveau')).toHaveLength(15)
    expect(within(recent).getAllByRole('listitem')).toHaveLength(15)
  })

  it('keeps the 10 most recent operations when nothing is new', () => {
    localStorage.setItem(SEEN_KEY, new Date(Date.UTC(2026, 11, 25, 13, 0, 0)).toISOString())
    data.activity = operations(12)
    show()

    expect(screen.getByRole('button', { name: 'Notifications' })).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Notifications' }))
    const recent = screen.getByRole('region', { name: 'Activité récente' })
    expect(within(recent).getAllByRole('listitem')).toHaveLength(10)
    expect(within(recent).queryByText('nouveau')).toBeNull()
  })

  it('adds the admin points to handle to the badge', () => {
    data.users = [{ pending_approval: true }, { pending_approval: false }]
    data.resets = [{}]
    show()

    expect(screen.getByRole('button', { name: 'Notifications (2 nouveautés)' })).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Notifications (2 nouveautés)' }))
    const todo = screen.getByRole('region', { name: 'À traiter' })
    expect(within(todo).getByText('1 inscription à valider')).toBeInTheDocument()
    expect(within(todo).getByText('1 demande de mot de passe')).toBeInTheDocument()
  })

  it('shows stock and offline points to a manager', () => {
    data.role = 'Admin'
    data.dashboard = { stock: { to_regularize: 2, low_stock_count: 1 } }
    data.pending = 3
    data.rejected = 1
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications (4 nouveautés)' }))
    const todo = screen.getByRole('region', { name: 'À traiter' })
    expect(within(todo).getByText('1 vente hors ligne refusée à traiter')).toBeInTheDocument()
    expect(within(todo).getByText('2 produits à régulariser (vendu sans stock)')).toBeInTheDocument()
    expect(within(todo).getByText("1 produit sous le seuil d'alerte")).toBeInTheDocument()
    expect(within(todo).getByText("3 ventes en attente d'envoi")).toBeInTheDocument()
  })

  it('hides manager-only points from staff', () => {
    data.role = 'Staff'
    data.users = [{ pending_approval: true }]
    data.dashboard = { stock: { to_regularize: 2, low_stock_count: 0 } }
    show()
    expect(screen.getByRole('button', { name: 'Notifications' })).toBeInTheDocument()
  })

  it('adds unread relances to the badge and lists them', () => {
    data.persisted = {
      unread_count: 2,
      items: [
        relance({ id: 'a1' }),
        relance({ id: 'a2', title: 'Relance lue', read_at: '2026-12-24T08:00:00.000Z' }),
      ],
      limit: 50,
      offset: 0,
    }
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications (1 nouveauté)' }))
    const alerts = screen.getByRole('region', { name: 'Alertes' })
    expect(within(alerts).getAllByText('Relance client')).toHaveLength(1)
    expect(within(alerts).getByText('Relance lue')).toBeInTheDocument()
    expect(within(alerts).getByRole('button', { name: 'Tout marquer comme lu' })).toBeInTheDocument()
  })

  it('leaves low-stock alerts to the stock point, neither listed nor counted twice', () => {
    data.persisted = { unread_count: 1, items: [alert({ id: 'a1' })], limit: 50, offset: 0 }
    data.dashboard = { stock: { to_regularize: 0, low_stock_count: 1 } }
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications (1 nouveauté)' }))
    expect(screen.queryByRole('region', { name: 'Alertes' })).toBeNull()
    expect(screen.getByRole('region', { name: 'À traiter' })).toHaveTextContent("1 produit sous le seuil d'alerte")
  })

  it('marks an unread alert as read when it is opened', () => {
    data.persisted = { unread_count: 1, items: [relance({ id: 'a1' })], limit: 50, offset: 0 }
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications (1 nouveauté)' }))
    fireEvent.click(within(screen.getByRole('region', { name: 'Alertes' })).getByText('Relance client'))
    expect(markRead).toHaveBeenCalledWith('a1')
  })

  it('does not mark an already read alert again', () => {
    data.persisted = {
      unread_count: 0,
      items: [relance({ id: 'a1', read_at: '2026-12-24T08:00:00.000Z', link: null })],
      limit: 50,
      offset: 0,
    }
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications' }))
    fireEvent.click(within(screen.getByRole('region', { name: 'Alertes' })).getByText('Relance client'))
    expect(markRead).not.toHaveBeenCalled()
    expect(screen.queryByRole('button', { name: 'Tout marquer comme lu' })).toBeNull()
  })

  it('marks all alerts as read from the section header', () => {
    data.persisted = { unread_count: 1, items: [relance({ id: 'a1' })], limit: 50, offset: 0 }
    show()

    fireEvent.click(screen.getByRole('button', { name: 'Notifications (1 nouveauté)' }))
    fireEvent.click(screen.getByRole('button', { name: 'Tout marquer comme lu' }))
    expect(markAllRead).toHaveBeenCalledTimes(1)
  })
})
