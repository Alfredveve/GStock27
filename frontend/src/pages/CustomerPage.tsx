import { DataTable } from '../components/DataTable'
import { ArrowLeft, HandCoins, Pencil, Phone } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useCustomer, useCustomerContainers, useCustomerLedger } from '../api/queries'
import type { Customer, LedgerEntry } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, KpiCard, Spinner } from '../components/ui'
import { creditStatus } from '../features/customers/credit'
import { CustomerForm } from '../features/customers/CustomerForm'
import { PaymentForm } from '../features/customers/PaymentForm'
import { PaymentTermCard } from '../features/customers/PaymentTermCard'
import { isZero } from '../features/pos/totals'
import { errorMessage } from '../lib/api'
import { dateTime, PAYMENT_LABEL } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'
import { isManager, useAuth } from '../stores/auth'

const ENTRY_LABEL: Record<LedgerEntry['entry_type'], string> = {
  sale_credit: 'Vente à crédit',
  payment: 'Règlement',
  sale_cancel: 'Annulation de vente',
  sale_return: 'Retour de vente',
}

function Ledger({ customerId }: { customerId: string }) {
  const q = useCustomerLedger(customerId)
  const entries = q.data?.pages.flatMap((p) => p.items) ?? []
  if (q.isPending) return <Spinner />
  if (q.isError) return <ErrorBox message={errorMessage(q.error)} />
  if (entries.length === 0) return <p className="text-sm text-slate-500">Aucune opération.</p>
  return (
    <>
      <DataTable
        bare
        label="Historique du compte"
        rows={entries}
        rowKey={(e) => String(e.id)}
        columns={[
          { key: 'date', header: 'Date', cell: (e) => <span className="whitespace-nowrap">{dateTime(e.created_at)}</span> },
          {
            key: 'op',
            header: 'Opération',
            primary: true,
            cell: (e) => (
              <span className="font-medium">
                {ENTRY_LABEL[e.entry_type]}
                {e.payment_method && ` · ${PAYMENT_LABEL[e.payment_method]}`}
              </span>
            ),
          },
          {
            key: 'doc',
            header: 'Pièce',
            cell: (e) =>
              e.sale_number && e.reference_id ? (
                <Link to={`/sales/${e.reference_id}`} className="whitespace-nowrap text-brand-700 underline">
                  {e.sale_number}
                </Link>
              ) : (
                e.entry_type === 'payment' && e.reference_id ? `réf. ${e.reference_id}` : '—'
              ),
          },
          { key: 'user', header: 'Par', hideOnMobile: true, cell: (e) => e.user_name },
          {
            key: 'amount',
            header: 'Montant',
            align: 'right',
            cell: (e) => {
              const debt = e.entry_type === 'sale_credit'
              return (
                <span className={debt ? 'font-semibold text-red-700' : 'font-semibold text-emerald-700'}>
                  {debt ? '+' : '−'}
                  {formatMoney(e.entry_type === 'sale_credit' ? e.amount : e.amount.replace(/^-/, ''))}
                </span>
              )
            },
          },
        ]}
      />
      {q.hasNextPage && (
        <Button variant="secondary" className="mt-2 w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </>
  )
}

function Containers({ customerId }: { customerId: string }) {
  const q = useCustomerContainers(customerId)
  if (q.isPending || q.isError || q.data.items.length === 0) return null
  return (
    <Card title="Emballages détenus">
      <ul className="space-y-1 text-sm">
        {q.data.items.map((i) => (
          <li key={i.container_id} className="flex justify-between">
            <span>{i.name}</span>
            <span className="tabular-nums">
              {formatInt(i.quantity)} · {formatMoney(i.deposit_value)}
            </span>
          </li>
        ))}
      </ul>
      <p className="mt-2 flex justify-between border-t border-slate-100 pt-2 text-sm font-semibold">
        <span>Valeur de consigne</span>
        <span className="tabular-nums">{formatMoney(q.data.total_deposit_value)}</span>
      </p>
    </Card>
  )
}

function CustomerView({ customer }: { customer: Customer }) {
  const [sheet, setSheet] = useState<'edit' | 'pay' | null>(null)
  const manager = isManager(useAuth((s) => s.user))
  const s = creditStatus(customer)
  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="flex flex-wrap items-center gap-2 text-2xl font-extrabold">
            {customer.name}
            {!customer.is_active && (
              <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
            )}
          </h1>
          <p className="text-sm text-slate-500">
            {customer.code}
            {customer.address && ` · ${customer.address}`}
          </p>
          {customer.phone && (
            <a href={`tel:${customer.phone}`} className="inline-flex items-center gap-1 text-sm text-brand-700">
              <Phone className="size-3.5" aria-hidden /> {customer.phone}
            </a>
          )}
        </div>
        <Button variant="secondary" onClick={() => setSheet('edit')}>
          <Pencil className="size-4" aria-hidden /> Modifier
        </Button>
      </header>

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-3 sm:gap-4">
        <KpiCard
          label={isZero(s.advance) ? 'Dû' : 'Avoir'}
          value={formatMoney(isZero(s.advance) ? s.due : s.advance)}
          danger={!isZero(s.due)}
        />
        <KpiCard label="Plafond" value={formatMoney(customer.credit_limit)} />
        <KpiCard
          label="Disponible"
          value={formatMoney(s.available)}
          hint={s.overLimit ? 'Encours supérieur au plafond.' : undefined}
          alert={s.overLimit}
        />
      </div>
      {!isZero(s.due) && (
        <div className="flex justify-end">
          <Button onClick={() => setSheet('pay')} className="min-h-12 w-full sm:min-h-10 sm:w-auto">
            <HandCoins className="size-4" aria-hidden /> Encaisser un règlement
          </Button>
        </div>
      )}

      {manager && <PaymentTermCard customerId={customer.id} />}
      <Containers customerId={customer.id} />
      <Card title="Historique du compte">
        <Ledger customerId={customer.id} />
      </Card>

      <Sheet open={sheet === 'edit'} onOpenChange={(o) => setSheet(o ? 'edit' : null)} title="Modifier le client">
        {sheet === 'edit' && <CustomerForm customer={customer} onDone={() => setSheet(null)} />}
      </Sheet>
      <Sheet open={sheet === 'pay'} onOpenChange={(o) => setSheet(o ? 'pay' : null)} title={`Règlement — ${customer.name}`}>
        {sheet === 'pay' && <PaymentForm customer={customer} onDone={() => setSheet(null)} />}
      </Sheet>
    </>
  )
}

export function CustomerPage() {
  const { id } = useParams()
  const q = useCustomer(id)
  return (
    <div className="space-y-3">
      <Link to="/customers" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Clients
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <CustomerView customer={q.data} />}
    </div>
  )
}
