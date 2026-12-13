import { useQueryClient } from '@tanstack/react-query'
import clsx from 'clsx'
import {
  BookOpen,
  Boxes,
  ChevronDown,
  ChevronsUpDown,
  Ellipsis,
  Factory,
  FileText,
  FileUp,
  KeyRound,
  Landmark,
  LayoutDashboard,
  LogOut,
  Package,
  ReceiptText,
  HandCoins,
  ScrollText,
  Settings,
  ShoppingCart,
  Store,
  Truck,
  Users,
  Wallet,
} from 'lucide-react'
import { DropdownMenu, Select } from 'radix-ui'
import { useEffect } from 'react'
import { NavLink, Outlet, useLocation, useNavigate } from 'react-router'
import { useCurrencySync, useDepots, useMe, useResetRequests, useUsers } from '../api/queries'
import { getDevice } from '../features/offline/device'
import { logoutBlockReason, pendingBlockReason } from '../features/offline/guards'
import { OfflineStatus } from '../features/offline/OfflineStatus'
import { clearUserData } from '../features/offline/outbox'
import { useOffline, useOfflineEngine } from '../features/offline/useOffline'
import { useCart } from '../features/pos/cart'
import { isAdmin, isManager, useAuth } from '../stores/auth'

const ROLE_LABEL = { admin: 'Admin', superuser: 'Superuser', staff: 'Vendeur' } as const

type Group = 'sell' | 'stock' | 'manage'
const GROUPS: { id: Group; label: string }[] = [
  { id: 'sell', label: 'Vendre' },
  { id: 'stock', label: 'Stock et achats' },
  { id: 'manage', label: 'Pilotage' },
]

type NavItem = {
  to: string
  label: string
  short?: string
  icon: typeof Wallet
  end: boolean
  group: Group
  /** Éléments en attente (inscriptions, demandes de mot de passe). */
  badge?: number
}

/** Ordre = priorité sur mobile (les 4 premières entrées restent visibles). */
function useNav(): NavItem[] {
  const user = useAuth((s) => s.user)
  const manager = isManager(user)
  const admin = isAdmin(user)
  const pending = useUsers(admin).data?.filter((u) => u.pending_approval).length ?? 0
  const requests = useResetRequests(admin).data?.length ?? 0
  return [
    ...(manager
      ? [{ to: '/', label: 'Tableau de bord', short: 'Accueil', icon: LayoutDashboard, end: true, group: 'manage' as const }]
      : []),
    { to: '/pos', label: 'Vente', icon: ShoppingCart, end: true, group: 'sell' },
    { to: '/sales', label: 'Ventes', icon: ReceiptText, end: false, group: 'sell' },
    { to: '/cash', label: 'Ma caisse', icon: Wallet, end: false, group: 'sell' },
    { to: '/customers', label: 'Clients', icon: Users, end: false, group: 'sell' },
    { to: '/stock', label: 'Stock', icon: Boxes, end: false, group: 'stock' },
    { to: '/quotes', label: 'Devis', icon: FileText, end: false, group: 'sell' },
    ...(manager
      ? ([
          { to: '/purchases', label: 'Achats', icon: Truck, end: false, group: 'stock' },
          { to: '/suppliers', label: 'Fournisseurs', icon: Factory, end: false, group: 'stock' },
          { to: '/catalog', label: 'Catalogue', icon: Package, end: false, group: 'stock' },
          { to: '/treasury', label: 'Trésorerie', icon: Landmark, end: false, group: 'manage' },
          { to: '/commissions', label: 'Commissions', icon: HandCoins, end: false, group: 'manage' },
          { to: '/audit', label: "Journal d'audit", icon: ScrollText, end: false, group: 'manage' },
        ] as NavItem[])
      : []),
    ...(admin
      ? ([
          { to: '/accounting', label: 'Comptabilité', icon: BookOpen, end: false, group: 'manage' },
          { to: '/admin', label: 'Administration', icon: Settings, end: false, group: 'manage', badge: pending + requests },
          { to: '/imports', label: 'Reprise des données', icon: FileUp, end: false, group: 'manage' },
        ] as NavItem[])
      : []),
  ]
}

const MOBILE_MAX = 5
const menuPanel = 'z-50 min-w-52 rounded-xl border border-slate-200 bg-white p-1 shadow-lg shadow-brand-950/10'
const menuItem =
  'flex min-h-10 cursor-pointer items-center gap-2 rounded-lg px-3 text-sm outline-none data-highlighted:bg-slate-100'

function initials(name: string) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase())
    .join('')
}

function BrandMark({ className }: { className?: string }) {
  return (
    <span className={clsx('inline-flex items-center gap-2 font-extrabold tracking-tight', className)}>
      <svg viewBox="0 0 24 24" className="size-6" aria-hidden>
        {/* Bouteille stylisée dans un casier. */}
        <rect x="2" y="12" width="20" height="10" rx="2.5" fill="currentColor" opacity="0.28" />
        <path
          d="M10 2h4v4.2c1.8.9 3 2.7 3 4.8v9.5a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 7 20.5V11c0-2.1 1.2-3.9 3-4.8V2Z"
          fill="currentColor"
        />
      </svg>
      GStock27
    </span>
  )
}

/** Barre du bas : 5 entrées max, le surplus dans « Plus ». */
function MobileNav({ nav }: { nav: NavItem[] }) {
  const { pathname } = useLocation()
  const navigate = useNavigate()
  const overflow = nav.length > MOBILE_MAX
  const shown = overflow ? nav.slice(0, MOBILE_MAX - 1) : nav
  const more = overflow ? nav.slice(MOBILE_MAX - 1) : []
  const moreActive = more.some((n) => pathname.startsWith(n.to))
  const item = 'relative flex min-w-0 flex-1 flex-col items-center gap-1 pt-2.5 pb-2 text-[11px] font-semibold'
  const bar = 'absolute inset-x-4 top-0 h-0.5 rounded-full bg-brand-600'
  return (
    <nav
      aria-label="Navigation mobile"
      className="fixed inset-x-0 bottom-0 z-30 flex border-t border-slate-200 bg-white/95 pb-[env(safe-area-inset-bottom)] backdrop-blur md:hidden print:hidden"
    >
      {shown.map(({ to, label, short, icon: Icon, end }) => (
        <NavLink
          key={to}
          to={to}
          end={end}
          aria-label={label}
          className={({ isActive }) => clsx(item, isActive ? 'text-brand-700' : 'text-slate-500')}
        >
          {({ isActive }) => (
            <>
              {isActive && <span className={bar} aria-hidden />}
              <Icon className="size-5" aria-hidden />
              <span className="truncate">{short ?? label}</span>
            </>
          )}
        </NavLink>
      ))}
      {overflow && (
        <DropdownMenu.Root>
          <DropdownMenu.Trigger className={clsx(item, moreActive ? 'text-brand-700' : 'text-slate-500')}>
            {moreActive && <span className={bar} aria-hidden />}
            <Ellipsis className="size-5" aria-hidden />
            <span>Plus</span>
          </DropdownMenu.Trigger>
          <DropdownMenu.Portal>
            <DropdownMenu.Content side="top" align="end" sideOffset={8} className={menuPanel}>
              {more.map(({ to, label, icon: Icon }) => (
                <DropdownMenu.Item
                  key={to}
                  onSelect={() => navigate(to)}
                  className={clsx(menuItem, 'min-h-11', pathname.startsWith(to) && 'font-semibold text-brand-700')}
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

/** Dépôt courant : étiquette dans la barre latérale (`panel`), sélecteur compact en en-tête mobile. */
function DepotSelect({ variant }: { variant: 'panel' | 'compact' }) {
  const { data: depots } = useDepots()
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const setDepot = useAuth((s) => s.setDepot)
  const blocked = pendingBlockReason(useOffline().pending)
  const allowed = (depots ?? []).filter(
    (d) => !user || user.depot_ids.length === 0 || user.depot_ids.includes(d.id),
  )
  const current = allowed.find((d) => d.id === depotId)

  useEffect(() => {
    if (allowed.length > 0 && !allowed.some((d) => d.id === depotId)) setDepot(allowed[0].id)
  }, [allowed, depotId, setDepot])

  if (allowed.length === 0) return null
  const single = allowed.length === 1
  return (
    <Select.Root value={depotId ?? ''} onValueChange={setDepot} disabled={single || blocked !== null}>
      <Select.Trigger
        aria-label={current ? `Dépôt : ${current.code} — ${current.name}` : 'Dépôt'}
        className={clsx(
          'outline-none focus-visible:ring-2 disabled:cursor-default',
          variant === 'panel'
            ? 'group flex w-full items-center gap-3 rounded-xl bg-white/[0.07] p-3 text-left ring-white/40 ring-inset enabled:hover:bg-white/[0.11]'
            : 'inline-flex min-h-10 max-w-44 items-center gap-2 rounded-lg border border-slate-200 bg-white px-3 text-sm font-semibold ring-brand-500',
        )}
      >
        {variant === 'panel' ? (
          <>
            <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-brand-300 text-brand-950">
              <Store className="size-5" aria-hidden />
            </span>
            <span className="min-w-0 flex-1">
              <span className="block text-base leading-tight font-extrabold tracking-wide text-white">
                {current?.code ?? '—'}
              </span>
              <span className="block truncate text-xs text-brand-200">{current?.name ?? 'Choisir un dépôt'}</span>
            </span>
            {!single && <ChevronsUpDown className="size-4 shrink-0 text-brand-300" aria-hidden />}
          </>
        ) : (
          <>
            <Store className="size-4 shrink-0 text-brand-600" aria-hidden />
            <span className="truncate">{current?.code ?? 'Dépôt'}</span>
            {!single && <ChevronDown className="size-4 shrink-0 text-slate-400" aria-hidden />}
          </>
        )}
      </Select.Trigger>
      <Select.Portal>
        <Select.Content
          position="popper"
          sideOffset={6}
          className={clsx(menuPanel, 'w-(--radix-select-trigger-width) min-w-60')}
        >
          <Select.Viewport>
            {allowed.map((d) => (
              <Select.Item
                key={d.id}
                value={d.id}
                className="flex cursor-pointer flex-col rounded-lg px-3 py-2 outline-none data-highlighted:bg-brand-50 data-[state=checked]:bg-brand-50"
              >
                <Select.ItemText>
                  <span className="text-sm font-bold text-slate-900">{d.code}</span>
                </Select.ItemText>
                <span className="text-xs text-slate-500">{d.name}</span>
              </Select.Item>
            ))}
          </Select.Viewport>
        </Select.Content>
      </Select.Portal>
    </Select.Root>
  )
}

function UserMenu({ variant }: { variant: 'panel' | 'compact' }) {
  const user = useAuth((s) => s.user)
  const logout = useAuth((s) => s.logout)
  const qc = useQueryClient()
  const navigate = useNavigate()
  const { pending, pendingElsewhere } = useOffline()
  const blocked = logoutBlockReason(pending, pendingElsewhere)
  if (!user) return null
  const cashier = getDevice().isCashier
  const avatar = (
    <span
      className={clsx(
        'grid size-9 shrink-0 place-items-center rounded-full text-xs font-bold',
        variant === 'panel' ? 'bg-white/10 text-white' : 'bg-brand-100 text-brand-800',
      )}
      aria-hidden
    >
      {initials(user.full_name) || '?'}
    </span>
  )
  return (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger
        aria-label={`Compte : ${user.full_name}`}
        className={clsx(
          'outline-none focus-visible:ring-2',
          variant === 'panel'
            ? 'flex w-full items-center gap-3 rounded-xl p-2 text-left ring-white/40 hover:bg-white/[0.07]'
            : 'inline-flex items-center rounded-full ring-brand-500',
        )}
      >
        {avatar}
        {variant === 'panel' && (
          <>
            <span className="min-w-0 flex-1">
              <span className="block truncate text-sm font-semibold text-white">{user.full_name}</span>
              <span className="block text-xs text-brand-300">{ROLE_LABEL[user.role]}</span>
            </span>
            <ChevronsUpDown className="size-4 shrink-0 text-brand-300" aria-hidden />
          </>
        )}
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          side={variant === 'panel' ? 'top' : 'bottom'}
          align={variant === 'panel' ? 'start' : 'end'}
          sideOffset={6}
          className={menuPanel}
        >
          <div className="px-3 py-2">
            <div className="text-sm font-semibold text-slate-900">{user.full_name}</div>
            <div className="text-xs text-slate-500">
              {user.username}, {ROLE_LABEL[user.role]}
            </div>
          </div>
          <DropdownMenu.Separator className="my-1 h-px bg-slate-100" />
          <DropdownMenu.Item onSelect={() => navigate('/account')} className={menuItem}>
            <KeyRound className="size-4 text-slate-500" aria-hidden />
            Mon compte
          </DropdownMenu.Item>
          <DropdownMenu.Item
            disabled={blocked !== null}
            onSelect={() => {
              // File vide : on efface aussi l'instantané local (noms et téléphones clients).
              void clearUserData(user.id).then((cleared) => {
                if (!cleared) return
                logout()
                useCart.getState().clear()
                qc.clear()
              })
            }}
            className={clsx(menuItem, 'data-highlighted:bg-red-50 data-highlighted:text-red-700 data-disabled:opacity-50')}
          >
            <LogOut className="size-4" aria-hidden />
            {cashier ? 'Fin de service' : 'Se déconnecter'}
          </DropdownMenu.Item>
          {blocked && (
            <p className="px-3 pb-2 text-xs text-amber-700">
              {pending > 0 ? `${blocked} : reconnectez-vous au réseau.` : `${blocked}.`}
            </p>
          )}
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  )
}

function Sidebar({ nav }: { nav: NavItem[] }) {
  const link = ({ isActive }: { isActive: boolean }) =>
    clsx(
      'relative flex min-h-9 items-center gap-3 rounded-lg px-3 text-sm font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-white/40',
      isActive ? 'bg-white text-brand-900 shadow-sm' : 'text-brand-100/80 hover:bg-white/[0.07] hover:text-white',
    )
  return (
    <aside className="hidden w-64 shrink-0 flex-col bg-brand-950 md:flex print:hidden">
      <div className="px-5 pt-5 pb-4 text-white">
        <BrandMark className="text-lg" />
      </div>
      <div className="px-3">
        <DepotSelect variant="panel" />
      </div>
      <nav className="mt-4 flex-1 space-y-5 overflow-y-auto px-3 pb-4" aria-label="Navigation principale">
        {GROUPS.map((g) => {
          const items = nav.filter((n) => n.group === g.id)
          if (items.length === 0) return null
          return (
            <div key={g.id} role="group" aria-labelledby={`nav-${g.id}`}>
              <div id={`nav-${g.id}`} className="mb-1 px-3 text-xs font-semibold text-brand-300/80">
                {g.label}
              </div>
              <div className="flex flex-col gap-0.5">
                {items.map(({ to, label, icon: Icon, end, badge }) => (
                  <NavLink key={to} to={to} end={end} className={link}>
                    {({ isActive }) => (
                      <>
                        <Icon className={clsx('size-4', isActive ? 'text-brand-600' : 'opacity-80')} aria-hidden />
                        {label}
                        {!!badge && (
                          <span
                            className="ml-auto min-w-5 rounded-full bg-amber-300 px-1.5 text-center text-xs leading-5 font-bold text-brand-950"
                            aria-label={`${badge} en attente`}
                          >
                            {badge}
                          </span>
                        )}
                      </>
                    )}
                  </NavLink>
                ))}
              </div>
            </div>
          )
        })}
      </nav>
      <div className="border-t border-white/10 p-3">
        <UserMenu variant="panel" />
      </div>
    </aside>
  )
}

export function Layout() {
  useMe() // rafraîchit rôle et dépôts autorisés
  useCurrencySync() // devise de l'installation
  useOfflineEngine() // envoi des ventes hors ligne et instantané de la caisse
  const nav = useNav()
  return (
    <div className="flex h-full flex-col md:flex-row">
      <Sidebar nav={nav} />
      <div className="flex min-w-0 flex-1 flex-col">
        <header className="flex items-center gap-2 border-b border-slate-200 bg-white px-3 py-2 md:hidden print:hidden">
          <BrandMark className="text-base text-brand-800" />
          <div className="ml-auto flex items-center gap-2">
            <DepotSelect variant="compact" />
            <UserMenu variant="compact" />
          </div>
        </header>
        <main className="flex-1 overflow-y-auto p-3 pb-24 md:px-8 md:py-7">
          <div className="mx-auto w-full max-w-7xl">
            <OfflineStatus className="mb-3 justify-end print:hidden" />
            <Outlet />
          </div>
        </main>
        {/* Navigation mobile (caisse rapide au pouce). */}
        <MobileNav nav={nav} />
      </div>
    </div>
  )
}
