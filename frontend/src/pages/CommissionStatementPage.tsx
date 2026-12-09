import { Printer } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router'
import { useCommissionStatement } from '../api/queries'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { monthLabel, previousMonth } from '../features/commissions/commission'
import { MonthPicker } from '../features/commissions/MonthPicker'
import { PayForm } from '../features/commissions/PayForm'
import { StatementView } from '../features/commissions/StatementView'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'

export function CommissionStatementPage() {
  const { sellerId } = useParams()
  const depotId = useAuth((s) => s.depotId)
  const [params, setParams] = useSearchParams()
  const [fallback] = useState(() => previousMonth(new Date()))
  const month = params.get('month') ?? fallback
  const s = useCommissionStatement(depotId, sellerId, month)
  const [paying, setPaying] = useState(false)
  return (
    <div className="space-y-3">
      <Link to={`/commissions?month=${month}`} className="text-sm text-brand-700 underline print:hidden">
        Commissions vendeurs
      </Link>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h1 className="text-2xl font-extrabold">
          {s.data ? s.data.seller_name : 'Relevé'} · {monthLabel(month)}
        </h1>
        <div className="flex items-center gap-2 print:hidden">
          <MonthPicker value={month} onChange={(m) => setParams({ month: m }, { replace: true })} />
          <Button variant="secondary" onClick={() => window.print()}>
            <Printer className="size-4" aria-hidden /> Imprimer
          </Button>
        </div>
      </div>
      {s.isPending ? (
        <Spinner />
      ) : s.isError ? (
        <ErrorBox message={errorMessage(s.error)} />
      ) : (
        <Card
          action={
            s.data.payable && (
              <Button className="print:hidden" onClick={() => setPaying(true)}>
                Verser {formatMoney(s.data.amount_payable)}
              </Button>
            )
          }
        >
          <StatementView s={s.data} />
        </Card>
      )}
      <Sheet open={paying} onOpenChange={setPaying} title="Verser la commission">
        {paying && s.data && <PayForm row={s.data} month={month} onDone={() => setPaying(false)} />}
      </Sheet>
    </div>
  )
}
