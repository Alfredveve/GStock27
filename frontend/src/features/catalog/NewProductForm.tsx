import { useState } from 'react'
import { useCreateProduct } from '../../api/queries'
import type { Product } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney, parseAmountInput } from '../../lib/money'
import { CategorySelect, Check, Field } from './fields'
import {
  PACKAGING_PRESETS,
  type NewProductForm as Form,
  type PackRow,
  grosPriceError,
  marginOf,
  newProductPayload,
  packReference,
  presetPack,
} from './forms'

const emptyPack = (): PackRow => ({ name: '', units: '', barcode: '', priceWholesale: '', purchasePrice: '' })

/** Conditionnement gros : aucun, un type standard (facteur fixé) ou « autre » (facteur libre). */
type GrosChoice = 'none' | (typeof PACKAGING_PRESETS)[number]['key'] | 'other'

const GROS_OPTIONS: { value: GrosChoice; label: string }[] = [
  { value: 'none', label: 'Aucun (vente à l’unité)' },
  ...PACKAGING_PRESETS.map((p) => ({ value: p.key as GrosChoice, label: p.label })),
  { value: 'other', label: 'Autre (saisie libre)' },
]

/** Ligne « marge » affichée sous un prix, calculée exactement (vente − achat). */
function Margin({ label, value }: { label: string; value: string | null }) {
  return (
    <p className="flex items-center justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
      <span className="text-slate-600">{label}</span>
      <span className="font-semibold tabular-nums">{value === null ? '—' : formatMoney(value)}</span>
    </p>
  )
}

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
  const [grosChoice, setGrosChoice] = useState<GrosChoice>('none')
  const [errors, setErrors] = useState<Record<string, string>>({})
  const set = (patch: Partial<Form>) => setF((x) => ({ ...x, ...patch }))
  const setBase = (patch: Partial<Form['base']>) => setF((x) => ({ ...x, base: { ...x.base, ...patch } }))

  const service = f.kind === 'service'
  const gros = f.packs[0]

  // Achat gros prérempli (prix d'achat unitaire × unités) tant que le champ colis est vide.
  const chooseGros = (c: GrosChoice) => {
    setGrosChoice(c)
    setF((x) => {
      if (c === 'none') return { ...x, packs: [] }
      const pack = c === 'other' ? emptyPack() : presetPack(c)
      pack.purchasePrice = packReference(x.base.purchasePrice, pack.units) ?? ''
      return { ...x, packs: [pack] }
    })
  }
  const setBasePurchase = (v: string) =>
    setF((x) => {
      const pack = x.packs[0]
      const packs = pack && pack.purchasePrice === '' ? [{ ...pack, purchasePrice: packReference(v, pack.units) ?? '' }] : x.packs
      return { ...x, base: { ...x.base, purchasePrice: v }, packs }
    })
  const setGros = (patch: Partial<PackRow>) =>
    setF((x) => {
      const pack = x.packs[0]
      if (!pack) return x
      const next = { ...pack, ...patch }
      if ('units' in patch && next.purchasePrice === '') {
        next.purchasePrice = packReference(x.base.purchasePrice, next.units) ?? ''
      }
      return { ...x, packs: [next] }
    })

  // Incohérences : un colis ne peut pas coûter ni se vendre moins qu'une unité.
  const grosPurchaseError = gros ? grosPriceError(gros.purchasePrice, f.base.purchasePrice, gros.units) : null
  const grosSaleError = gros ? grosPriceError(gros.priceWholesale, f.base.priceRetail, gros.units) : null
  const reference = gros ? packReference(f.base.purchasePrice, gros.units) : null

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (grosPurchaseError || grosSaleError) return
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

      <div className={service ? 'grid gap-4' : 'grid gap-4 sm:grid-cols-2'}>
        {/* Vente au détail : l'unité de base (facteur 1) */}
        <fieldset className="space-y-3 rounded-lg border border-slate-200 p-3">
          <legend className="px-1 text-sm font-semibold">{service ? 'Prestation' : 'Vente au détail'}</legend>
          <Field
            label={service ? 'Nom' : "Nom de l'unité"}
            placeholder={service ? 'prestation' : 'bouteille, canette…'}
            value={f.base.name}
            onChange={(e) => setBase({ name: e.target.value })}
            error={errors['base.name']}
          />
          <Field label="Prix d'achat (unité)" inputMode="decimal" value={f.base.purchasePrice} onChange={(e) => setBasePurchase(e.target.value)} error={errors['base.purchasePrice']} />
          <Field label="Prix de vente (unité)" inputMode="decimal" value={f.base.priceRetail} onChange={(e) => setBase({ priceRetail: e.target.value })} error={errors['base.priceRetail']} />
          {!service && <Margin label="Marge par unité" value={marginOf(f.base.priceRetail, f.base.purchasePrice)} />}
          {!service && <Field label="Code-barres" value={f.base.barcode} onChange={(e) => setBase({ barcode: e.target.value })} />}
        </fieldset>

        {/* Vente en gros : un seul conditionnement gros, comme dans GestionSTOCK_VEVE */}
        {!service && (
          <fieldset className="space-y-3 rounded-lg border border-slate-200 p-3">
            <legend className="px-1 text-sm font-semibold">Vente en gros</legend>
            <label className="block text-sm font-medium">
              Conditionnement
              <select
                value={grosChoice}
                onChange={(e) => chooseGros(e.target.value as GrosChoice)}
                className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500"
              >
                {GROS_OPTIONS.map((o) => (
                  <option key={o.value} value={o.value}>
                    {o.label}
                  </option>
                ))}
              </select>
            </label>

            {gros ? (
              <>
                <div className="grid grid-cols-[1fr_7rem] gap-3">
                  <Field
                    label="Nom"
                    placeholder="casier, pack…"
                    value={gros.name}
                    onChange={(e) => setGros({ name: e.target.value })}
                    error={errors['packs.0.name']}
                    disabled={grosChoice !== 'other'}
                  />
                  <Field
                    label={`× ${f.base.name || 'unités'}`}
                    inputMode="numeric"
                    value={gros.units}
                    onChange={(e) => setGros({ units: e.target.value })}
                    error={errors['packs.0.units']}
                    disabled={grosChoice !== 'other'}
                  />
                </div>
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                  <Field
                    label="Achat (colis)"
                    inputMode="decimal"
                    value={gros.purchasePrice}
                    onChange={(e) => setGros({ purchasePrice: e.target.value })}
                    error={errors['packs.0.purchasePrice'] ?? grosPurchaseError ?? undefined}
                  />
                  <Field
                    label="Vente (colis)"
                    inputMode="decimal"
                    value={gros.priceWholesale}
                    onChange={(e) => setGros({ priceWholesale: e.target.value })}
                    error={errors['packs.0.priceWholesale'] ?? grosSaleError ?? undefined}
                  />
                </div>
                {reference !== null && (
                  <p className="-mt-1 text-xs text-slate-500">
                    Référence achat : {formatMoney(reference)} ({gros.units} × {formatMoney(parseAmountInput(f.base.purchasePrice) ?? '')})
                  </p>
                )}
                <Margin label="Marge par colis" value={marginOf(gros.priceWholesale, gros.purchasePrice)} />
                <Field label="Code-barres" value={gros.barcode} onChange={(e) => setGros({ barcode: e.target.value })} />
              </>
            ) : (
              <p className="text-sm text-slate-500">Aucun conditionnement gros : le produit se vend à l’unité.</p>
            )}
          </fieldset>
        )}
      </div>
      {!service && gros && (
        <p className="text-xs text-slate-500">Le facteur ne pourra plus être modifié après création.</p>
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
