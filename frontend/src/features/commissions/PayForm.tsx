import { useState } from 'react'
import { usePayCommission } from '../../api/queries'
import type { CommissionRow } from '../../api/types'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { CashOutAlert } from '../cash/CashOutAlert'
import { useCashOut } from '../cash/useCashOut'
import { monthLabel } from './commission'
import { newUuid } from '../../lib/uuid'

const newKey = () => `commission-${newUuid()}`

/** Versement en espèces du solde dû (partie entière), confirmation en deux temps. */
export function PayForm({ row, month, onDone }: { row: CommissionRow; month: string; onDone: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const pay = usePayCommission(depotId, row.seller_id)
  const cash = useCashOut(row.amount_payable)
  const [key] = useState(newKey)
  const [notes, setNotes] = useState('')
  const [confirm, setConfirm] = useState(false)
  return (
    <div className="space-y-3">
      <p className="text-sm text-slate-600">
        Commission de <strong>{row.seller_name}</strong> pour {monthLabel(month)} : solde dû {formatMoney(row.due)}, versé
        en espèces depuis votre caisse : <strong>{formatMoney(row.amount_payable)}</strong>. Les centimes restants sont
        reportés sur le mois suivant.
      </p>
      <label className="block text-sm font-medium">
        Notes (facultatif)
        <input
          value={notes}
          maxLength={500}
          onChange={(e) => setNotes(e.target.value)}
          className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500"
        />
      </label>
      <CashOutAlert amount={row.amount_payable} check={cash} />
      {pay.isError && <ErrorBox message={errorMessage(pay.error)} />}
      {confirm ? (
        <div className="space-y-2 rounded-lg border border-amber-300 bg-amber-50 p-3">
          <p className="text-sm text-amber-900">
            Verser {formatMoney(row.amount_payable)} à {row.seller_name} ? Le versement est définitif.
          </p>
          <div className="flex gap-2">
            <Button variant="secondary" onClick={() => setConfirm(false)} disabled={pay.isPending}>
              Retour
            </Button>
            <Button
              loading={pay.isPending}
              onClick={() =>
                pay.mutate(
                  { idempotency_key: key, month, expected_amount: row.amount_payable, notes: notes.trim() || undefined },
                  { onSuccess: onDone },
                )
              }
            >
              Confirmer le versement
            </Button>
          </div>
        </div>
      ) : (
        <Button className="min-h-12 w-full" disabled={cash.blocked} onClick={() => setConfirm(true)}>
          Verser {formatMoney(row.amount_payable)}
        </Button>
      )}
    </div>
  )
}
