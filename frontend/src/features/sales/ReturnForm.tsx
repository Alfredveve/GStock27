import { useState } from 'react'
import { useCreateSaleReturn } from '../../api/queries'
import type { SaleResponse } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatInt, formatMoney } from '../../lib/money'
import { CashOutAlert } from '../cash/CashOutAlert'
import { useCashOut } from '../cash/useCashOut'
import { REFUND_LABEL, returnPayload, type RefundMethod, type ReturnDrafts } from './returns'
import { newUuid } from '../../lib/uuid'

const newKey = () => `retour-${newUuid()}`
const input = 'block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 outline-brand-500 aria-invalid:border-red-400'

/**
 * Retour partiel : quantité par ligne (vide = non retournée), remise en stock (décocher pour un
 * article défectueux), mode de remboursement, motif. Estimation identique au serveur.
 */
export function ReturnForm({ sale, refunded, onDone }: { sale: SaleResponse; refunded: Map<string, string>; onDone: () => void }) {
  const create = useCreateSaleReturn(sale.id)
  const [drafts, setDrafts] = useState<ReturnDrafts>({})
  const [method, setMethod] = useState<RefundMethod>(sale.customer_id && sale.payments.some((p) => p.method === 'credit') ? 'credit' : 'cash')
  const [reason, setReason] = useState('')
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const [confirming, setConfirming] = useState(false)
  const touch = () => {
    setKey(newKey())
    setConfirming(false)
    create.reset()
  }
  const r = returnPayload(sale, drafts, refunded, method, reason)
  const cash = useCashOut(method === 'cash' ? r.estimate : '0')
  const open = sale.lines.filter((l) => l.quantity > l.returned_quantity)
  const methods = (Object.keys(REFUND_LABEL) as RefundMethod[]).filter((m) => m !== 'credit' || sale.customer_id)

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (method === 'cash' && cash.blocked) return
        if (!confirming) return setConfirming(true)
        create.mutate({ idempotency_key: key, ...r.value }, { onSuccess: onDone })
      }}
    >
      <ul className="divide-y divide-slate-100">
        {open.map((l) => {
          const d = drafts[l.id] ?? { qty: '', restock: true }
          const set = (patch: Partial<typeof d>) => {
            setDrafts((x) => ({ ...x, [l.id]: { ...d, ...patch } }))
            touch()
          }
          return (
            <li key={l.id} className="py-2">
              <p className="font-medium">{l.product_name}</p>
              <p className="text-xs text-slate-500">
                {formatInt(l.quantity)} {l.packaging_name} vendu(s)
                {l.returned_quantity > 0 && ` · ${formatInt(l.returned_quantity)} déjà retourné(s)`} · {formatMoney(l.line_total)}
              </p>
              <div className="mt-1 grid grid-cols-[6rem_1fr] items-center gap-3">
                <input
                  inputMode="numeric"
                  aria-label={`Quantité retournée — ${l.product_name} (${l.packaging_name})`}
                  placeholder={`max ${l.quantity - l.returned_quantity}`}
                  value={d.qty}
                  onChange={(e) => set({ qty: e.target.value })}
                  aria-invalid={!!errors[l.id]}
                  className={`text-right tabular-nums ${input}`}
                />
                <label className="flex items-center gap-2 text-sm">
                  <input type="checkbox" checked={d.restock} onChange={(e) => set({ restock: e.target.checked })} className="size-5 accent-brand-600" />
                  Remettre en stock
                </label>
              </div>
              {errors[l.id] && <p className="text-xs text-red-600">{errors[l.id]}</p>}
            </li>
          )
        })}
      </ul>
      {errors.lines && <p className="text-sm text-red-600">{errors.lines}</p>}
      <fieldset>
        <legend className="text-sm font-medium">Remboursement</legend>
        <div className="mt-1 space-y-1">
          {methods.map((m) => (
            <label key={m} className="flex min-h-10 items-center gap-2 text-sm">
              <input type="radio" name="refund" checked={method === m} onChange={() => { setMethod(m); touch() }} className="size-5 accent-brand-600" />
              {REFUND_LABEL[m]}
            </label>
          ))}
        </div>
        {method === 'credit' && (
          <p className="text-xs text-slate-500">Réduit la dette de {sale.customer_name} ou lui crée un avoir.</p>
        )}
        {errors.method && <p className="text-xs text-red-600">{errors.method}</p>}
      </fieldset>
      <label className="block text-sm font-medium">
        Motif (journalisé)
        <input value={reason} maxLength={500} onChange={(e) => { setReason(e.target.value); touch() }} aria-invalid={!!errors.reason} className={`mt-1 font-normal ${input}`} />
      </label>
      <p className="flex justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
        <span>À rembourser</span>
        <strong className="tabular-nums">{formatMoney(r.estimate)}</strong>
      </p>
      {method === 'cash' && <CashOutAlert amount={r.estimate} check={cash} />}
      {confirming && (
        <p role="alert" className="rounded-lg border border-amber-300 bg-amber-50 p-3 text-sm text-amber-900">
          Confirmer le retour : {formatMoney(r.estimate)} {method === 'cash' ? 'sortis de votre caisse' : method === 'credit' ? 'portés au compte du client' : 'à rembourser hors caisse'} ; articles cochés remis en stock au coût d'origine. Opération définitive : la vente ne pourra plus être annulée.
        </p>
      )}
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} disabled={method === 'cash' && cash.blocked} className="min-h-12 sm:min-h-10">
          {confirming ? 'Confirmer le retour' : 'Enregistrer le retour'}
        </Button>
      </FormActions>
    </form>
  )
}
