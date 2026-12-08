import { ArrowLeft, Plus, Search, Trash2 } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useNavigate, useSearchParams } from 'react-router'
import { useContainers, useCreatePurchase, useProducts, useSupplier, useSupplierList, type NonCreditMethod } from '../api/queries'
import type { Product } from '../api/types'
import { Button, Card, ErrorBox } from '../components/ui'
import { CashOutAlert } from '../features/cash/CashOutAlert'
import { useCashOut } from '../features/cash/useCashOut'
import { lineTotal, purchasePayload, totals, type PurchaseForm } from '../features/purchases/purchase'
import { errorMessage } from '../lib/api'
import { PAYMENT_LABEL } from '../lib/format'
import { addDecimal, compareDecimal, formatMoney, parseAmountInput } from '../lib/money'
import { useAuth } from '../stores/auth'

const METHODS: NonCreditMethod[] = ['cash', 'mobile_money', 'card', 'bank_transfer']
const newKey = () => `achat-${crypto.randomUUID()}`
const input =
  'block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

/**
 * Réception d'un achat (Admin/Superuser) : entrée en stock au coût saisi, paiements partiels
 * (le reste devient une dette fournisseur), vides repris. Clé d'idempotence renouvelée à
 * chaque modification et conservée en cas d'échec réseau.
 */
export function NewPurchasePage() {
  const depotId = useAuth((s) => s.depotId)
  const navigate = useNavigate()
  const [params] = useSearchParams()
  const create = useCreatePurchase(depotId)
  const suppliers = useSupplierList('', false)
  const preset = useSupplier(params.get('supplier') ?? undefined)
  const containers = useContainers()
  const [search, setSearch] = useState('')
  const products = useProducts(useDeferredValue(search.trim()))
  const [f, setF] = useState<PurchaseForm>(() => ({
    supplierId: params.get('supplier') ?? '',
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
  const cashOut = f.payments
    .filter((p) => p.method === 'cash')
    .reduce((s, p) => addDecimal(s, parseAmountInput(p.amount) ?? '0'), '0')
  const cash = useCashOut(cashOut)

  const options = (suppliers.data?.pages.flatMap((p) => p.items) ?? []).filter((s) => s.is_active)
  if (preset.data?.is_active && !options.some((s) => s.id === preset.data.id)) options.unshift(preset.data)
  const candidates = search.trim()
    ? (products.data ?? []).filter((p) => p.track_stock && p.kind === 'product').slice(0, 8)
    : []
  const add = (p: Product) => {
    const packagings = p.packagings.filter((k) => k.is_active && k.is_purchasable)
    const largest = packagings[packagings.length - 1]
    if (!largest) return
    set({
      lines: [...f.lines, { key: crypto.randomUUID(), productName: p.name, packagings, packagingId: largest.id, quantity: '', unitCost: '' }],
    })
    setSearch('')
  }
  const updateLine = (i: number, patch: Partial<PurchaseForm['lines'][number]>) =>
    set({ lines: f.lines.map((l, j) => (j === i ? { ...l, ...patch } : l)) })
  const updatePay = (i: number, patch: Partial<PurchaseForm['payments'][number]>) =>
    set({ payments: f.payments.map((p, j) => (j === i ? { ...p, ...patch } : p)) })
  const overpaid = compareDecimal(t.paid, t.total) > 0

  return (
    <form
      className="space-y-3 pb-4"
      onSubmit={(e) => {
        e.preventDefault()
        const r = purchasePayload(f)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        if (cash.blocked) return
        create.mutate({ idempotency_key: key, ...r.value }, { onSuccess: (p) => navigate(`/purchases/${p.id}`, { replace: true }) })
      }}
    >
      <Link to="/purchases" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Achats
      </Link>
      <h1 className="text-2xl font-extrabold">Nouvel achat</h1>

      <Card>
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="block text-sm font-medium">
            Fournisseur
            <select
              value={f.supplierId}
              onChange={(e) => set({ supplierId: e.target.value })}
              aria-invalid={!!errors.supplier}
              className={`mt-1 ${input}`}
            >
              <option value="">— Choisir —</option>
              {options.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.code} — {s.name}
                </option>
              ))}
            </select>
            {errors.supplier && <span className="mt-1 block text-xs font-normal text-red-600">{errors.supplier}</span>}
          </label>
          <label className="block text-sm font-medium">
            Référence fournisseur (BL, facture)
            <input value={f.supplierReference} maxLength={100} onChange={(e) => set({ supplierReference: e.target.value })} className={`mt-1 ${input}`} />
          </label>
        </div>
      </Card>

      <Card title="Produits reçus">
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
          {f.lines.map((l, i) => (
            <li key={l.key} className="space-y-2 rounded-lg border border-slate-200 p-3">
              <div className="flex items-center justify-between gap-2">
                <p className="font-medium">{l.productName}</p>
                <Button variant="ghost" aria-label={`Retirer ${l.productName}`} onClick={() => set({ lines: f.lines.filter((_, j) => j !== i) })}>
                  <Trash2 className="size-4" aria-hidden />
                </Button>
              </div>
              <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
                <label className="block text-sm font-medium">
                  Quantité
                  <input
                    inputMode="numeric"
                    value={l.quantity}
                    onChange={(e) => updateLine(i, { quantity: e.target.value })}
                    aria-invalid={!!errors[`qty-${i}`]}
                    className={`mt-1 text-right tabular-nums ${input}`}
                  />
                </label>
                <label className="block text-sm font-medium">
                  Conditionnement
                  <select value={l.packagingId} onChange={(e) => updateLine(i, { packagingId: e.target.value })} className={`mt-1 ${input}`}>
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
                  <input
                    inputMode="decimal"
                    value={l.unitCost}
                    onChange={(e) => updateLine(i, { unitCost: e.target.value })}
                    aria-invalid={!!errors[`cost-${i}`]}
                    className={`mt-1 text-right tabular-nums ${input}`}
                  />
                </label>
              </div>
              {(errors[`qty-${i}`] || errors[`cost-${i}`]) && (
                <p className="text-xs text-red-600">{errors[`qty-${i}`] ?? errors[`cost-${i}`]}</p>
              )}
              <p className="text-right text-sm tabular-nums text-slate-600">= {formatMoney(lineTotal(l) ?? '0')}</p>
            </li>
          ))}
        </ul>
      </Card>

      <Card title="Paiement">
        <p className="mb-2 text-sm text-slate-600">Sans paiement, tout le montant devient une dette envers le fournisseur.</p>
        <ul className="space-y-2">
          {f.payments.map((p, i) => (
            <li key={p.key} className="grid grid-cols-[1fr_1fr_auto] items-end gap-2">
              <label className="block text-sm font-medium">
                Moyen
                <select value={p.method} onChange={(e) => updatePay(i, { method: e.target.value as NonCreditMethod })} className={`mt-1 ${input}`}>
                  {METHODS.map((m) => (
                    <option key={m} value={m}>
                      {PAYMENT_LABEL[m]}
                    </option>
                  ))}
                </select>
              </label>
              <label className="block text-sm font-medium">
                Montant
                <input
                  inputMode="decimal"
                  value={p.amount}
                  onChange={(e) => updatePay(i, { amount: e.target.value })}
                  aria-invalid={!!errors[`pay-${i}`]}
                  className={`mt-1 text-right tabular-nums ${input}`}
                />
              </label>
              <Button variant="ghost" aria-label="Retirer le paiement" onClick={() => set({ payments: f.payments.filter((_, j) => j !== i) })}>
                <Trash2 className="size-4" aria-hidden />
              </Button>
              {p.method !== 'cash' && (
                <input
                  value={p.reference}
                  maxLength={100}
                  placeholder="Référence (facultatif)"
                  aria-label="Référence du paiement"
                  onChange={(e) => updatePay(i, { reference: e.target.value })}
                  className={`col-span-3 ${input}`}
                />
              )}
              {errors[`pay-${i}`] && <p className="col-span-3 text-xs text-red-600">{errors[`pay-${i}`]}</p>}
            </li>
          ))}
        </ul>
        {f.payments.length < 10 && (
          <Button
            variant="secondary"
            className="mt-2"
            onClick={() =>
              set({
                payments: [
                  ...f.payments,
                  { key: crypto.randomUUID(), method: 'cash', amount: compareDecimal(t.due, '0') > 0 ? t.due : '', reference: '' },
                ],
              })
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

      <Card title="Vides rendus au fournisseur">
        <ul className="space-y-2">
          {f.returns.map((r, i) => (
            <li key={i} className="grid grid-cols-[1fr_6rem_auto] items-end gap-2">
              <select
                aria-label="Emballage"
                value={r.containerId}
                onChange={(e) => set({ returns: f.returns.map((x, j) => (j === i ? { ...x, containerId: e.target.value } : x)) })}
                className={input}
              >
                {(containers.data ?? []).filter((c) => c.is_active).map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
              </select>
              <input
                inputMode="numeric"
                aria-label="Quantité rendue"
                value={r.quantity}
                onChange={(e) => set({ returns: f.returns.map((x, j) => (j === i ? { ...x, quantity: e.target.value } : x)) })}
                aria-invalid={!!errors[`ret-${i}`]}
                className={`text-right tabular-nums ${input}`}
              />
              <Button variant="ghost" aria-label="Retirer" onClick={() => set({ returns: f.returns.filter((_, j) => j !== i) })}>
                <Trash2 className="size-4" aria-hidden />
              </Button>
            </li>
          ))}
        </ul>
        {(containers.data ?? []).some((c) => c.is_active) ? (
          <Button
            variant="secondary"
            className="mt-2"
            onClick={() => {
              const first = (containers.data ?? []).find((c) => c.is_active)
              if (first) set({ returns: [...f.returns, { containerId: first.id, quantity: '' }] })
            }}
          >
            <Plus className="size-4" aria-hidden /> Vides rendus
          </Button>
        ) : (
          <p className="text-sm text-slate-500">Aucun emballage consigné.</p>
        )}
        <p className="mt-2 text-xs text-slate-500">Les emballages pleins reçus sont comptés automatiquement selon la composition des conditionnements.</p>
      </Card>

      <label className="block text-sm font-medium">
        Notes
        <textarea value={f.notes} maxLength={500} onChange={(e) => set({ notes: e.target.value })} rows={2} className={`mt-1 py-2 ${input}`} />
      </label>
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <Button type="submit" loading={create.isPending} disabled={f.lines.length === 0 || cash.blocked} className="min-h-12 w-full">
        Réceptionner — {formatMoney(t.total)}
      </Button>
    </form>
  )
}
