import { ArrowLeft } from 'lucide-react'
import { useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { useCreatePurchaseOrder } from '../api/queries'
import { Button, Card, ErrorBox, FormActions } from '../components/ui'
import { orderPayload, type OrderForm } from '../features/purchases/order'
import { INPUT, NotesField, ProductLinesEditor, SupplierSelect } from '../features/purchases/PurchaseFields'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'
import { newUuid } from '../lib/uuid'

const newKey = () => `commande-${newUuid()}`

/**
 * Commande fournisseur (Admin/Superuser) : aucun effet stock / caisse / dette avant réception.
 * Une ligne par conditionnement ; coûts prévus (le coût réel est saisi à la réception).
 */
export function NewPurchaseOrderPage() {
  const depotId = useAuth((s) => s.depotId)
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const presetId = params.get('supplier') ?? undefined
  const create = useCreatePurchaseOrder(depotId)
  const [f, setF] = useState<OrderForm>(() => ({ supplierId: presetId ?? '', expectedDate: '', notes: '', lines: [] }))
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<OrderForm>) => {
    setF((x) => ({ ...x, ...patch }))
    setKey(newKey())
    create.reset()
  }
  const { total } = orderPayload(f)

  return (
    <form
      className="space-y-3 pb-4"
      onSubmit={(e) => {
        e.preventDefault()
        const r = orderPayload(f)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        create.mutate({ idempotency_key: key, ...r.value }, { onSuccess: (o) => navigate(`/purchase-orders/${o.id}`, { replace: true }) })
      }}
    >
      <Link to="/purchases?tab=orders" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Commandes
      </Link>
      <h1 className="text-2xl font-extrabold">Nouvelle commande</h1>

      <Card>
        <div className="grid gap-3 sm:grid-cols-2">
          <SupplierSelect value={f.supplierId} presetId={presetId} error={errors.supplier} onChange={(supplierId) => set({ supplierId })} />
          <label className="block text-sm font-medium">
            Livraison prévue le (facultatif)
            <input type="date" value={f.expectedDate} onChange={(e) => set({ expectedDate: e.target.value })} className={`mt-1 ${INPUT}`} />
          </label>
        </div>
      </Card>

      <ProductLinesEditor title="Produits commandés" lines={f.lines} errors={errors} onChange={(lines) => set({ lines })} />
      <NotesField value={f.notes} onChange={(notes) => set({ notes })} />

      <p className="text-sm text-slate-600">
        Total estimatif : <span className="font-semibold tabular-nums">{formatMoney(total)}</span>. Rien n'entre en stock et aucune dette n'est créée avant
        la réception.
      </p>
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} disabled={f.lines.length === 0} className="min-h-12 sm:min-h-10">
          Enregistrer la commande
        </Button>
      </FormActions>
    </form>
  )
}
