import { useQueryClient } from '@tanstack/react-query'
import clsx from 'clsx'
import { ChevronDown, Ellipsis, FileText, KeyRound, LayoutDashboard, LogOut, Package, ReceiptText, Boxes, Truck, Factory, ScrollText, Settings, ShoppingCart, Store, User, Users, Wallet } from 'lucide-react'
import { DropdownMenu, Select } from 'radix-ui'
import { useEffect } from 'react'
import { NavLink, Outlet, useLocation, useNavigate } from 'react-router'
import { useDepots, useMe } from '../api/queries'
import { useCart } from '../features/pos/cart'
import { isAdmin, isManager, useAuth } from '../stores/auth'

const ROLE_LABEL = { admin: 'Admin', superuser: 'Superuser', staff: 'Vendeur' } as const

function useNav() {
  const user = useAuth((s) => s.user)
  return [
    ...(isManager(user)
      ? [{ to: '/', label: 'Tableau de bord', short: 'Accueil', icon: LayoutDashboard, end: true }]
      : []),
    { to: '/pos', label: 'Vente', icon: ShoppingCart, end: true },
    { to: '/sales', label: 'Ventes', icon: ReceiptText, end: false },
    { to: '/cash', label: 'Ma caisse', icon: Wallet, end: false },
    { to: '/customers', label: 'Clients', icon: Users, end: false },
    { to: '/stock', label: 'Stock', icon: Boxes, end: false },
    { to: '/quotes', label: 'Devis', icon: FileText, end: false },
    ...(isManager(user)
      ? [
          { to: '/purchases', label: 'Achats', icon: Truck, end: false },
          { to: '/suppliers', label: 'Fournisseurs', icon: Factory, end: false },
          { to: '/catalog', label: 'Catalogue', icon: Package, end: false },
          { to: '/audit', label: "Journal d'audit", icon: ScrollText, end: false },
        ]
      : []),
    ...(isAdmin(user) ? [{ to: '/admin', label: 'Administration', icon: Settings, end: false }] : []),
  ] as { to: string; label: string; short?: string; icon: typeof Wallet; end: boolean }[]
}

type NavItem = ReturnType<typeof useNav>[number]
const MOBILE_MAX = 5

/** Barre du bas : 5 entrées max, le surplus dans « Plus ». */
function MobileNav({ nav }: { nav: NavItem[] }) {
  const { pathname } = useLocation()
  const navigate = useNavigate()
  const overflow = nav.length > MOBILE_MAX
  const shown = overflow ? nav.slice(0, MOBILE_MAX - 1) : nav
  const more = overflow ? nav.slice(MOBILE_MAX - 1) : []
  const moreActive = more.some((n) => pathname.startsWith(n.to))
  const item = 'flex min-w-0 flex-1 flex-col items-center gap-1 py-2 text-xs'
  return (
    <nav
      aria-label="Navigation mobile"
      className="fixed inset-x-0 bottom-0 flex border-t border-slate-200 bg-white md:hidden print:hidden"
    >
      {shown.map(({ to, label, short, icon: Icon, end }) => (
        <NavLink
          key={to}
          to={to}
          end={end ?? true}
          aria-label={label}
          className={({ isActive }) => clsx(item, isActive ? 'text-brand-700' : 'text-slate-500')}
        >
          <Icon className="size-5" aria-hidden />
          <span className="truncate">{short ?? label}</span>
        </NavLink>
      ))}
      {overflow && (
        <DropdownMenu.Root>
          <DropdownMenu.Trigger className={clsx(item, moreActive ? 'text-brand-700' : 'text-slate-500')}>
            <Ellipsis className="size-5" aria-hidden />
            <span>Plus</span>
          </DropdownMenu.Trigger>
          <DropdownMenu.Portal>
            <DropdownMenu.Content
              side="top"
              align="end"
              sideOffset={8}
              className="z-50 min-w-48 rounded-lg border border-slate-200 bg-white p-1 shadow-lg"
            >
              {more.map(({ to, label, icon: Icon }) => (
                <DropdownMenu.Item
                  key={to}
                  onSelect={() => navigate(to)}
                  className={clsx(
                    'flex min-h-11 cursor-pointer items-center gap-2 rounded-md px-3 text-sm outline-none data-highlighted:bg-slate-100',
                    pathname.startsWith(to) && 'text-brand-700',
                  )}
                >
                  <Icon className="size-4" aria-hidden /> {label}
                </DropdownMenu.Item>
              ))}
            </DropdownMenu.Content>
          </DropdownMenu.Portal>
        </DropdownMenu.Root>
      )}
    </nav>
  )
}

function DepotSelect() {
  const { data: depots } = useDepots()
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const setDepot = useAuth((s) => s.setDepot)
  const allowed = (depots ?? []).filter(
    (d) => !user || user.depot_ids.length === 0 || user.depot_ids.includes(d.id),
  )

  useEffect(() => {
    if (allowed.length > 0 && !allowed.some((d) => d.id === depotId)) setDepot(allowed[0].id)
  }, [allowed, depotId, setDepot])

  if (allowed.length === 0) return null
  return (
    <Select.Root value={depotId ?? ''} onValueChange={setDepot}>
      <Select.Trigger
        aria-label="Dépôt"
        className="inline-flex min-h-10 items-center gap-2 rounded-lg border border-slate-300 bg-white px-3 text-sm"
      >
        <Store className="size-4 text-slate-500" aria-hidden />
        <Select.Value placeholder="Dépôt" />
        <Select.Icon>
          <ChevronDown className="size-4 text-slate-500" />
        </Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Content
          position="popper"
          sideOffset={4}
          className="z-50 min-w-48 rounded-lg border border-slate-200 bg-white p-1 shadow-lg"
        >
          <Select.Viewport>
            {allowed.map((d) => (
              <Select.Item
                key={d.id}
                value={d.id}
                className="cursor-pointer rounded-md px-3 py-2 text-sm outline-none data-highlighted:bg-brand-50"
              >
                <Select.ItemText>
                  {d.code} — {d.name}
                </Select.ItemText>
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  )
}

function UserMenu() {
  const user = useAuth((s) => s.user)
  const logout = useAuth((s) => s.logout)
  const qc = useQueryClient()
  const navigate = useNavigate()
  if (!user) return null
  return (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger className="inline-flex min-h-10 items-center gap-2 rounded-lg px-2 text-sm hover:bg-slate-100">
        <User className="size-4" aria-hidden />
        <span className="hidden sm:inline">{user.full_name}</span>
        <ChevronDown className="size-4 text-slate-500" aria-hidden />
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={4}
          className="z-50 min-w-48 rounded-lg border border-slate-200 bg-white p-1 shadow-lg"
        >
          <div className="px-3 py-2 text-xs text-slate-500">
            {user.username} · {ROLE_LABEL[user.role]}
          </div>
          <DropdownMenu.Separator className="my-1 h-px bg-slate-200" />
          <DropdownMenu.Item
            onSelect={() => navigate('/account')}
            className="flex cursor-pointer items-center gap-2 rounded-md px-3 py-2 text-sm outline-none data-highlighted:bg-slate-100"
          >
            <KeyRound className="size-4" aria-hidden />
            Mon compte
          </DropdownMenu.Item>
          <DropdownMenu.Item
            onSelect={() => {
              logout()
              useCart.getState().clear()
              qc.clear()
            }}
            className="flex cursor-pointer items-center gap-2 rounded-md px-3 py-2 text-sm outline-none data-highlighted:bg-red-50 data-highlighted:text-red-700"
          >
            <LogOut className="size-4" aria-hidden />
            Se déconnecter
          </DropdownMenu.Item>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  )
}

export function Layout() {
  useMe() // rafraîchit rôle et dépôts autorisés
  const nav = useNav()
  const link = ({ isActive }: { isActive: boolean }) =>
    clsx(
      'flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium',
      isActive ? 'bg-brand-50 text-brand-700' : 'text-slate-600 hover:bg-slate-100',
    )
  return (
    <div className="flex h-full flex-col md:flex-row">
      <aside className="hidden w-56 print:hidden shrink-0 flex-col border-r border-slate-200 bg-white p-3 md:flex">
        <div className="mb-6 px-3 py-2 text-lg font-bold text-brand-700">GStock27</div>
        <nav className="flex flex-col gap-1" aria-label="Navigation principale">
          {nav.map(({ to, label, icon: Icon, end }) => (
            <NavLink key={to} to={to} end={end ?? true} className={link}>
              <Icon className="size-4" aria-hidden />
              {label}
            </NavLink>
          ))}
        </nav>
      </aside>
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="flex items-center justify-between gap-2 border-b print:hidden border-slate-200 bg-white px-3 py-2 md:px-6">
          <span className="font-bold text-brand-700 md:hidden">GStock27</span>
          <div className="ml-auto flex items-center gap-2">
            <DepotSelect />
            <UserMenu />
          </div>
        </header>
        <main className="flex-1 overflow-y-auto p-3 pb-20 md:p-6">
          <Outlet />
        </main>
        {/* Navigation mobile (caisse rapide au pouce). */}
        <MobileNav nav={nav} />
      </div>
    </div>
  )
}
