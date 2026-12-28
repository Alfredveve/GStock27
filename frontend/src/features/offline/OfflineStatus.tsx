import clsx from 'clsx'
import { CloudOff, RefreshCw, TriangleAlert, Wifi } from 'lucide-react'
import { Link } from 'react-router'
import { plural } from './guards'
import { useOffline } from './useOffline'


/** Indicateur permanent : en ligne, hors ligne avec ventes en attente, synchronisation. */
export function OfflineStatus({ className }: { className?: string }) {
  const { online, syncing, pending, rejected, blocked, syncNow } = useOffline()
  const label = syncing
    ? 'Synchronisation…'
    : !online
      ? pending > 0
        ? `Hors ligne — ${plural(pending, 'vente', 'ventes')} en attente`
        : 'Hors ligne'
      : pending > 0
        ? `${plural(pending, 'vente', 'ventes')} en attente`
        : 'En ligne'
  const Icon = syncing ? RefreshCw : online ? Wifi : CloudOff
  return (
    <div className={clsx('flex flex-wrap items-center gap-2 text-xs', className)} role="status">
      <button
        type="button"
        onClick={syncNow}
        title="Synchroniser maintenant"
        className={clsx(
          'inline-flex min-h-8 items-center gap-1.5 rounded-full px-2.5 font-medium',
          !online ? 'bg-amber-100 text-amber-900' : pending > 0 ? 'bg-brand-100 text-brand-900' : 'bg-emerald-50 text-emerald-800',
        )}
      >
        <Icon className={clsx('size-3.5', syncing && 'animate-spin')} aria-hidden />
        <span>{label}</span>
      </button>
      {blocked && pending > 0 && (
        <span className="inline-flex min-h-8 items-center rounded-full bg-red-100 px-2.5 font-medium text-red-800">
          Envoi bloqué : {blocked}. Prévenez le gérant.
        </span>
      )}
      {rejected > 0 && (
        <Link
          to="/offline/rejected"
          className="inline-flex min-h-8 items-center gap-1.5 rounded-full bg-red-100 px-2.5 font-medium text-red-800"
        >
          <TriangleAlert className="size-3.5" aria-hidden />
          {plural(rejected, 'vente à traiter', 'ventes à traiter')}
        </Link>
      )}
    </div>
  )
}
