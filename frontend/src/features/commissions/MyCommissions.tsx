import { useState } from 'react'
import { useCommissionStatement } from '../../api/queries'
import { ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { useAuth } from '../../stores/auth'
import { currentMonth } from './commission'
import { MonthPicker } from './MonthPicker'
import { StatementView } from './StatementView'

/** « Mes commissions » : relevé de l'utilisateur connecté pour le dépôt courant. */
export function MyCommissions() {
  const user = useAuth((s) => s.user)
  const depotId = useAuth((s) => s.depotId)
  const [month, setMonth] = useState(() => currentMonth(new Date()))
  const s = useCommissionStatement(depotId, user?.id, month)
  if (!depotId) return <p className="text-sm text-slate-500">Choisissez un dépôt pour voir vos commissions.</p>
  return (
    <div className="space-y-3">
      <MonthPicker value={month} onChange={setMonth} />
      {s.isPending ? (
        <Spinner />
      ) : s.isError ? (
        <ErrorBox message={errorMessage(s.error)} />
      ) : (
        <StatementView s={s.data} />
      )}
    </div>
  )
}
