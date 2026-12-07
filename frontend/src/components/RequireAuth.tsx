import { Navigate, Outlet, useLocation } from 'react-router'
import { isAuthenticated, useAuth } from '../stores/auth'

export function RequireAuth() {
  const ok = useAuth(isAuthenticated)
  const location = useLocation()
  if (!ok) return <Navigate to="/login" replace state={{ from: location.pathname }} />
  return <Outlet />
}
