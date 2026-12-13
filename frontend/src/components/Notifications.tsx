import clsx from 'clsx'
import { AlertTriangle, Bell, CloudOff, KeyRound, PackageMinus, UserPlus } from 'lucide-react'
import { Popover } from 'radix-ui'
import { useState } from 'react'
import { Link } from 'react-router'
import { useDashboard, useResetRequests, useUsers } from '../api/queries'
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

/** Cloche de l'en-tête, à gauche du compte connecté. */
export function NotificationBell() {
  const notices = useNotices()
  const [open, setOpen] = useState(false)
  const count = notices.length
  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger
        aria-label={count ? `Notifications (${count})` : 'Notifications'}
        className="relative inline-flex size-10 items-center justify-center rounded-full text-slate-600 outline-none hover:bg-slate-100 focus-visible:ring-2 focus-visible:ring-brand-500"
      >
        <Bell className="size-5" aria-hidden />
        {count > 0 && (
          <span className="absolute top-1 right-1 flex min-w-4.5 items-center justify-center rounded-full bg-red-600 px-1 text-[0.6875rem] leading-4.5 font-bold text-white">
            {count}
          </span>
        )}
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          side="bottom"
          align="end"
          sideOffset={6}
          className="z-50 w-80 max-w-[calc(100vw-1.5rem)] rounded-xl border border-slate-200 bg-white shadow-lg shadow-brand-950/10"
        >
          <p className="border-b border-slate-100 px-4 py-3 text-sm font-semibold">Notifications</p>
          {count === 0 ? (
            <p className="px-4 py-6 text-center text-sm text-slate-500">Rien à signaler.</p>
          ) : (
            <ul className="max-h-80 overflow-y-auto p-1">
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
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}
