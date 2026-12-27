import { Plus, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useContainerOperation, useContainers } from '../../api/queries'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'
import { CashOutAlert } from '../cash/CashOutAlert'
import { useCashOut } from '../cash/useCashOut'
import { OPERATION, operationPayload, type OperationForm as Form, type OperationType } from './containers'
import { PartyPicker } from './PartyPicker'
import { newUuid } from '../../lib/uuid'

const newKey = () => `emballages-${newUuid()}`
const input =
  'block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

/**
 * Opération manuelle d'emballages (une seule par envoi, idempotente). Remboursement de consigne :
 * espèces sorties de la caisse de l'opérateur, au prix de consigne courant.
 */
export function OperationForm({ onDone }: { onDone: (refund?: string) => void }) {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const containers = useContainers()
  const op = useContainerOperation(depotId)
  const types = (Object.keys(OPERATION) as OperationType[]).filter((t) => manager || !OPERATION[t].manager)
  const first = containers.data?.[0]?.id ?? ''
  const [f, setF] = useState<Form>({ type: 'deposit_refund', partyId: '', reason: '', reference: '', lines: [] })
  const [party, setParty] = useState<{ id: string; name: string } | null>(null)
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => {
    setF((x) => ({ ...x, ...patch }))
    setKey(newKey())
    op.reset()
  }
  const lines = f.lines.length ? f.lines : first ? [{ containerId: first, quantity: '' }] : []
  const form = { ...f, lines, partyId: party?.id ?? '' }
  const meta = OPERATION[f.type]
  const r = operationPayload(form, containers.data ?? [])
  const cash = useCashOut(f.type === 'deposit_refund' ? r.refund : '0')

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (cash.blocked) return
        op.mutate({ idempotency_key: key, ...r.value }, { onSuccess: (res) => onDone(res.refund_amount) })
      }}
    >
      <label className="block text-sm font-medium">
        Opération
        <select
          value={f.type}
          onChange={(e) => {
            setParty(null)
            set({ type: e.target.value as OperationType })
          }}
          className={`mt-1 ${input}`}
        >
          {types.map((t) => (
            <option key={t} value={t}>
              {OPERATION[t].label}
            </option>
          ))}
        </select>
        <span className="mt-1 block text-xs font-normal text-slate-500">{meta.hint}</span>
      </label>

      {meta.party && (
        <PartyPicker
          key={meta.party}
          kind={meta.party}
          value={party}
          onChange={(v) => {
            setParty(v)
            set({})
          }}
          error={errors.party}
        />
      )}

      <div>
        <p className="text-sm font-medium">Emballages</p>
        <ul className="mt-1 space-y-2">
          {lines.map((l, i) => (
            <li key={i} className="grid grid-cols-[1fr_6rem_auto] items-start gap-2">
              <select
                aria-label="Emballage"
                value={l.containerId}
                onChange={(e) => set({ lines: lines.map((x, j) => (j === i ? { ...x, containerId: e.target.value } : x)) })}
                className={input}
              >
                {(containers.data ?? []).map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
              <input
                inputMode={f.type === 'adjustment' ? 'text' : 'numeric'}
                aria-label="Quantité"
                placeholder={f.type === 'adjustment' ? '-3 / +2' : ''}
                value={l.quantity}
                onChange={(e) => set({ lines: lines.map((x, j) => (j === i ? { ...x, quantity: e.target.value } : x)) })}
                aria-invalid={!!errors[`qty-${i}`]}
                className={`text-right tabular-nums ${input}`}
              />
              <Button variant="ghost" aria-label="Retirer la ligne" disabled={lines.length === 1} onClick={() => set({ lines: lines.filter((_, j) => j !== i) })}>
                <Trash2 className="size-4" aria-hidden />
              </Button>
              {errors[`qty-${i}`] && <p className="col-span-3 text-xs text-red-600">{errors[`qty-${i}`]}</p>}
            </li>
          ))}
        </ul>
        {first && (
          <Button variant="secondary" className="mt-2" onClick={() => set({ lines: [...lines, { containerId: first, quantity: '' }] })}>
            <Plus className="size-4" aria-hidden /> Ligne
          </Button>
        )}
        {!first && !containers.isPending && <p className="text-sm text-slate-500">Aucun emballage actif au catalogue.</p>}
      </div>

      <label className="block text-sm font-medium">
        {f.type === 'adjustment' ? 'Motif (obligatoire, journalisé)' : 'Motif (facultatif)'}
        <input
          value={f.reason}
          maxLength={255}
          onChange={(e) => set({ reason: e.target.value })}
          aria-invalid={!!errors.reason}
          className={`mt-1 ${input}`}
        />
      </label>

      {f.type === 'deposit_refund' && (
        <p className="flex justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
          <span>Consigne à rendre (prix actuels)</span>
          <strong className="tabular-nums">{formatMoney(r.refund)}</strong>
        </p>
      )}
      <CashOutAlert amount={r.refund} check={cash} />
      {op.isError && <ErrorBox message={errorMessage(op.error)} />}
      <FormActions>
        <Button type="submit" loading={op.isPending} disabled={cash.blocked} className="min-h-12 sm:min-h-10">
          Enregistrer
        </Button>
      </FormActions>
    </form>
  )
}
