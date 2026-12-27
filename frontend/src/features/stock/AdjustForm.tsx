import { Minus, Plus, Search, Trash2 } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { useProducts, useStockAdjust } from '../../api/queries'
import type { Packaging, Product } from '../../api/types'
import { Button, ErrorBox, FormActions } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { useAuth } from '../../stores/auth'
import { adjustPayload, type AdjustLineForm } from './stock'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

type Line = AdjustLineForm & { packagings: Packaging[] }

const REASONS = ['Stock initial', 'Casse', 'Perte', 'Correction de saisie']
const newKey = () => `ajustement-${newUuid()}`
const input =
  'block min-h-11 w-full rounded-lg border border-slate-300 px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

/**
 * Ajustement multi-lignes (Admin/Superuser). Entrée : coût d'un conditionnement facultatif
 * (vide = CUMP courant). Sortie : déconditionnement automatique, refus si stock insuffisant.
 * Clé d'idempotence renouvelée à chaque modification de saisie.
 */
export function AdjustForm({ onDone }: { onDone: () => void }) {
  const depotId = useAuth((s) => s.depotId)
  const adjust = useStockAdjust(depotId)
  const [search, setSearch] = useState('')
  const products = useProducts(useDeferredValue(search.trim()))
  const [lines, setLines] = useState<Line[]>([])
  const [reason, setReason] = useState('')
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const touched = () => {
    setKey(newKey())
    adjust.reset()
  }
  const update = (i: number, patch: Partial<Line>) => {
    setLines((ls) => ls.map((l, j) => (j === i ? { ...l, ...patch } : l)))
    touched()
  }
  const add = (p: Product) => {
    const packagings = p.packagings.filter((k) => k.is_active)
    const largest = packagings[packagings.length - 1]
    if (!largest) return
    setLines((ls) => [
      ...ls,
      {
        key: newUuid(),
        productName: p.name,
        packagingId: largest.id,
        direction: 'in',
        quantity: '',
        unitCost: '',
        packagings,
      },
    ])
    setSearch('')
    touched()
  }
  const candidates = search.trim()
    ? (products.data ?? []).filter((p) => p.track_stock && p.kind === 'product').slice(0, 8)
    : []

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!depotId) return
        const r = adjustPayload(lines, reason)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        adjust.mutate({ idempotency_key: key, ...r.value }, { onSuccess: onDone })
      }}
    >
      <div>
        <label className="relative block">
          <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
          <input
            type="search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Ajouter un produit (nom, SKU)"
            aria-label="Ajouter un produit"
            className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
          />
        </label>
        {candidates.length > 0 && (
          <ul className="mt-1 divide-y divide-slate-100 rounded-lg border border-slate-200">
            {candidates.map((p) => (
              <li key={p.id}>
                <button type="button" onClick={() => add(p)} className="flex min-h-11 w-full items-center justify-between px-3 text-left text-sm hover:bg-slate-50">
                  <span>{p.name}</span>
                  <span className="text-xs text-slate-500">{p.sku}</span>
                </button>
              </li>
            ))}
          </ul>
        )}
        {errors.lines && <p className="mt-1 text-xs text-red-600">{errors.lines}</p>}
      </div>

      {lines.map((l, i) => (
        <fieldset key={l.key} className="space-y-2 rounded-lg border border-slate-200 p-3">
          <legend className="sr-only">{l.productName}</legend>
          <div className="flex items-center justify-between gap-2">
            <p className="font-medium">{l.productName}</p>
            <Button
              variant="ghost"
              aria-label={`Retirer ${l.productName}`}
              onClick={() => {
                setLines((ls) => ls.filter((_, j) => j !== i))
                touched()
              }}
            >
              <Trash2 className="size-4" aria-hidden />
            </Button>
          </div>
          <div role="radiogroup" aria-label="Sens" className="grid grid-cols-2 gap-2">
            {(['in', 'out'] as const).map((d) => (
              <button
                key={d}
                type="button"
                role="radio"
                aria-checked={l.direction === d}
                onClick={() => update(i, { direction: d })}
                className={
                  l.direction === d
                    ? 'inline-flex min-h-10 items-center justify-center gap-1 rounded-lg bg-brand-600 text-sm text-white'
                    : 'inline-flex min-h-10 items-center justify-center gap-1 rounded-lg border border-slate-300 text-sm'
                }
              >
                {d === 'in' ? <Plus className="size-4" aria-hidden /> : <Minus className="size-4" aria-hidden />}
                {d === 'in' ? 'Entrée' : 'Sortie'}
              </button>
            ))}
          </div>
          <div className="grid grid-cols-2 gap-2">
            <label className="block text-sm font-medium">
              Quantité
              <input
                inputMode="numeric"
                value={l.quantity}
                onChange={(e) => update(i, { quantity: e.target.value })}
                aria-invalid={!!errors[`qty-${i}`]}
                className={`mt-1 text-right tabular-nums ${input}`}
              />
            </label>
            <label className="block text-sm font-medium">
              Conditionnement
              <select
                value={l.packagingId}
                onChange={(e) => update(i, { packagingId: e.target.value })}
                className={`mt-1 bg-white ${input}`}
              >
                {l.packagings.map((k) => (
                  <option key={k.id} value={k.id}>
                    {k.name}
                    {k.is_base ? '' : ` (${k.units_per_package})`}
                  </option>
                ))}
              </select>
            </label>
          </div>
          {errors[`qty-${i}`] && <p className="text-xs text-red-600">{errors[`qty-${i}`]}</p>}
          {l.direction === 'in' && (
            <label className="block text-sm font-medium">
              Coût d'achat par conditionnement (facultatif)
              <MoneyInput
                inputMode="decimal"
                value={l.unitCost}
                placeholder="CUMP actuel"
                onChange={(e) => update(i, { unitCost: e.target.value })}
                aria-invalid={!!errors[`cost-${i}`]}
                className={`mt-1 text-right tabular-nums ${input}`}
              />
              {errors[`cost-${i}`] && <span className="mt-1 block text-xs font-normal text-red-600">{errors[`cost-${i}`]}</span>}
            </label>
          )}
        </fieldset>
      ))}

      <div>
        <label className="block text-sm font-medium">
          Motif (journalisé)
          <input
            value={reason}
            maxLength={255}
            onChange={(e) => {
              setReason(e.target.value)
              touched()
            }}
            aria-invalid={!!errors.reason}
            className={`mt-1 ${input}`}
          />
        </label>
        <div className="mt-2 flex flex-wrap gap-2">
          {REASONS.map((r) => (
            <button
              key={r}
              type="button"
              onClick={() => {
                setReason(r)
                touched()
              }}
              className="min-h-9 rounded-full border border-slate-300 px-3 text-xs hover:bg-slate-50"
            >
              {r}
            </button>
          ))}
        </div>
        {errors.reason && <p className="mt-1 text-xs text-red-600">{errors.reason}</p>}
      </div>

      {!depotId && <ErrorBox message="Sélectionnez d'abord un dépôt." />}
      {adjust.isError && <ErrorBox message={errorMessage(adjust.error)} />}
      <FormActions>
        <Button
          type="submit"
          loading={adjust.isPending}
          disabled={!depotId || lines.length === 0}
          className="min-h-12 sm:min-h-10"
        >
          Enregistrer l'ajustement
        </Button>
      </FormActions>
    </form>
  )
}
