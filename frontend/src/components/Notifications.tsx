import clsx from 'clsx'
import { AlertTriangle, ArrowRightLeft, Bell, ClipboardList, CloudOff, KeyRound, PackageMinus, PackagePlus, RotateCcw, ShoppingCart, SlidersHorizontal, UserPlus } from 'lucide-react'
import { Popover } from 'radix-ui'
import { useCallback, useEffect, useState, useSyncExternalStore } from 'react'
import { Link } from 'react-router'
import {
  useDashboard,
  useMarkAllNotificationsRead,
  useMarkNotificationRead,
  useNotifications,
  useResetRequests,
  useStockActivity,
  useUsers,
} from '../api/queries'
import type { AppNotification, StockMovementType } from '../api/types'
import { ago, groupActivity, productsText, unseen, type Activity } from '../features/notifications/activity'
import { useOffline } from '../features/offline/useOffline'
import { isAdmin, isManager, useAuth } from '../stores/auth'

type Notice = { key: string; to: string; icon: typeof Bell; text: string; tone: 'red' | 'amber' | 'brand' }

/** Points d'attention de l'utilisateur, tirés des données déjà disponibles (aucun nouvel appel serveur). */
function useNotices(): Notice[] {
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const admin = isAdmin(user)
  const manager = isManager(user)
  const registrations = useUsers(admin).data?.filter((u) => u.pending_approval).length ?? 0
  const resets = useResetRequests(admin).data?.length ?? 0
  const stock = useDashboard(manager ? depotId : null).data?.stock
  const { pending, rejected } = useOffline()
  const plural = (n: number, one: string, many: string) => `${n} ${n > 1 ? many : one}`
  const out: Notice[] = []
  if (rejected > 0)
    out.push({
      key: 'rejected',
      to: '/offline/rejected',
      icon: AlertTriangle,
      tone: 'red',
      text: `${plural(rejected, 'vente hors ligne refusée', 'ventes hors ligne refusées')} à traiter`,
    })
  if (stock && stock.to_regularize > 0)
    out.push({
      key: 'regularize',
      to: '/stock?filter=regularize',
      icon: AlertTriangle,
      tone: 'red',
      text: `${plural(stock.to_regularize, 'produit', 'produits')} à régulariser (vendu sans stock)`,
    })
  if (registrations > 0)
    out.push({
      key: 'registrations',
      to: '/admin',
      icon: UserPlus,
      tone: 'brand',
      text: `${plural(registrations, 'inscription', 'inscriptions')} à valider`,
    })
  if (resets > 0)
    out.push({
      key: 'resets',
      to: '/admin',
      icon: KeyRound,
      tone: 'brand',
      text: `${plural(resets, 'demande', 'demandes')} de mot de passe`,
    })
  if (stock && stock.low_stock_count > 0)
    out.push({
      key: 'low',
      to: '/stock?filter=low',
      icon: PackageMinus,
      tone: 'amber',
      text: `${plural(stock.low_stock_count, 'produit', 'produits')} sous le seuil d'alerte`,
    })
  if (pending > 0)
    out.push({
      key: 'pending',
      to: '/pos',
      icon: CloudOff,
      tone: 'amber',
      text: `${plural(pending, 'vente', 'ventes')} en attente d'envoi`,
    })
  return out
}

const toneCls = {
  red: 'bg-red-50 text-red-700',
  amber: 'bg-amber-50 text-amber-700',
  brand: 'bg-brand-50 text-brand-700',
}

const ACTIVITY_ICON: Record<StockMovementType, typeof Bell> = {
  sale: ShoppingCart,
  sale_cancel: RotateCcw,
  sale_return: RotateCcw,
  receipt: PackagePlus,
  transfer_in: ArrowRightLeft,
  transfer_out: ArrowRightLeft,
  inventory: ClipboardList,
  adjustment: SlidersHorizontal,
  unpack: PackagePlus,
}

/** Dernier passage dans la cloche, par utilisateur (appareil courant), tous dépôts confondus. */
function useLastSeen(userId: string | undefined) {
  const key = userId ? `gstock27-activity-seen:${userId}` : null
  const subscribe = useCallback((cb: () => void) => {
    window.addEventListener('storage', cb)
    window.addEventListener('gstock27-activity-seen', cb)
    return () => {
      window.removeEventListener('storage', cb)
      window.removeEventListener('gstock27-activity-seen', cb)
    }
  }, [])
  const value = useSyncExternalStore(subscribe, () => (key ? localStorage.getItem(key) : null))
  const mark = useCallback(
    (at: string) => {
      if (!key) return
      localStorage.setItem(key, at)
      window.dispatchEvent(new Event('gstock27-activity-seen'))
    },
    [key],
  )
  return [value, mark] as const
}

function useActivity() {
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const q = useStockActivity(!!user)
  const activities = groupActivity(q.data?.items ?? [], depotId)
  const [lastSeen, mark] = useLastSeen(user?.id)
  const fresh = unseen(activities, lastSeen)
  // Premier passage sur cet appareil : la référence devient l'activité la plus récente
  // (l'historique existant n'est pas présenté comme nouveau).
  const newest = activities[0]?.at
  const ready = q.isSuccess
  useEffect(() => {
    if (ready && lastSeen === null) mark(newest ?? new Date().toISOString())
  }, [ready, lastSeen, newest, mark])
  const multiDepot = new Set(activities.map((a) => a.depotId)).size > 1 || activities.some((a) => a.depotId !== depotId)
  return { activities, fresh, mark, multiDepot }
}

function ActivityRow({
  a,
  isNew,
  showDepot,
  onPick,
}: {
  a: Activity
  isNew: boolean
  showDepot: boolean
  onPick: () => void
}) {
  const Icon = ACTIVITY_ICON[a.type] ?? Bell
  const body = (
    <>
      <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-slate-100 text-slate-600">
        <Icon className="size-4" aria-hidden />
      </span>
      <span className="min-w-0 flex-1">
        <span className="flex items-center gap-2 font-medium">
          {a.label}
          {showDepot && (
            <span
              title={a.depotName}
              className="rounded border border-slate-200 px-1 text-[0.6875rem] font-semibold text-slate-600"
            >
              {a.depotCode}
            </span>
          )}
          {isNew && (
            <span className="rounded-full bg-brand-50 px-1.5 text-[0.6875rem] font-semibold text-brand-700">nouveau</span>
          )}
        </span>
        <span className="block truncate text-slate-600">{productsText(a.products)}</span>
        <span className="block text-xs text-slate-500">
          {ago(a.at)}
          {a.user && ` · ${a.user}`}
        </span>
      </span>
    </>
  )
  const cls = 'flex items-start gap-3 rounded-lg px-3 py-2.5 text-sm'
  return (
    <li>
      {a.to ? (
        <Link to={a.to} onClick={onPick} className={clsx(cls, 'outline-none hover:bg-slate-50 focus-visible:bg-slate-100')}>
          {body}
        </Link>
      ) : (
        <div className={cls}>{body}</div>
      )}
    </li>
  )
}

/**
 * Notification persistée (alerte stock faible, relance client). Un clic la marque lue ; si elle a
 * un lien, il ouvre la page et ferme le panneau.
 */
function PersistedRow({ n, onPick }: { n: AppNotification; onPick: () => void }) {
  const markRead = useMarkNotificationRead()
  const unread = n.read_at === null
  const onClick = () => {
    if (unread) markRead.mutate(n.id)
  }
  const body = (
    <>
      <span
        aria-hidden
        className={clsx('mt-1.5 size-2 shrink-0 rounded-full', unread ? 'bg-red-600' : 'bg-transparent')}
      />
      <span className="min-w-0 flex-1">
        <span className={clsx('block', unread ? 'font-semibold' : 'font-medium')}>{n.title}</span>
        <span className="block text-slate-600">{n.message}</span>
        <span className="block text-xs text-slate-500">{ago(n.created_at)}</span>
      </span>
    </>
  )
  const cls = 'flex items-start gap-3 rounded-lg px-3 py-2.5 text-sm outline-none hover:bg-slate-50 focus-visible:bg-slate-100'
  return (
    <li>
      {n.link ? (
        <Link
          to={n.link}
          onClick={() => {
            onClick()
            onPick()
          }}
          className={cls}
        >
          {body}
        </Link>
      ) : (
        <button type="button" onClick={onClick} className={clsx(cls, 'w-full text-left')}>
          {body}
        </button>
      )}
    </li>
  )
}

/** Cloche de l'en-tête, à gauche du compte connecté : points à traiter puis activité du dépôt. */
export function NotificationBell() {
  const notices = useNotices()
  const { activities, fresh, mark, multiDepot } = useActivity()
  const user = useAuth((s) => s.user)
  const persisted = useNotifications(!!user).data
  // Les alertes de stock faible sont déjà comptées dans « À traiter » (état courant du stock) :
  // ne restent ici que les relances clients, pour ne pas afficher deux fois la même information.
  const persistedItems = (persisted?.items ?? []).filter((n) => n.kind !== 'low_stock')
  // Pastille = seuls les éléments réellement listés (10 au plus), pour ne pas compter l'invisible.
  const unread = persistedItems.slice(0, 10).filter((n) => n.read_at === null).length
  const markAll = useMarkAllNotificationsRead()
  const [open, setOpen] = useState(false)
  // Nouveautés figées à l'ouverture : elles restent signalées tant que le panneau est ouvert.
  const [shownNew, setShownNew] = useState<Set<string>>(new Set())
  const count = notices.length + fresh.length + unread
  const onOpenChange = (o: boolean) => {
    if (o) {
      setShownNew(new Set(fresh.map((a) => a.key)))
      if (activities[0]) mark(activities[0].at)
    }
    setOpen(o)
  }
  // `fresh` est un préfixe de `activities` (tri du plus récent au plus ancien) : toutes les nouveautés
  // figées à l'ouverture restent listées, l'historique complète jusqu'à 10 lignes. Le nombre est figé à
  // l'ouverture, car `mark` vide `fresh` pendant que le panneau est affiché.
  const listed = activities.slice(0, Math.max(10, shownNew.size))
  return (
    <Popover.Root open={open} onOpenChange={onOpenChange}>
      <Popover.Trigger
        aria-label={count ? `Notifications (${count} ${count > 1 ? 'nouveautés' : 'nouveauté'})` : 'Notifications'}
        className="relative inline-flex size-10 items-center justify-center rounded-full text-slate-600 outline-none hover:bg-slate-100 focus-visible:ring-2 focus-visible:ring-brand-500"
      >
        <Bell className="size-5" aria-hidden />
        {count > 0 && (
          <span className="absolute top-1 right-1 flex min-w-4.5 items-center justify-center rounded-full bg-red-600 px-1 text-[0.6875rem] leading-4.5 font-bold text-white">
            {count > 99 ? '99+' : count}
          </span>
        )}
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="end"
          sideOffset={6}
          className="z-50 flex max-h-[min(32rem,80vh)] w-88 max-w-[calc(100vw-1.5rem)] flex-col rounded-xl border border-slate-200 bg-white shadow-lg shadow-brand-950/10"
        >
          <p className="border-b border-slate-100 px-4 py-3 text-sm font-semibold">Notifications</p>
          <div className="min-h-0 flex-1 overflow-y-auto p-1">
            {notices.length > 0 && (
              <section aria-label="À traiter">
                <p className="px-3 pt-2 pb-1 text-xs font-semibold text-slate-500">À traiter</p>
                <ul>
                  {notices.map(({ key, to, icon: Icon, text, tone }) => (
                    <li key={key}>
                      <Link
                        to={to}
                        onClick={() => setOpen(false)}
                        className="flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm outline-none hover:bg-slate-50 focus-visible:bg-slate-100"
                      >
                        <span className={clsx('flex size-8 shrink-0 items-center justify-center rounded-full', toneCls[tone])}>
                          <Icon className="size-4" aria-hidden />
                        </span>
                        {text}
                      </Link>
                    </li>
                  ))}
                </ul>
              </section>
            )}
            {persistedItems.length > 0 && (
              <section aria-label="Alertes">
                <div className="flex items-center justify-between px-3 pt-2 pb-1">
                  <p className="text-xs font-semibold text-slate-500">Alertes</p>
                  {unread > 0 && (
                    <button
                      type="button"
                      onClick={() => markAll.mutate()}
                      className="text-xs font-medium text-brand-700 hover:underline"
                    >
                      Tout marquer comme lu
                    </button>
                  )}
                </div>
                <ul>
                  {persistedItems.slice(0, 10).map((n) => (
                    <PersistedRow key={n.id} n={n} onPick={() => setOpen(false)} />
                  ))}
                </ul>
              </section>
            )}
            <section aria-label="Activité récente">
              <p className="px-3 pt-2 pb-1 text-xs font-semibold text-slate-500">
                Activité récente du stock{multiDepot ? ', tous dépôts' : ''}
              </p>
              {activities.length === 0 ? (
                <p className="px-3 py-4 text-sm text-slate-500">Aucun mouvement de stock pour l'instant.</p>
              ) : (
                <ul>
                  {listed.map((a) => (
                    <ActivityRow
                      key={a.key}
                      a={a}
                      isNew={shownNew.has(a.key)}
                      showDepot={multiDepot}
                      onPick={() => setOpen(false)}
                    />
                  ))}
                </ul>
              )}
            </section>
          </div>
          <Link
            to="/stock?tab=movements"
            onClick={() => setOpen(false)}
            className="border-t border-slate-100 px-4 py-2.5 text-center text-sm font-medium text-brand-700 hover:bg-slate-50"
          >
            Voir tous les mouvements
          </Link>
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}
