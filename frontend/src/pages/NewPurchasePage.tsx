import { ArrowLeft } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { useCreatePurchase } from '../api/queries'
import { Button, Card, ErrorBox, FormActions } from '../components/ui'
import { useCashOut } from '../features/cash/useCashOut'
import { INPUT, NotesField, PaymentsCard, ProductLinesEditor, ReturnsCard, SupplierSelect } from '../features/purchases/PurchaseFields'
import { cashOutOf, purchasePayload, totals, type PurchaseForm } from '../features/purchases/purchase'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'
import { newUuid } from '../lib/uuid'

const newKey = () => `achat-${newUuid()}`

/**
 * Réception d'un achat (Admin/Superuser) : entrée en stock au coût saisi, paiements partiels
 * (le reste devient une dette fournisseur), vides repris. Clé d'idempotence renouvelée à
 * chaque modification et conservée en cas d'échec réseau.
 */
export function NewPurchasePage() {
  const depotId = useAuth((s) => s.depotId)
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const presetId = params.get('supplier') ?? undefined
  const create = useCreatePurchase(depotId)
  const [f, setF] = useState<PurchaseForm>(() => ({
    supplierId: presetId ?? '',
    supplierReference: '',
    notes: '',
    lines: [],
    payments: [],
    returns: [],
  }))
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<PurchaseForm>) => {
    setF((x) => ({ ...x, ...patch }))
    setKey(newKey())
    create.reset()
  }
  const t = totals(f)
  const cashOut = cashOutOf(f.payments)
  const cash = useCashOut(cashOut)

  return (
    <form
      className="space-y-3 pb-4"
      onSubmit={(e) => {
        e.preventDefault()
        const r = purchasePayload(f)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (cash.blocked) return
        create.mutate(
          { idempotency_key: key, ...r.value },
          {
            onSuccess: (p) =>
              navigate(`/purchases/${p.id}`, { replace: true, state: { marginWarnings: p.margin_warnings ?? [] } }),
          },
        )
      }}
    >
      <Link to="/purchases" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Achats
      </Link>
      <h1 className="text-2xl font-extrabold">Nouvel achat</h1>

      <Card>
        <div className="grid gap-3 sm:grid-cols-2">
          <SupplierSelect value={f.supplierId} presetId={presetId} error={errors.supplier} onChange={(supplierId) => set({ supplierId })} />
          <label className="block text-sm font-medium">
            Référence fournisseur (BL, facture)
            <input value={f.supplierReference} maxLength={100} onChange={(e) => set({ supplierReference: e.target.value })} className={`mt-1 ${INPUT}`} />
          </label>
        </div>
      </Card>

      <ProductLinesEditor title="Produits reçus" lines={f.lines} errors={errors} onChange={(lines) => set({ lines })} />
      <PaymentsCard payments={f.payments} totals={t} errors={errors} cashOut={cashOut} cash={cash} onChange={(payments) => set({ payments })} />
      <ReturnsCard returns={f.returns} errors={errors} onChange={(returns) => set({ returns })} />
      <NotesField value={f.notes} onChange={(notes) => set({ notes })} />

      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} disabled={f.lines.length === 0 || cash.blocked} className="min-h-12 sm:min-h-10">
          Réceptionner — {formatMoney(t.total)}
        </Button>
      </FormActions>
    </form>
  )
}
