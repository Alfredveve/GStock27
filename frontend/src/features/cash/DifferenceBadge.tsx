import clsx from 'clsx'
import { CircleCheck, TriangleAlert } from 'lucide-react'
import { formatMoney } from '../../lib/money'
import { differenceKind } from './summary'

const LABEL = { balanced: 'Juste', surplus: 'Excédent', shortage: 'Manquant' } as const

/** Écart de caisse : icône + libellé + montant (jamais la couleur seule). */
export function DifferenceBadge({ difference }: { difference: string }) {
  const kind = differenceKind(difference)
  const Icon = kind === 'balanced' ? CircleCheck : TriangleAlert
  return (
    <span
      className={clsx(
        'inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-sm font-medium tabular-nums',
        kind === 'balanced' && 'bg-emerald-50 text-emerald-700',
        kind === 'surplus' && 'bg-amber-50 text-amber-800',
        kind === 'shortage' && 'bg-red-50 text-red-700',
      )}
    >
      <Icon className="size-4" aria-hidden />
      {LABEL[kind]}
      {kind !== 'balanced' && ` ${kind === 'surplus' ? '+' : ''}${formatMoney(difference)}`}
    </span>
  )
}
