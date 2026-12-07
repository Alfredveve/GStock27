import { AlertTriangle } from 'lucide-react'
import { Link } from 'react-router'
import { formatMoney } from '../../lib/money'
import type { CashOutCheck } from './useCashOut'

export function CashOutAlert({ amount, check }: { amount: string; check: CashOutCheck }) {
  if (!check.blocked) return null
  return (
    <p role="alert" className="flex gap-2 text-sm text-red-700">
      <AlertTriangle className="size-4 shrink-0" aria-hidden />
      <span>
        {check.noSession
          ? 'Un paiement en espèces sort de votre caisse : ouvrez-la d\'abord. '
          : `Espèces en caisse : ${formatMoney(check.current)}, insuffisantes pour payer ${formatMoney(amount)}. `}
        <Link to={check.noSession ? '/pos' : '/cash'} className="underline">
          {check.noSession ? 'Point de vente' : 'Ma caisse'}
        </Link>
      </span>
    </p>
  )
}
