import { useState } from 'react'
import {
  useAddPackaging,
  useComposition,
  useContainers,
  useSetComposition,
  useUpdatePackaging,
} from '../../api/queries'
import type { Packaging, Product } from '../../api/types'
import { Button, ErrorBox, FormActions, Spinner } from '../../components/ui'
import { ApiError, errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { Check, Field } from './fields'
import { type PackagingForm, grosPriceError, packReference, packagingForm, packagingPatch, parsePrice } from './forms'

/** Un seul prix par conditionnement : détail pour l'unité de base, gros pour les autres. */
function PackagingFields({
  f,
  set,
  errors,
  base,
  showActive,
}: {
  f: PackagingForm
  set: (p: Partial<PackagingForm>) => void
  errors: Record<string, string>
  base: boolean
  showActive: boolean
}) {
  return (
    <>
      {base ? (
        <Field label="Prix détail" inputMode="decimal" value={f.priceRetail} onChange={(e) => set({ priceRetail: e.target.value })} error={errors.priceRetail} />
      ) : (
        <Field label="Prix gros" inputMode="decimal" value={f.priceWholesale} onChange={(e) => set({ priceWholesale: e.target.value })} error={errors.priceWholesale} />
      )}
      <Field
        label={base ? "Prix d'achat (unité)" : "Prix d'achat (colis)"}
        inputMode="decimal"
        value={f.purchasePrice}
        onChange={(e) => set({ purchasePrice: e.target.value })}
        error={errors.purchasePrice}
      />
      <p className="-mt-1 text-xs text-slate-500">
        {base ? 'Unité de base : prix détail uniquement.' : 'Carton, casier, pack : prix gros uniquement.'} Laisser vide : non vendu à ce tarif.
      </p>
      <Field label="Code-barres" value={f.barcode} onChange={(e) => set({ barcode: e.target.value })} />
      <Check label="Vendable en caisse" checked={f.isSellable} onChange={(v) => set({ isSellable: v })} />
      <Check label="Achetable (réceptions)" checked={f.isPurchasable} onChange={(v) => set({ isPurchasable: v })} />
      {showActive && (
        <Check
          label="Actif"
          checked={f.isActive}
          onChange={(v) => set({ isActive: v })}
          hint="Un conditionnement inactif disparaît de la caisse ; le stock existant est conservé."
        />
      )}
    </>
  )
}

export function EditPackagingForm({ product, pack, onDone }: { product: Product; pack: Packaging; onDone: () => void }) {
  const update = useUpdatePackaging(product.id, pack.id)
  const [f, setF] = useState(() => packagingForm(pack))
  const [errors, setErrors] = useState<Record<string, string>>({})
  // Prix sous le seuil de marge : motif Admin exigé par le serveur (audité).
  const [marginReason, setMarginReason] = useState('')
  const marginBlocked = update.error instanceof ApiError && update.error.code === 'MARGIN_BELOW_THRESHOLD'
  const motif = marginReason.trim()
  const r = packagingPatch(pack, f)
  const dirty = !r.ok || Object.keys(r.value).length > 0
  // Gros ≥ unité (vente et achat), contrôlé contre l'unité de base du produit.
  const base = product.packagings.find((k) => k.is_base)
  const grosErrs: Record<string, string> = {}
  if (!pack.is_base) {
    const units = String(pack.units_per_package)
    const sale = grosPriceError(f.priceWholesale, base?.price_retail ?? '', units)
    const purchase = grosPriceError(f.purchasePrice, base?.purchase_price ?? '', units)
    if (sale) grosErrs.priceWholesale = sale
    if (purchase) grosErrs.purchasePrice = purchase
  }
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!r.ok) return setErrors(r.errors)
        if (Object.keys(grosErrs).length) return
        if (marginBlocked && !motif) return
        setErrors({})
        update.mutate(motif ? { ...r.value, margin_reason: motif } : r.value, { onSuccess: onDone })
      }}
    >
      <Field label="Nom" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} />
      <p className="text-sm text-slate-600">
        Facteur : {pack.is_base ? 'unité de base (1)' : `${pack.units_per_package} unités de base`} — non modifiable.
      </p>
      <PackagingFields f={f} set={(p) => setF({ ...f, ...p })} errors={{ ...errors, ...grosErrs }} base={pack.is_base} showActive={!pack.is_base} />
      {marginBlocked && (
        <label className="block text-sm">
          <span className="mb-1 block font-medium text-slate-700">Motif (prix sous le seuil de marge)</span>
          <input
            value={marginReason}
            onChange={(e) => setMarginReason(e.target.value)}
            placeholder="Ex. déstockage, concurrence"
            className="min-h-11 w-full rounded-lg border border-slate-300 px-3 outline-brand-500"
          />
        </label>
      )}
      {update.isError && <ErrorBox message={errorMessage(update.error)} />}
      <FormActions>
        <Button
          type="submit"
          loading={update.isPending}
          disabled={!dirty || (marginBlocked && !motif)}
          className="min-h-12 sm:min-h-10"
        >
          Enregistrer
        </Button>
      </FormActions>
    </form>
  )
}

export function AddPackagingForm({ product, onDone }: { product: Product; onDone: () => void }) {
  const add = useAddPackaging(product.id)
  const [units, setUnits] = useState('')
  const [f, setF] = useState<PackagingForm>({
    name: '',
    barcode: '',
    priceRetail: '',
    priceWholesale: '',
    purchasePrice: '',
    isSellable: true,
    isPurchasable: true,
    isActive: true,
  })
  const [errors, setErrors] = useState<Record<string, string>>({})
  const base = product.packagings.find((k) => k.is_base)
  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        const errs: Record<string, string> = {}
        const name = f.name.trim()
        if (!name) errs.name = 'Nom requis'
        else if (product.packagings.some((k) => k.name.toLowerCase() === name.toLowerCase())) errs.name = 'Nom déjà utilisé'
        if (!/^\d+$/.test(units.trim()) || Number(units) < 2) errs.units = 'Entier ≥ 2'
        const wholesale = parsePrice(f.priceWholesale)
        if (!wholesale.ok) errs.priceWholesale = 'Montant invalide'
        const purchase = parsePrice(f.purchasePrice)
        if (!purchase.ok) errs.purchasePrice = 'Montant invalide'
        const sale = grosPriceError(f.priceWholesale, base?.price_retail ?? '', units)
        const buy = grosPriceError(f.purchasePrice, base?.purchase_price ?? '', units)
        if (sale) errs.priceWholesale = sale
        if (buy) errs.purchasePrice = buy
        setErrors(errs)
        if (Object.keys(errs).length || !wholesale.ok || !purchase.ok) return
        add.mutate(
          {
            name,
            units_per_package: Number(units),
            barcode: f.barcode.trim() || undefined,
            price_wholesale: wholesale.value ?? undefined,
            purchase_price: purchase.value ?? undefined,
            is_sellable: f.isSellable,
            is_purchasable: f.isPurchasable,
          },
          { onSuccess: onDone },
        )
      }}
    >
      <div className="grid grid-cols-[1fr_7rem] gap-3">
        <Field label="Nom" placeholder="casier, carton…" value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} error={errors.name} autoFocus />
        <Field
          label={`× ${base?.name ?? 'unités'}`}
          inputMode="numeric"
          value={units}
          onChange={(e) => {
            setUnits(e.target.value)
            // Achat du colis prérempli (unité × unités) tant qu'il est vide.
            if (f.purchasePrice === '') setF({ ...f, purchasePrice: packReference(base?.purchase_price ?? '', e.target.value) ?? '' })
          }}
          error={errors.units}
        />
      </div>
      <p className="text-xs text-slate-500">Le facteur ne pourra plus être modifié.</p>
      <PackagingFields f={f} set={(p) => setF({ ...f, ...p })} errors={errors} base={false} showActive={false} />
      {add.isError && <ErrorBox message={errorMessage(add.error)} />}
      <FormActions>
        <Button type="submit" loading={add.isPending} className="min-h-12 sm:min-h-10">
          Ajouter
        </Button>
      </FormActions>
    </form>
  )
}

/** Emballages consignés contenus dans un conditionnement (ex. casier 24 → 1 casier + 24 bouteilles). */
export function CompositionForm({ product, pack }: { product: Product; pack: Packaging }) {
  const containers = useContainers()
  const comp = useComposition(product.id, pack.id)
  const save = useSetComposition(product.id, pack.id)
  const [draft, setDraft] = useState<Record<string, string> | null>(null)
  if (containers.isPending || comp.isPending) return <Spinner />
  if (containers.isError || comp.isError) return <ErrorBox message={errorMessage(containers.error ?? comp.error)} />

  const current = Object.fromEntries(comp.data.map((c) => [c.container_id, String(c.quantity)]))
  const values = draft ?? current
  const list = containers.data.filter((c) => c.is_active || current[c.id])
  const invalid = Object.values(values).some((v) => v.trim() !== '' && !/^\d+$/.test(v.trim()))
  if (list.length === 0) return <p className="text-sm text-slate-500">Aucun emballage consigné défini.</p>

  return (
    <form
      className="space-y-2"
      onSubmit={(e) => {
        e.preventDefault()
        if (invalid) return
        const items = Object.entries(values)
          .map(([container_id, v]) => ({ container_id, quantity: Number(v.trim() || '0') }))
          .filter((i) => i.quantity > 0)
        save.mutate(items, { onSuccess: () => setDraft(null) })
      }}
    >
      <ul className="divide-y divide-slate-100">
        {list.map((c) => (
          <li key={c.id} className="flex items-center justify-between gap-3 py-2 text-sm">
            <span>
              {c.name}
              <span className="block text-xs text-slate-500">consigne {formatMoney(c.deposit_price)}</span>
            </span>
            <input
              inputMode="numeric"
              aria-label={`Quantité de ${c.name}`}
              value={values[c.id] ?? ''}
              placeholder="0"
              onChange={(e) => setDraft({ ...values, [c.id]: e.target.value })}
              className="min-h-10 w-20 rounded-lg border border-slate-300 px-2 text-right tabular-nums outline-brand-500"
            />
          </li>
        ))}
      </ul>
      {invalid && <p className="text-xs text-red-600">Quantités entières uniquement.</p>}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
      <Button type="submit" variant="secondary" loading={save.isPending} disabled={draft === null || invalid} className="w-full">
        Enregistrer les emballages
      </Button>
    </form>
  )
}
