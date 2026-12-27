import { ArrowLeft, Search, Trash2 } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link, useNavigate } from 'react-router'
import { useCreateTransfer, useDepots, useProducts, useStock } from '../api/queries'
import type { Product } from '../api/types'
import { Button, Card, ErrorBox, FormActions } from '../components/ui'
import { useDepotLabel } from '../features/transfers/depots'
import { transferPayload, type TransferLineForm } from '../features/transfers/transfer'
import { errorMessage } from '../lib/api'
import { formatInt } from '../lib/money'
import { useAuth } from '../stores/auth'
import { newUuid } from '../lib/uuid'

const newKey = () => `transfert-${newUuid()}`
const input =
  'block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 aria-invalid:border-red-400'

/**
 * Transfert immédiat depuis le dépôt courant (Admin/Superuser, accès aux deux dépôts).
 * Sortie avec déconditionnement au CUMP source, entrée à la même valeur à destination.
 */
export function NewTransferPage() {
  const depotId = useAuth((s) => s.depotId)
  const user = useAuth((s) => s.user)
  const navigate = useNavigate()
  const create = useCreateTransfer(depotId)
  const depots = useDepots()
  const label = useDepotLabel()
  const stock = useStock(depotId)
  const [search, setSearch] = useState('')
  const products = useProducts(useDeferredValue(search.trim()))
  const [dest, setDest] = useState('')
  const [lines, setLines] = useState<TransferLineForm[]>([])
  const [notes, setNotes] = useState('')
  const [key, setKey] = useState(newKey)
  const [errors, setErrors] = useState<Record<string, string>>({})
  const touched = () => {
    setKey(newKey())
    create.reset()
  }
  const destinations = (depots.data ?? []).filter(
    (d) => d.is_active && d.id !== depotId && (!user || user.depot_ids.length === 0 || user.depot_ids.includes(d.id)),
  )
  const candidates = search.trim()
    ? (products.data ?? []).filter((p) => p.track_stock && p.kind === 'product').slice(0, 8)
    : []
  const add = (p: Product) => {
    const packagings = p.packagings.filter((k) => k.is_active)
    const largest = packagings[packagings.length - 1]
    if (!largest) return
    setLines((ls) => [...ls, { key: newUuid(), productId: p.id, productName: p.name, packagings, packagingId: largest.id, quantity: '' }])
    setSearch('')
    touched()
  }
  const update = (i: number, patch: Partial<TransferLineForm>) => {
    setLines((ls) => ls.map((l, j) => (j === i ? { ...l, ...patch } : l)))
    touched()
  }

  return (
    <form
      className="space-y-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (!depotId) return
        const r = transferPayload(depotId, dest, lines, notes)
        if (!r.ok) return setErrors(r.errors)
        setErrors({})
        create.mutate({ idempotency_key: key, ...r.value }, { onSuccess: (t) => navigate(`/transfers/${t.id}`, { replace: true }) })
      }}
    >
      <Link to="/transfers" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Transferts
      </Link>
      <h1 className="text-2xl font-extrabold">Nouveau transfert</h1>
      <Card>
        <p className="text-sm text-slate-600">
          Depuis <strong>{depotId ? label(depotId) : '—'}</strong>
        </p>
        <label className="mt-3 block text-sm font-medium">
          Vers
          <select
            value={dest}
            onChange={(e) => {
              setDest(e.target.value)
              touched()
            }}
            aria-invalid={!!errors.dest}
            className={`mt-1 ${input}`}
          >
            <option value="">— Choisir —</option>
            {destinations.map((d) => (
              <option key={d.id} value={d.id}>
                {d.code} — {d.name}
              </option>
            ))}
          </select>
          {errors.dest && <span className="mt-1 block text-xs font-normal text-red-600">{errors.dest}</span>}
        </label>
        {destinations.length === 0 && <p className="mt-2 text-sm text-slate-500">Aucun autre dépôt accessible.</p>}
      </Card>

      <Card title="Produits">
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
                  <span className="text-xs text-slate-500">
                    {formatInt(stock.data?.get(p.id) ?? 0)} {p.packagings[0]?.name ?? ''}s
                  </span>
                </button>
              </li>
            ))}
          </ul>
        )}
        {errors.lines && <p className="mt-1 text-xs text-red-600">{errors.lines}</p>}
        <ul className="mt-3 space-y-3">
          {lines.map((l, i) => (
            <li key={l.key} className="space-y-2 rounded-lg border border-slate-200 p-3">
              <div className="flex items-center justify-between gap-2">
                <div>
                  <p className="font-medium">{l.productName}</p>
                  <p className="text-xs text-slate-500">
                    Disponible : {formatInt(stock.data?.get(l.productId) ?? 0)} {l.packagings[0]?.name ?? ''}s
                  </p>
                </div>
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
                  <select value={l.packagingId} onChange={(e) => update(i, { packagingId: e.target.value })} className={`mt-1 ${input}`}>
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
            </li>
          ))}
        </ul>
      </Card>
      <label className="block text-sm font-medium">
        Notes
        <textarea
          value={notes}
          maxLength={500}
          rows={2}
          onChange={(e) => {
            setNotes(e.target.value)
            touched()
          }}
          className={`mt-1 py-2 ${input}`}
        />
      </label>
      <p className="text-xs text-slate-500">
        Transfert immédiat : le stock sort d'ici (casiers ouverts si besoin) et entre à destination à la même valeur.
      </p>
      {create.isError && <ErrorBox message={errorMessage(create.error)} />}
      <FormActions>
        <Button type="submit" loading={create.isPending} disabled={lines.length === 0} className="min-h-12 sm:min-h-10">
          Transférer
        </Button>
      </FormActions>
    </form>
  )
}
