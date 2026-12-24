import { Plus, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useCreateProduct } from '../../api/queries'
import type { Product } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { CategorySelect, Check, Field } from './fields'
import { PACKAGING_PRESETS, type NewProductForm as Form, type PackRow, newProductPayload, presetPack } from './forms'

const emptyPack = (): PackRow => ({ name: '', units: '', barcode: '', priceWholesale: '', purchasePrice: '' })

export function NewProductForm({ onCreated }: { onCreated: (p: Product) => void }) {
  const create = useCreateProduct()
  const [f, setF] = useState<Form>({
    sku: '',
    name: '',
    categoryId: '',
    kind: 'product',
    isAlcoholic: false,
    base: { name: '', barcode: '', priceRetail: '', purchasePrice: '' },
    packs: [],
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => setF((x) => ({ ...x, ...patch }))
  const setBase = (patch: Partial<Form['base']>) => setF((x) => ({ ...x, base: { ...x.base, ...patch } }))
  const setPack = (i: number, patch: Partial<PackRow>) =>
    setF((x) => ({ ...x, packs: x.packs.map((p, j) => (j === i ? { ...p, ...patch } : p)) }))
  const service = f.kind === 'service'

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        const r = newProductPayload(f)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        create.mutate(r.value, { onSuccess: onCreated })
      }}
    >
      <div role="radiogroup" aria-label="Type" className="flex gap-1">
        {(['product', 'service'] as const).map((k) => (
          <button
            key={k}
            type="button"
            role="radio"
            aria-checked={f.kind === k}
            onClick={() => set({ kind: k })}
            className={
              f.kind === k
                ? 'min-h-10 rounded-lg bg-brand-600 px-3 text-sm text-white'
                : 'min-h-10 rounded-lg border border-slate-300 px-3 text-sm'
            }
          >
            {k === 'product' ? 'Produit stocké' : 'Service'}
          </button>
        ))}
      </div>
      <div className="grid gap-3 sm:grid-cols-[10rem_1fr]">
        <Field label="SKU" value={f.sku} onChange={(e) => set({ sku: e.target.value })} error={errors.sku} autoFocus />
        <Field label="Nom" value={f.name} onChange={(e) => set({ name: e.target.value })} error={errors.name} />
      </div>
      <CategorySelect value={f.categoryId} onChange={(v) => set({ categoryId: v })} />
      {!service && <Check label="Boisson alcoolisée" checked={f.isAlcoholic} onChange={(v) => set({ isAlcoholic: v })} />}

      <fieldset className="space-y-3 rounded-lg border border-slate-200 p-3">
        <legend className="px-1 text-sm font-semibold">{service ? 'Prestation' : 'Unité de base (facteur 1)'}</legend>
        <Field
          label="Nom de l'unité"
          placeholder={service ? 'prestation' : 'bouteille, canette…'}
          value={f.base.name}
          onChange={(e) => setBase({ name: e.target.value })}
          error={errors['base.name']}
        />
        <Field label="Prix détail" inputMode="decimal" value={f.base.priceRetail} onChange={(e) => setBase({ priceRetail: e.target.value })} error={errors['base.priceRetail']} />
        <Field label="Prix d'achat (unité)" inputMode="decimal" value={f.base.purchasePrice} onChange={(e) => setBase({ purchasePrice: e.target.value })} error={errors['base.purchasePrice']} />
        <p className="-mt-1 text-xs text-slate-500">Unité de base : prix détail uniquement. Le prix d'achat sert de référence au gros (unité × unités).</p>
        {!service && <Field label="Code-barres" value={f.base.barcode} onChange={(e) => setBase({ barcode: e.target.value })} />}
      </fieldset>

      {!service && (
        <div className="space-y-3">
          {f.packs.map((p, i) => (
            <fieldset key={i} className="space-y-3 rounded-lg border border-slate-200 p-3">
              <legend className="flex items-center gap-2 px-1 text-sm font-semibold">
                Conditionnement {i + 1}
                <button
                  type="button"
                  aria-label={`Retirer le conditionnement ${i + 1}`}
                  onClick={() => setF((x) => ({ ...x, packs: x.packs.filter((_, j) => j !== i) }))}
                  className="grid size-8 place-items-center rounded-lg text-slate-500 hover:bg-slate-100"
                >
                  <Trash2 className="size-4" aria-hidden />
                </button>
              </legend>
              <div className="grid grid-cols-[1fr_7rem] gap-3">
                <Field label="Nom" placeholder="casier, pack…" value={p.name} onChange={(e) => setPack(i, { name: e.target.value })} error={errors[`packs.${i}.name`]} />
                <Field label={`× ${f.base.name || 'unités'}`} inputMode="numeric" value={p.units} onChange={(e) => setPack(i, { units: e.target.value })} error={errors[`packs.${i}.units`]} />
              </div>
              <Field label="Prix gros" inputMode="decimal" value={p.priceWholesale} onChange={(e) => setPack(i, { priceWholesale: e.target.value })} error={errors[`packs.${i}.priceWholesale`]} />
              <Field label="Prix d'achat (colis)" inputMode="decimal" value={p.purchasePrice} onChange={(e) => setPack(i, { purchasePrice: e.target.value })} error={errors[`packs.${i}.purchasePrice`]} />
              <p className="-mt-1 text-xs text-slate-500">Carton, casier, pack : prix gros uniquement.</p>
              <Field label="Code-barres" value={p.barcode} onChange={(e) => setPack(i, { barcode: e.target.value })} />
            </fieldset>
          ))}
          <div className="flex flex-wrap gap-2">
            {PACKAGING_PRESETS.map((preset) => (
              <Button
                key={preset.key}
                variant="secondary"
                onClick={() => setF((x) => ({ ...x, packs: [...x.packs, presetPack(preset.key)] }))}
              >
                <Plus className="size-4" aria-hidden /> {preset.label} ({preset.units})
              </Button>
            ))}
            <Button variant="secondary" onClick={() => setF((x) => ({ ...x, packs: [...x.packs, emptyPack()] }))}>
              <Plus className="size-4" aria-hidden /> Autre
            </Button>
          </div>
          <p className="text-xs text-slate-500">Le facteur d'un conditionnement ne pourra plus être modifié après création.</p>
        </div>
      )}

      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} className="min-h-12 sm:min-h-10">
          Créer le produit
        </Button>
      </FormActions>
    </form>
  )
}
