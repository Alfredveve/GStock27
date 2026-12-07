import clsx from 'clsx'
import type { InventoryStatus } from '../../api/types'

const LABEL: Record<InventoryStatus, string> = { open: 'En cours', validated: 'Validé', cancelled: 'Annulé' }

export function InventoryStatusBadge({ status }: { status: InventoryStatus }) {
  return (
    <span
      className={clsx(
        'rounded-full px-2 py-0.5 text-xs font-medium',
        status === 'open' && 'bg-amber-100 text-amber-800',
        status === 'validated' && 'bg-emerald-50 text-emerald-700',
        status === 'cancelled' && 'bg-slate-100 text-slate-600',
      )}
    >
      {LABEL[status]}
    </span>
  )
}
