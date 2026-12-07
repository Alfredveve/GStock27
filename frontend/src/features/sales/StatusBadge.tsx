import { Ban, CheckCircle2 } from 'lucide-react'
import type { SaleStatus } from '../../api/types'

/** Statut avec icône + libellé (jamais la couleur seule). */
export function StatusBadge({ status }: { status: SaleStatus }) {
  return status === 'cancelled' ? (
    <span className="inline-flex items-center gap-1 rounded-full bg-red-50 px-2 py-0.5 text-xs font-medium text-red-700">
      <Ban className="size-3.5" aria-hidden /> Annulée
    </span>
  ) : (
    <span className="inline-flex items-center gap-1 rounded-full bg-emerald-50 px-2 py-0.5 text-xs font-medium text-emerald-700">
      <CheckCircle2 className="size-3.5" aria-hidden /> Validée
    </span>
  )
}
