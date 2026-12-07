import { Search, X } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { useCustomerContainers, useCustomerList, useSupplierContainers, useSupplierList } from '../../api/queries'
import type { ContainerBalances } from '../../api/types'
import { formatInt } from '../../lib/money'

function Balances({ data, label }: { data: ContainerBalances | undefined; label: string }) {
  if (!data) return null
  return (
    <p className="mt-1 text-xs text-slate-600">
      {label} :{' '}
      {data.items.length === 0 ? 'aucun' : data.items.map((i) => `${formatInt(i.quantity)} ${i.name}`).join(' · ')}
    </p>
  )
}

function CustomerHeld({ id }: { id: string }) {
  return <Balances data={useCustomerContainers(id).data} label="Emballages détenus" />
}

function SupplierOwed({ id }: { id: string }) {
  return <Balances data={useSupplierContainers(id).data} label="Emballages dus" />
}

/** Recherche d'un client ou d'un fournisseur actif, avec ses soldes d'emballages. */
export function PartyPicker({
  kind,
  value,
  onChange,
  error,
}: {
  kind: 'customer' | 'supplier'
  value: { id: string; name: string } | null
  onChange: (v: { id: string; name: string } | null) => void
  error?: string
}) {
  const [search, setSearch] = useState('')
  const q = useDeferredValue(search.trim())
  const customers = useCustomerList(kind === 'customer' ? q : '', false)
  const suppliers = useSupplierList(kind === 'supplier' ? q : '', false)
  const source = kind === 'customer' ? customers : suppliers
  const results = q ? (source.data?.pages.flatMap((p) => p.items) ?? []).filter((x) => x.is_active).slice(0, 6) : []
  const label = kind === 'customer' ? 'Client' : 'Fournisseur'

  if (value) {
    return (
      <div>
        <p className="text-sm font-medium">{label}</p>
        <div className="mt-1 flex min-h-11 items-center justify-between rounded-lg border border-slate-300 px-3">
          <span>{value.name}</span>
          <button type="button" aria-label={`Changer de ${label.toLowerCase()}`} onClick={() => onChange(null)} className="p-1 text-slate-500">
            <X className="size-4" aria-hidden />
          </button>
        </div>
        {kind === 'customer' ? <CustomerHeld id={value.id} /> : <SupplierOwed id={value.id} />}
      </div>
    )
  }
  return (
    <div>
      <label className="relative block text-sm font-medium">
        {label}
        <Search className="absolute bottom-3.5 left-3 size-4 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Nom ou code"
          aria-invalid={!!error}
          className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 font-normal outline-brand-500 aria-invalid:border-red-400"
        />
      </label>
      {results.length > 0 && (
        <ul className="mt-1 divide-y divide-slate-100 rounded-lg border border-slate-200">
          {results.map((r) => (
            <li key={r.id}>
              <button
                type="button"
                onClick={() => {
                  onChange({ id: r.id, name: r.name })
                  setSearch('')
                }}
                className="flex min-h-11 w-full items-center justify-between px-3 text-left text-sm hover:bg-slate-50"
              >
                <span>{r.name}</span>
                <span className="text-xs text-slate-500">{r.code}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      {error && <p className="mt-1 text-xs text-red-600">{error}</p>}
    </div>
  )
}
