import { DataTable } from '../components/DataTable'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { useOverdueCustomers } from '../api/queries'
import { errorMessage } from '../lib/api'
import { formatMoney } from '../lib/money'

/** Date seule (AAAA-MM-JJ, fuseau métier côté serveur) affichée en JJ/MM/AAAA. */
function dayLabel(iso: string): string {
  const [y, m, d] = iso.split('-')
  return y && m && d ? `${d}/${m}/${y}` : iso
}

/** Relances : clients dont une dette non soldée dépasse leur délai de paiement. */
export function RelancesPage() {
  const q = useOverdueCustomers()
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  return (
    <div className="space-y-4">
      <header>
        <h1 className="text-2xl font-extrabold">Relances clients</h1>
        <p className="text-sm text-slate-500">
          Dettes non soldées au-delà du délai de paiement de chaque client, du plus gros montant échu au plus petit.
        </p>
      </header>
      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : items.length === 0 ? (
        <Card>
          <p className="text-sm text-slate-600">Aucun client en retard.</p>
        </Card>
      ) : (
        <DataTable
          label="Clients en retard"
          rows={items}
          rowKey={(r) => r.customer_id}
          rowLink={(r) => `/customers/${r.customer_id}`}
          columns={[
            {
              key: 'name',
              header: 'Client',
              primary: true,
              cell: (r) => (
                <span>
                  {r.name} <span className="text-slate-500">{r.code}</span>
                </span>
              ),
            },
            {
              key: 'overdue',
              header: 'En retard',
              align: 'right',
              cell: (r) => <span className="font-semibold text-red-700">{formatMoney(r.overdue_amount)}</span>,
            },
            { key: 'balance', header: 'Dû total', align: 'right', hideOnMobile: true, cell: (r) => formatMoney(r.balance) },
            {
              key: 'oldest',
              header: 'Échéance la plus ancienne',
              cell: (r) => <span className="whitespace-nowrap">{dayLabel(r.oldest_overdue_date)}</span>,
            },
            {
              key: 'term',
              header: 'Délai',
              align: 'right',
              hideOnMobile: true,
              cell: (r) => `${r.payment_term_days} j`,
            },
          ]}
        />
      )}
      {q.hasNextPage && (
        <Button variant="secondary" className="w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </div>
  )
}
