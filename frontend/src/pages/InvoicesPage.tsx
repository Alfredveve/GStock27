import { ArrowLeft, Download, Search } from 'lucide-react'
import { useDeferredValue, useState } from 'react'
import { Link } from 'react-router'
import { downloadInvoice, useInvoices } from '../api/queries'
import { Button, ErrorBox, Spinner } from '../components/ui'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { formatMoney } from '../lib/money'
import { useAuth } from '../stores/auth'

export function InvoicesPage() {
  const depotId = useAuth((s) => s.depotId)
  const [search, setSearch] = useState('')
  const q = useDeferredValue(search.trim())
  const list = useInvoices(depotId, q)
  const invoices = list.data?.pages.flatMap((p) => p.items) ?? []

  return (
    <div className="space-y-3">
      <Link to="/sales" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Ventes
      </Link>
      <h1 className="text-xl font-semibold">Factures</h1>
      <label className="relative block">
        <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-slate-400" aria-hidden />
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Numéro de facture ou de vente"
          aria-label="Rechercher une facture"
          className="min-h-11 w-full rounded-lg border border-slate-300 bg-white pr-3 pl-9 outline-brand-500"
        />
      </label>
      {list.isPending ? (
        <Spinner />
      ) : list.isError ? (
        <ErrorBox message={errorMessage(list.error)} />
      ) : invoices.length === 0 ? (
        <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">Aucune facture.</p>
      ) : (
        <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
          {invoices.map((f) => (
            <li key={f.id} className="flex min-h-14 items-center gap-3 px-4 py-3">
              <div className="min-w-0 flex-1">
                <p className="font-medium">{f.number}</p>
                <p className="truncate text-sm text-slate-700">{f.buyer.name}</p>
                <p className="truncate text-xs text-slate-500">
                  {dateTime(f.issued_at)} · {f.issued_by_name} ·{' '}
                  <Link to={`/sales/${f.sale_id}`} className="underline">
                    vente {f.sale_number}
                  </Link>
                </p>
              </div>
              <p className="font-semibold tabular-nums">{formatMoney(f.total)}</p>
              <Button variant="ghost" aria-label={`Télécharger ${f.number} en PDF`} onClick={() => downloadInvoice(f.id)}>
                <Download className="size-4" aria-hidden /> PDF
              </Button>
            </li>
          ))}
        </ul>
      )}
      {list.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={list.isFetchingNextPage} onClick={() => list.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
