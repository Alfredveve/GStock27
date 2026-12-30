import { useState } from 'react'
import { useNavigate } from 'react-router'
import { useReceivePurchaseOrder } from '../../api/queries'
import type { PurchaseOrderDetail } from '../../api/types'
import { Button, Card, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatInt, formatMoney, mulDecimalInt, parseAmountInput } from '../../lib/money'
import { useCashOut } from '../cash/useCashOut'
import { parseCount } from '../stock/stock'
import { receiptForm, receiptPayload, type ReceiptForm as Form } from './order'
import { INPUT, NotesField, PaymentsCard, ReturnsCard } from './PurchaseFields'
import { cashOutOf } from './purchase'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const newKey = () => `reception-${newUuid()}`

/**
 * Réception d'une commande : quantités préremplies au reste à livrer (vide ou 0 = non reçue),
 * coût réel modifiable, paiements et vides comme un achat. Crée un achat lié ; clé
 * d'idempotence renouvelée à chaque modification et conservée en cas d'échec réseau.
 */
export function ReceiptForm({ order }: { order: PurchaseOrderDetail }) {
  const navigate = useNavigate()
  const receive = useReceivePurchaseOrder(order.id)
  const [f, setF] = useState<Form>(() => receiptForm(order))
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => {
    setF((x) => ({ ...x, ...patch }))
    setKey(newKey())
    receive.reset()
  }
  const updateLine = (i: number, patch: Partial<Form['lines'][number]>) => set({ lines: f.lines.map((l, j) => (j === i ? { ...l, ...patch } : l)) })
  const { totals: t } = receiptPayload(f, order.supplier_id)
  const cashOut = cashOutOf(f.payments)
  const cash = useCashOut(cashOut)

  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        const r = receiptPayload(f, order.supplier_id)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (cash.blocked) return
        receive.mutate({ idempotency_key: key, ...r.value }, { onSuccess: (p) => navigate(`/purchases/${p.id}`) })
      }}
    >
      <Card title="Quantités reçues">
        <label className="mb-3 block text-sm font-medium">
          Référence fournisseur (BL, facture)
          <input value={f.supplierReference} maxLength={100} onChange={(e) => set({ supplierReference: e.target.value })} className={`mt-1 ${INPUT}`} />
        </label>
        {errors.lines && <p className="mb-2 text-xs text-red-600">{errors.lines}</p>}
        <ul className="space-y-3">
          {f.lines.map((l, i) => {
            const q = parseCount(l.quantity)
            const c = parseAmountInput(l.unitCost)
            const err = errors[`qty-${i}`] ?? errors[`cost-${i}`]
            return (
              <li key={l.orderLineId} className="space-y-2 rounded-lg border border-slate-200 p-3">
                <div className="flex items-baseline justify-between gap-2">
                  <p className="font-medium">{l.label}</p>
                  <p className="text-xs text-slate-500 tabular-nums">reste {formatInt(l.remaining)}</p>
                </div>
                <div className="grid grid-cols-2 gap-2">
                  <label className="block text-sm font-medium">
                    Reçu
                    <input
                      inputMode="numeric"
                      value={l.quantity}
                      onChange={(e) => updateLine(i, { quantity: e.target.value })}
                      aria-invalid={!!errors[`qty-${i}`]}
                      className={`mt-1 text-right tabular-nums ${INPUT}`}
                    />
                  </label>
                  <label className="block text-sm font-medium">
                    Coût unitaire réel
                    <MoneyInput
                      inputMode="decimal"
                      value={l.unitCost}
                      onChange={(e) => updateLine(i, { unitCost: e.target.value })}
                      aria-invalid={!!errors[`cost-${i}`]}
                      className={`mt-1 text-right tabular-nums ${INPUT}`}
                    />
                  </label>
                </div>
                {err && <p className="text-xs text-red-600">{err}</p>}
                {q && c != null ? <p className="text-right text-sm tabular-nums text-slate-600">= {formatMoney(mulDecimalInt(c, q))}</p> : null}
              </li>
            )
          })}
        </ul>
        <p className="mt-2 text-xs text-slate-500">Laissez vide ou à 0 un produit non livré cette fois : il reste à livrer.</p>
      </Card>
      <PaymentsCard payments={f.payments} totals={t} errors={errors} cashOut={cashOut} cash={cash} onChange={(payments) => set({ payments })} />
      <ReturnsCard returns={f.returns} errors={errors} onChange={(returns) => set({ returns })} />
      <NotesField value={f.notes} onChange={(notes) => set({ notes })} />
      {receive.isError && <ErrorBox message={errorMessage(receive.error)} />}
      <FormActions>
        <Button type="submit" loading={receive.isPending} disabled={cash.blocked} className="min-h-12 sm:min-h-10">
          Réceptionner — {formatMoney(t.total)}
        </Button>
      </FormActions>
    </form>
  )
}
