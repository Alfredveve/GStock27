import { Plus, Search, Trash2 } from 'lucide-react'
import { useDeferredValue, useState, type ReactNode } from 'react'
import { useContainers, useProducts, useSupplier, useSupplierList, type NonCreditMethod } from '../../api/queries'
import type { Product } from '../../api/types'
import { Button, Card } from '../../components/ui'
import { PAYMENT_LABEL } from '../../lib/format'
import { compareDecimal, formatMoney } from '../../lib/money'
import { CashOutAlert } from '../cash/CashOutAlert'
import type { useCashOut } from '../cash/useCashOut'
import { lineTotal, MAX_PAYMENTS, type PaymentForm, type PurchaseLineForm, type PurchaseTotals, type ReturnForm } from './purchase'
import { MoneyInput } from '../../components/MoneyInput'
import { newUuid } from '../../lib/uuid'

const METHODS: NonCreditMethod[] = ['cash', 'mobile_money', 'card', 'bank_transfer']
export const INPUT =
  'block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

type Errors = Record<string, string>

/** Fournisseurs actifs (+ fournisseur présélectionné par `?supplier=`). */
export function SupplierSelect({ value, presetId, error, onChange }: { value: string; presetId?: string; error?: string; onChange: (id: string) => void }) {
  const suppliers = useSupplierList('', false)
  const preset = useSupplier(presetId)
  const options = (suppliers.data?.pages.flatMap((p) => p.items) ?? []).filter((s) => s.is_active)
  if (preset.data?.is_active && !options.some((s) => s.id === preset.data.id)) options.unshift(preset.data)
  return (
    <label className="block text-sm font-medium">
      Fournisseur
      <select value={value} onChange={(e) => onChange(e.target.value)} aria-invalid={!!error} className={`mt-1 ${INPUT}`}>
        <option value="">— Choisir —</option>
        {options.map((s) => (
          <option key={s.id} value={s.id}>
            {s.code} — {s.name}
          </option>
        ))}
      </select>
      {error && <span className="mt-1 block text-xs font-normal text-red-600">{error}</span>}
    </label>
  )
}

/** Recherche produit + lignes quantité × conditionnement × coût (achat direct ou commande). */
export function ProductLinesEditor({
  title,
  lines,
  errors,
  onChange,
}: {
  title: string
  lines: PurchaseLineForm[]
  errors: Errors
  onChange: (lines: PurchaseLineForm[]) => void
}) {
  const [search, setSearch] = useState('')
  const products = useProducts(useDeferredValue(search.trim()))
  const candidates = search.trim()
    ? (products.data ?? []).filter((p) => p.track_stock && p.kind === 'product').slice(0, 8)
    : []
  const add = (p: Product) => {
    const packagings = p.packagings.filter((k) => k.is_active && k.is_purchasable)
    const largest = packagings[packagings.length - 1]
    if (!largest) return
    onChange([...lines, { key: newUuid(), productName: p.name, packagings, packagingId: largest.id, quantity: '', unitCost: '' }])
    setSearch('')
  }
  const update = (i: number, patch: Partial<PurchaseLineForm>) => onChange(lines.map((l, j) => (j === i ? { ...l, ...patch } : l)))
  return (
    <Card title={title}>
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
      <ul className="mt-3 space-y-3">
        {lines.map((l, i) => {
          const err = errors[`qty-${i}`] ?? errors[`cost-${i}`] ?? errors[`dup-${i}`]
          return (
            <li key={l.key} className="space-y-2 rounded-lg border border-slate-200 p-3">
              <div className="flex items-center justify-between gap-2">
                <p className="font-medium">{l.productName}</p>
                <Button variant="ghost" aria-label={`Retirer ${l.productName}`} onClick={() => onChange(lines.filter((_, j) => j !== i))}>
                  <Trash2 className="size-4" aria-hidden />
                </Button>
              </div>
              <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
                <label className="block text-sm font-medium">
                  Quantité
                  <input
                    inputMode="numeric"
                    value={l.quantity}
                    onChange={(e) => update(i, { quantity: e.target.value })}
                    aria-invalid={!!errors[`qty-${i}`]}
                    className={`mt-1 text-right tabular-nums ${INPUT}`}
                  />
                </label>
                <label className="block text-sm font-medium">
                  Conditionnement
                  <select
                    value={l.packagingId}
                    onChange={(e) => update(i, { packagingId: e.target.value })}
                    aria-invalid={!!errors[`dup-${i}`]}
                    className={`mt-1 ${INPUT}`}
                  >
                    {l.packagings.map((k) => (
                      <option key={k.id} value={k.id}>
                        {k.name}
                        {k.is_base ? '' : ` (${k.units_per_package})`}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="col-span-2 block text-sm font-medium sm:col-span-1">
                  Coût unitaire
                  <MoneyInput
                    inputMode="decimal"
                    value={l.unitCost}
                    onChange={(e) => update(i, { unitCost: e.target.value })}
                    aria-invalid={!!errors[`cost-${i}`]}
                    className={`mt-1 text-right tabular-nums ${INPUT}`}
                  />
                </label>
              </div>
              {err && <p className="text-xs text-red-600">{err}</p>}
              <p className="text-right text-sm tabular-nums text-slate-600">= {formatMoney(lineTotal(l) ?? '0')}</p>
            </li>
          )
        })}
      </ul>
    </Card>
  )
}

/** Paiements partiels (le reste devient une dette fournisseur) + contrôle de la sortie d'espèces. */
export function PaymentsCard({
  payments,
  totals: t,
  errors,
  cashOut,
  cash,
  onChange,
}: {
  payments: PaymentForm[]
  totals: PurchaseTotals
  errors: Errors
  cashOut: string
  cash: ReturnType<typeof useCashOut>
  onChange: (payments: PaymentForm[]) => void
}) {
  const update = (i: number, patch: Partial<PaymentForm>) => onChange(payments.map((p, j) => (j === i ? { ...p, ...patch } : p)))
  const overpaid = compareDecimal(t.paid, t.total) > 0
  return (
    <Card title="Paiement">
      <p className="mb-2 text-sm text-slate-600">Sans paiement, tout le montant devient une dette envers le fournisseur.</p>
      <ul className="space-y-2">
        {payments.map((p, i) => (
          <li key={p.key} className="grid grid-cols-[1fr_1fr_auto] items-end gap-2">
            <label className="block text-sm font-medium">
              Moyen
              <select value={p.method} onChange={(e) => update(i, { method: e.target.value as NonCreditMethod })} className={`mt-1 ${INPUT}`}>
                {METHODS.map((m) => (
                  <option key={m} value={m}>
                    {PAYMENT_LABEL[m]}
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-sm font-medium">
              Montant
              <MoneyInput
                inputMode="decimal"
                value={p.amount}
                onChange={(e) => update(i, { amount: e.target.value })}
                aria-invalid={!!errors[`pay-${i}`]}
                className={`mt-1 text-right tabular-nums ${INPUT}`}
              />
            </label>
            <Button variant="ghost" aria-label="Retirer le paiement" onClick={() => onChange(payments.filter((_, j) => j !== i))}>
              <Trash2 className="size-4" aria-hidden />
            </Button>
            {p.method !== 'cash' && (
              <input
                value={p.reference}
                maxLength={100}
                placeholder="Référence (facultatif)"
                aria-label="Référence du paiement"
                onChange={(e) => update(i, { reference: e.target.value })}
                className={`col-span-3 ${INPUT}`}
              />
            )}
            {errors[`pay-${i}`] && <p className="col-span-3 text-xs text-red-600">{errors[`pay-${i}`]}</p>}
          </li>
        ))}
      </ul>
      {payments.length < MAX_PAYMENTS && (
        <Button
          variant="secondary"
          className="mt-2"
          onClick={() =>
            onChange([...payments, { key: newUuid(), method: 'cash', amount: compareDecimal(t.due, '0') > 0 ? t.due : '', reference: '' }])
          }
        >
          <Plus className="size-4" aria-hidden /> Paiement
        </Button>
      )}
      <dl className="mt-3 space-y-1 border-t border-slate-100 pt-3 text-sm">
        <div className="flex justify-between">
          <dt>Total</dt>
          <dd className="font-semibold tabular-nums">{formatMoney(t.total)}</dd>
        </div>
        <div className="flex justify-between">
          <dt>Payé maintenant</dt>
          <dd className="tabular-nums">{formatMoney(t.paid)}</dd>
        </div>
        <div className="flex justify-between">
          <dt>Dette fournisseur créée</dt>
          <dd className={overpaid ? 'font-semibold tabular-nums text-red-700' : 'font-semibold tabular-nums'}>
            {overpaid ? 'Paiements > total' : formatMoney(t.due)}
          </dd>
        </div>
      </dl>
      {errors.payments && <p className="mt-1 text-xs text-red-600">{errors.payments}</p>}
      <div className="mt-2">
        <CashOutAlert amount={cashOut} check={cash} />
      </div>
    </Card>
  )
}

/** Vides repris par le fournisseur à la livraison. */
export function ReturnsCard({ returns, errors, onChange }: { returns: ReturnForm[]; errors: Errors; onChange: (returns: ReturnForm[]) => void }) {
  const containers = useContainers()
  const active = (containers.data ?? []).filter((c) => c.is_active)
  const update = (i: number, patch: Partial<ReturnForm>) => onChange(returns.map((x, j) => (j === i ? { ...x, ...patch } : x)))
  return (
    <Card title="Vides rendus au fournisseur">
      <ul className="space-y-2">
        {returns.map((r, i) => (
          <li key={i} className="grid grid-cols-[1fr_6rem_auto] items-end gap-2">
            <select aria-label="Emballage" value={r.containerId} onChange={(e) => update(i, { containerId: e.target.value })} className={INPUT}>
              {active.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </select>
            <input
              inputMode="numeric"
              aria-label="Quantité rendue"
              value={r.quantity}
              onChange={(e) => update(i, { quantity: e.target.value })}
              aria-invalid={!!errors[`ret-${i}`]}
              className={`text-right tabular-nums ${INPUT}`}
            />
            <Button variant="ghost" aria-label="Retirer" onClick={() => onChange(returns.filter((_, j) => j !== i))}>
              <Trash2 className="size-4" aria-hidden />
            </Button>
          </li>
        ))}
      </ul>
      {active.length > 0 ? (
        <Button variant="secondary" className="mt-2" onClick={() => onChange([...returns, { containerId: active[0].id, quantity: '' }])}>
          <Plus className="size-4" aria-hidden /> Vides rendus
        </Button>
      ) : (
        <p className="text-sm text-slate-500">Aucun emballage consigné.</p>
      )}
      <p className="mt-2 text-xs text-slate-500">Les emballages pleins reçus sont comptés automatiquement selon la composition des conditionnements.</p>
    </Card>
  )
}

export function NotesField({ value, onChange, children = 'Notes' }: { value: string; onChange: (v: string) => void; children?: ReactNode }) {
  return (
    <label className="block text-sm font-medium">
      {children}
      <textarea value={value} maxLength={500} onChange={(e) => onChange(e.target.value)} rows={2} className={`mt-1 py-2 ${INPUT}`} />
    </label>
  )
}
