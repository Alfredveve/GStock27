import { Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { downloadInvoice, useCustomers, useIssueInvoice } from '../../api/queries'
import type { SaleResponse } from '../../api/types'
import { Button, ErrorBox, FormActions, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'

/**
 * Émission de la facture d'une vente : client de la vente, ou client choisi pour une vente
 * anonyme. Définitive : numéro continu, contenu figé, la vente ne peut plus être annulée.
 */
export function IssueInvoiceForm({ sale, onDone }: { sale: SaleResponse; onDone: () => void }) {
  const issue = useIssueInvoice(sale.id)
  const [search, setSearch] = useState('')
  const deferred = useDeferredValue(search.trim())
  const anonymous = sale.customer_id === null
  const customers = useCustomers(anonymous ? deferred : '')
  const [picked, setPicked] = useState<{ id: string; name: string } | null>(null)
  const customerName = anonymous ? picked?.name : sale.customer_name
  const ready = !anonymous || picked !== null

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault()
        if (!ready) return
        issue.mutate(anonymous ? (picked?.id ?? null) : null, {
          onSuccess: (inv) => {
            onDone()
            void downloadInvoice(inv.id)
          },
        })
      }}
    >
      {anonymous ? (
        <fieldset className="space-y-2">
          <legend className="text-sm font-medium">Facturer à</legend>
          <label className="relative block">
            <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
            <input
              type="search"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Nom, code ou téléphone"
              aria-label="Rechercher un client"
              className="min-h-11 w-full rounded-lg border border-slate-300 pr-3 pl-9 outline-brand-500"
            />
          </label>
          {customers.isPending ? (
            <Spinner />
          ) : (
            <ul className="max-h-56 divide-y divide-slate-100 overflow-y-auto rounded-lg border border-slate-200">
              {(customers.data ?? []).map((c) => (
                <li key={c.id}>
                  <label className="flex min-h-11 cursor-pointer items-center gap-2 px-3 text-sm">
                    <input
                      type="radio"
                      name="customer"
                      checked={picked?.id === c.id}
                      onChange={() => setPicked({ id: c.id, name: c.name })}
                      className="size-5 accent-brand-600"
                    />
                    <span className="font-medium">{c.name}</span>
                    <span className="text-xs text-slate-500">{c.code}</span>
                  </label>
                </li>
              ))}
              {customers.data?.length === 0 && <li className="p-3 text-sm text-slate-500">Aucun client.</li>}
            </ul>
          )}
        </fieldset>
      ) : (
        <p className="text-sm">
          Client : <strong>{sale.customer_name}</strong>
        </p>
      )}
      <p className="flex justify-between rounded-lg bg-slate-50 px-3 py-2 text-sm">
        <span>Vente {sale.number}</span>
        <strong className="tabular-nums">{formatMoney(sale.total)}</strong>
      </p>
      <p className="rounded-lg border border-amber-300 bg-amber-50 p-3 text-sm text-amber-900">
        Facture définitive{customerName ? ` au nom de ${customerName}` : ''} : numéro attribué, contenu figé (coordonnées,
        prix, paiements). La vente ne pourra plus être annulée ; les corrections passent par un retour.
      </p>
      {issue.isError && <ErrorBox message={errorMessage(issue.error)} />}
      <FormActions>
        <Button type="submit" disabled={!ready} loading={issue.isPending} className="min-h-12 sm:min-h-10">
          Émettre la facture
        </Button>
      </FormActions>
    </form>
  )
}
