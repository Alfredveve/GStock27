import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { api } from '../lib/api'
import { useAuth } from '../stores/auth'
import type { Dashboard, Depot, LoginResponse, Me, Page, SalesReport } from './types'

export const keys = {
  me: ['me'] as const,
  depots: ['depots'] as const,
  dashboard: (depotId: string, from?: string, to?: string) =>
    ['dashboard', depotId, from, to] as const,
  salesReport: (depotId: string, groupBy: string, from?: string, to?: string) =>
    ['reports', 'sales', depotId, groupBy, from, to] as const,
}

/** Fuseau du navigateur : jours des rapports et « aujourd'hui » du tableau de bord. */
export const browserTz = Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'

export function useLogin() {
  const login = useAuth((s) => s.login)
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (v: { username: string; password: string }) =>
      api.post<LoginResponse>('/auth/login', v),
    onSuccess: (r) => {
      qc.clear()
      login(r.access_token, r.expires_in, r.user)
    },
  })
}

export function useMe() {
  const setUser = useAuth((s) => s.setUser)
  return useQuery({
    queryKey: keys.me,
    queryFn: async () => {
      const me = await api.get<Me>('/auth/me')
      setUser(me)
      return me
    },
    staleTime: 60_000,
  })
}

export function useDepots() {
  return useQuery({
    queryKey: keys.depots,
    queryFn: () => api.get<Page<Depot>>('/depots', { limit: 200 }),
    select: (p) => p.items.filter((d) => d.is_active),
    staleTime: 5 * 60_000,
  })
}

export function useDashboard(depotId: string | null, from?: string, to?: string) {
  return useQuery({
    queryKey: keys.dashboard(depotId ?? '', from, to),
    queryFn: () =>
      api.get<Dashboard>(`/depots/${depotId}/dashboard`, { from, to, tz: browserTz }),
    enabled: !!depotId,
    placeholderData: keepPreviousData,
    refetchInterval: 60_000,
  })
}

export function useSalesReport(
  depotId: string | null,
  groupBy: 'day' | 'product' | 'seller',
  from?: string,
  to?: string,
) {
  return useQuery({
    queryKey: keys.salesReport(depotId ?? '', groupBy, from, to),
    queryFn: () =>
      api.get<SalesReport>(`/depots/${depotId}/reports/sales`, {
        group_by: groupBy,
        from,
        to,
        tz: browserTz,
      }),
    enabled: !!depotId,
    placeholderData: keepPreviousData,
  })
}
