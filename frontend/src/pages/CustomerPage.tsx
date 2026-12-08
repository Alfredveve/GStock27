import { ArrowLeft, HandCoins, Pencil, Phone } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useCustomer, useCustomerContainers, useCustomerLedger } from '../api/queries'
import type { Customer, LedgerEntry } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { creditStatus } from '../features/customers/credit'
import { CustomerForm } from '../features/customers/CustomerForm'
import { PaymentForm } from '../features/customers/PaymentForm'
import { isZero } from '../features/pos/totals'
import { errorMessage } from '../lib/api'
import { dateTime, PAYMENT_LABEL } from '../lib/format'
import { formatInt, formatMoney } from '../lib/money'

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
      <ul className="divide-y divide-slate-100">
        {entries.map((e) => {
          const debt = e.entry_type === 'sale_credit'
          return (
            <li key={e.id} className="flex items-start justify-between gap-3 py-2 text-sm">
              <div className="min-w-0">
                <p className="font-medium">
                  {ENTRY_LABEL[e.entry_type]}
                  {e.payment_method && ` · ${PAYMENT_LABEL[e.payment_method]}`}
                </p>
                <p className="text-xs text-slate-500">
                  {dateTime(e.created_at)} · {e.user_name}
                  {e.sale_number && e.reference_id && (
                    <>
                      {' · '}
                      <Link to={`/sales/${e.reference_id}`} className="whitespace-nowrap text-brand-700 underline">
                        {e.sale_number}
                      </Link>
                    </>
                  )}
                  {e.entry_type === 'payment' && e.reference_id && ` · réf. ${e.reference_id}`}
                </p>
              </div>
              <p className={debt ? 'font-semibold tabular-nums text-red-700' : 'font-semibold tabular-nums text-emerald-700'}>
                {debt ? '+' : '−'}
                {formatMoney(debt ? e.amount : e.amount.replace(/^-/, ''))}
              </p>
            </li>
          )
        })}
      </ul>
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

      <Card>
        <dl className="grid grid-cols-3 gap-3 text-center">
          <div>
            <dt className="text-[0.8125rem] font-semibold text-slate-500">{isZero(s.advance) ? 'Dû' : 'Avoir'}</dt>
            <dd className={isZero(s.due) ? 'text-xl font-bold tabular-nums' : 'text-xl font-bold tabular-nums text-red-700'}>
              {formatMoney(isZero(s.advance) ? s.due : s.advance)}
            </dd>
          </div>
          <div>
            <dt className="text-[0.8125rem] font-semibold text-slate-500">Plafond</dt>
            <dd className="text-xl font-bold tabular-nums">{formatMoney(customer.credit_limit)}</dd>
          </div>
          <div>
            <dt className="text-[0.8125rem] font-semibold text-slate-500">Disponible</dt>
            <dd className="text-xl font-bold tabular-nums">{formatMoney(s.available)}</dd>
          </div>
        </dl>
        {s.overLimit && <p className="mt-2 text-sm text-red-700">Encours supérieur au plafond.</p>}
        {!isZero(s.due) && (
          <Button onClick={() => setSheet('pay')} className="mt-3 min-h-12 w-full">
            <HandCoins className="size-4" aria-hidden /> Encaisser un règlement
          </Button>
        )}
      </Card>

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
