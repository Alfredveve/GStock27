import { useState } from 'react'
import { useProduct, useSetThreshold, useStockItem } from '../../api/queries'
import { Button, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatInt, formatMoney } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'
import { MovementList } from './MovementList'
import { breakdown, parseCount } from './stock'

function ThresholdForm({ productId, current, unit }: { productId: string; current: number | null; unit: string }) {
  const depotId = useAuth((s) => s.depotId)
  const save = useSetThreshold(depotId, productId)
  const [value, setValue] = useState(current == null ? '' : String(current))
  const parsed = parseCount(value)
  const changed = parsed !== undefined && parsed !== current
  return (
    <form
      className="space-y-2"
      onSubmit={(e) => {
        e.preventDefault()
        if (parsed !== undefined && changed) save.mutate(parsed)
      }}
    >
      <label className="block text-sm font-medium">
        Seuil d'alerte ({unit}s, vide = aucun)
        <div className="mt-1 flex gap-2">
          <input
            inputMode="numeric"
            value={value}
            onChange={(e) => {
              setValue(e.target.value)
              save.reset()
            }}
            aria-invalid={parsed === undefined}
            className="block min-h-11 w-full rounded-lg border border-slate-300 px-3 text-right font-normal tabular-nums outline-brand-500 aria-invalid:border-red-400"
          />
          <Button type="submit" loading={save.isPending} disabled={!changed}>
            Enregistrer
          </Button>
        </div>
      </label>
      {parsed === undefined && <p className="text-xs text-red-600">Nombre entier positif attendu.</p>}
      {save.isSuccess && <p className="text-xs text-emerald-700">Seuil enregistré.</p>}
      {save.isError && <ErrorBox message={errorMessage(save.error)} />}
    </form>
  )
}

/** Fiche stock d'un produit dans le dépôt courant : soldes, valeur (Admin/Superuser), seuil, mouvements. */
export function ProductStock({ productId }: { productId: string }) {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const item = useStockItem(depotId, productId)
  const product = useProduct(productId)
  if (item.isPending || product.isPending) return <Spinner />
  if (item.isError) return <ErrorBox message={errorMessage(item.error)} />
  if (product.isError) return <ErrorBox message={errorMessage(product.error)} />
  const s = item.data
  const unit = product.data.packagings.find((k) => k.is_base)?.name ?? 'unité'
  return (
    <div className="space-y-4">
      <dl className="grid grid-cols-2 gap-3 text-sm">
        <div className="col-span-2">
          <dt className="text-[0.8125rem] font-semibold text-slate-500">Stock physique</dt>
          <dd className="font-semibold">{s ? breakdown(s.balances) : 'Jamais stocké'}</dd>
        </div>
        <div>
          <dt className="text-[0.8125rem] font-semibold text-slate-500">Total</dt>
          <dd className="tabular-nums">
            {formatInt(s?.quantity_base ?? 0)} {unit}s
          </dd>
        </div>
        <div>
          <dt className="text-[0.8125rem] font-semibold text-slate-500">Seuil</dt>
          <dd className={s?.is_low ? 'font-semibold text-amber-700 tabular-nums' : 'tabular-nums'}>
            {s?.min_quantity_base == null ? 'Aucun' : `${formatInt(s.min_quantity_base)} ${unit}s`}
          </dd>
        </div>
        {manager && s && (
          <>
            <div>
              <dt className="text-[0.8125rem] font-semibold text-slate-500">Valeur</dt>
              <dd className="tabular-nums">{formatMoney(s.stock_value)}</dd>
            </div>
            <div>
              <dt className="text-[0.8125rem] font-semibold text-slate-500">CUMP / {unit}</dt>
              <dd className="tabular-nums">{formatMoney(s.avg_cost)}</dd>
            </div>
          </>
        )}
      </dl>
      {manager && <ThresholdForm key={s?.min_quantity_base ?? 'none'} productId={productId} current={s?.min_quantity_base ?? null} unit={unit} />}
      <div>
        <h3 className="mb-1 text-sm font-semibold">Mouvements</h3>
        <MovementList productId={productId} />
      </div>
    </div>
  )
}
