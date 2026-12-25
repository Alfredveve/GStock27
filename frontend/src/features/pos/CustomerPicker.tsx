import { UserRound, X } from 'lucide-react'
import { Popover } from 'radix-ui'
import { useDeferredValue, useState } from 'react'
import { usePosCustomers } from '../offline/posData'
import { Spinner } from '../../components/ui'
import { formatMoney } from '../../lib/money'
import { useCart } from './cart'

/**
 * Client de la vente. Sans client choisi, la vente part comme client de passage (téléphone saisi
 * à l'encaissement). `quote` : un devis ne se transforme qu'avec un client.
 */
export function CustomerPicker({ quote = false }: { quote?: boolean }) {
  const customer = useCart((s) => s.customer)
  const setCustomer = useCart((s) => s.setCustomer)
  const [open, setOpen] = useState(false)
  const [search, setSearch] = useState('')
  const deferred = useDeferredValue(search.trim())
  const list = usePosCustomers(open ? deferred : '')

  if (customer) {
    return (
      <div className="flex items-center justify-between gap-2 rounded-lg border border-brand-100 bg-brand-50 px-3 py-2 text-sm">
        <div className="min-w-0">
          <p className="truncate font-medium">{customer.name}</p>
          <p className="text-xs text-slate-600">
            Solde dû {formatMoney(customer.balance)} · plafond {formatMoney(customer.credit_limit)}
          </p>
        </div>
        <button
          type="button"
          aria-label="Retirer le client"
          onClick={() => setCustomer(null)}
          className="grid size-10 place-items-center rounded-lg text-slate-500 hover:bg-white"
        >
          <X className="size-4" aria-hidden />
        </button>
      </div>
    )
  }

  return (
    <Popover.Root open={open} onOpenChange={setOpen}>
      <Popover.Trigger className="inline-flex min-h-10 w-full items-center gap-2 rounded-lg border border-dashed border-slate-300 px-3 text-sm text-slate-600 hover:bg-slate-50">
        <UserRound className="size-4" aria-hidden />
        {quote ? 'Client obligatoire pour ce devis' : 'Choisir un client (sinon client de passage)'}
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="start"
          sideOffset={4}
          className="z-50 w-[min(22rem,calc(100vw-2rem))] rounded-lg border border-slate-200 bg-white p-2 shadow-lg"
        >
          <input
            autoFocus
            type="search"
            placeholder="Nom, code ou téléphone"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            className="mb-2 min-h-10 w-full rounded-md border border-slate-300 px-3 text-sm outline-brand-500"
          />
          {list.isPending ? (
            <Spinner />
          ) : (
            <ul className="max-h-64 overflow-y-auto">
              {(list.data ?? []).map((c) => (
                <li key={c.id}>
                  <button
                    type="button"
                    onClick={() => {
                      setCustomer({
                        id: c.id,
                        code: c.code,
                        name: c.name,
                        balance: c.balance,
                        credit_limit: c.credit_limit,
                      })
                      setOpen(false)
                    }}
                    className="w-full rounded-md px-3 py-2 text-left text-sm hover:bg-brand-50"
                  >
                    <span className="font-medium">{c.name}</span>{' '}
                    <span className="text-xs text-slate-500">
                      {c.code}
                      {c.phone && ` · ${c.phone}`}
                    </span>
                  </button>
                </li>
              ))}
              {list.data?.length === 0 && (
                <li className="px-3 py-2 text-sm text-slate-500">
                  Aucun client. Créez-le dans la page Clients (nom et téléphone obligatoires).
                </li>
              )}
            </ul>
          )}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  )
}
