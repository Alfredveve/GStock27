import { ArrowLeft, Pencil, Plus } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useProduct, useUpdateProduct } from '../api/queries'
import type { Packaging, Product } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { CategorySelect, Check, Field } from '../features/catalog/fields'
import { productForm, productPatch } from '../features/catalog/forms'
import { isAdmin, useAuth } from '../stores/auth'
import { AddPackagingForm, CompositionForm, EditPackagingForm } from '../features/catalog/PackagingForms'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'

function ProductDetails({ product }: { product: Product }) {
  const update = useUpdateProduct(product.id)
  const [f, setF] = useState(() => productForm(product))
  const [errors, setErrors] = useState<Record<string, string>>({})
  const r = productPatch(product, f)
  const dirty = !r.ok || Object.keys(r.value).length > 0
  const service = product.kind === 'service'
  const admin = isAdmin(useAuth((s) => s.user))
  return (
    <Card title="Fiche produit">
      <form
        className="space-y-3"
        onSubmit={(e) => {
          e.preventDefault()
          if (!r.ok) return setErrors(r.errors)
          setErrors({})
          update.mutate(r.value, { onSuccess: (p) => setF(productForm(p)) })
        }}
      >
        <div className="grid gap-3 sm:grid-cols-[10rem_1fr]">
          <Field label="SKU" value={f.sku} onChange={(e) => setF({ ...f, sku: e.target.value })} error={errors.sku} />
          <Field label="Nom" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} />
        </div>
        <CategorySelect value={f.categoryId} onChange={(v) => setF({ ...f, categoryId: v })} />
        {!service && (
          <>
            <Check label="Boisson alcoolisée" checked={f.isAlcoholic} onChange={(v) => setF({ ...f, isAlcoholic: v })} />
            <Check
              label="Suivi du stock"
              checked={f.trackStock}
              onChange={(v) => setF({ ...f, trackStock: v })}
              hint="Désactivé : vendu sans contrôle ni mouvement de stock."
            />
          </>
        )}
        <Check
          label="Actif"
          checked={f.isActive}
          onChange={(v) => setF({ ...f, isActive: v })}
          hint="Un produit inactif n'apparaît plus en caisse."
        />
        {admin && (
          <Field
            label="Seuil de marge (%)"
            inputMode="decimal"
            value={f.marginThreshold}
            onChange={(e) => setF({ ...f, marginThreshold: e.target.value })}
            error={errors.marginThreshold}
            placeholder="Vide = seuil global"
          />
        )}
        {update.isError && <ErrorBox message={errorMessage(update.error)} />}
        <div className="flex gap-2">
          <Button type="submit" loading={update.isPending} disabled={!dirty}>
            Enregistrer
          </Button>
          {dirty && (
            <Button variant="ghost" onClick={() => { setF(productForm(product)); setErrors({}) }}>
              Annuler les modifications
            </Button>
          )}
        </div>
      </form>
    </Card>
  )
}

function PackagingRow({ pack, onEdit }: { pack: Packaging; onEdit: () => void }) {
  return (
    <li className="flex items-center gap-3 py-3">
      <div className="min-w-0 flex-1">
        <p className="flex flex-wrap items-center gap-2 font-medium">
          {pack.name}
          <span className="text-sm font-normal text-slate-500">
            {pack.is_base ? 'unité de base' : `× ${pack.units_per_package}`}
          </span>
          {!pack.is_active && <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>}
          {pack.is_active && !pack.is_sellable && (
            <span className="rounded-full bg-amber-50 px-2 py-0.5 text-xs font-normal text-amber-800">Non vendable</span>
          )}
        </p>
        <p className="text-sm text-slate-600 tabular-nums">
          {pack.is_base
            ? `Détail ${pack.price_retail ? formatMoney(pack.price_retail) : '—'}`
            : `Gros ${pack.price_wholesale ? formatMoney(pack.price_wholesale) : '—'}`}
          {pack.barcode && <span className="text-slate-400"> · {pack.barcode}</span>}
        </p>
      </div>
      <Button variant="secondary" onClick={onEdit} aria-label={`Modifier ${pack.name}`}>
        <Pencil className="size-4" aria-hidden /> Modifier
      </Button>
    </li>
  )
}

function ProductView({ product }: { product: Product }) {
  const [editing, setEditing] = useState<Packaging | null>(null)
  const [adding, setAdding] = useState(false)
  const service = product.kind === 'service'
  return (
    <>
      <h1 className="text-2xl font-extrabold">{product.name}</h1>
      <ProductDetails key={product.id} product={product} />
      <Card
        title={service ? 'Tarif' : 'Conditionnements et prix'}
        action={
          !service && !product.packagings.some((p) => !p.is_base && p.is_active) && (
            <Button variant="secondary" onClick={() => setAdding(true)}>
              <Plus className="size-4" aria-hidden /> Ajouter
            </Button>
          )
        }
      >
        <ul className="divide-y divide-slate-100">
          {product.packagings.map((k) => (
            <PackagingRow key={k.id} pack={k} onEdit={() => setEditing(k)} />
          ))}
        </ul>
      </Card>

      <Sheet open={editing !== null} onOpenChange={(o) => !o && setEditing(null)} title={`Conditionnement « ${editing?.name ?? ''} »`}>
        {editing && (
          <div className="space-y-6">
            <EditPackagingForm key={editing.id} product={product} pack={editing} onDone={() => setEditing(null)} />
            {!service && (
              <section className="space-y-2 border-t border-slate-200 pt-4">
                <h3 className="text-sm font-semibold">Emballages consignés contenus</h3>
                <CompositionForm product={product} pack={editing} />
              </section>
            )}
          </div>
        )}
      </Sheet>
      <Sheet open={adding} onOpenChange={setAdding} title="Nouveau conditionnement">
        {adding && <AddPackagingForm product={product} onDone={() => setAdding(false)} />}
      </Sheet>
    </>
  )
}

export function ProductPage() {
  const { id } = useParams()
  const q = useProduct(id)
  return (
    <div className="space-y-3">
      <Link to="/catalog" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Catalogue
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <ProductView product={q.data} />}
    </div>
  )
}
