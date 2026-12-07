import clsx from 'clsx'
import type { Quote } from '../../api/types'
import { quoteState, STATE_LABEL } from './quotes'

const TONE = {
  open: 'bg-brand-50 text-brand-700',
  expired: 'bg-amber-50 text-amber-800',
  converted: 'bg-emerald-50 text-emerald-700',
  cancelled: 'bg-red-50 text-red-700',
} as const

export function QuoteBadge({ quote }: { quote: Pick<Quote, 'status' | 'expired'> }) {
  const s = quoteState(quote)
  return (
    <span className={clsx('inline-flex rounded-full px-2 py-0.5 text-xs font-medium', TONE[s])}>
      {STATE_LABEL[s]}
    </span>
  )
}
