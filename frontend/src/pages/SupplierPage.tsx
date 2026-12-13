import { DataTable } from '../components/DataTable'
import { ArrowLeft, HandCoins, Pencil, Phone, Truck } from 'lucide-react'
import { useState } from 'react'
import { Link, useParams } from 'react-router'
import { useSupplier, useSupplierContainers, useSupplierLedger } from '../api/queries'
import type { Supplier } from '../api/types'
import { Sheet } from '../components/Sheet'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
import { SupplierForm } from '../features/purchases/SupplierForm'
import { SupplierPaymentForm } from '../features/purchases/SupplierPaymentForm'
import { errorMessage } from '../lib/api'
import { dateTime, PAYMENT_LABEL } from '../lib/format'
import { compareDecimal, formatInt, formatMoney, subtractDecimal } from '../lib/money'

function Ledger({ supplierId }: { supplierId: string }) {
  const q = useSupplierLedger(supplierId)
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
                {e.entry_type === 'purchase' ? 'Achat' : 'Paiement'}
                {e.payment_method && ` · ${PAYMENT_LABEL[e.payment_method]}`}
              </span>
            ),
          },
          {
            key: 'doc',
            header: 'Pièce',
            cell: (e) =>
              e.purchase_number && e.reference_id ? (
                <Link to={`/purchases/${e.reference_id}`} className="whitespace-nowrap text-brand-700 underline">
                  {e.purchase_number}
                </Link>
              ) : (
                (() => { const ref = e.reference_type == null ? e.reference_id : e.note; return e.entry_type !== 'purchase' && ref ? `réf. ${ref}` : '—' })()
              ),
          },
          { key: 'user', header: 'Par', hideOnMobile: true, cell: (e) => e.user_name },
          {
            key: 'amount',
            header: 'Montant',
            align: 'right',
            cell: (e) => {
              const debt = e.entry_type === 'purchase'
              return (
                <span className={debt ? 'font-semibold text-red-700' : 'font-semibold text-emerald-700'}>
                  {debt ? '+' : '−'}
                  {formatMoney(e.amount.replace(/^-/, ''))}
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

function Containers({ supplierId }: { supplierId: string }) {
  const q = useSupplierContainers(supplierId)
  if (q.isPending || q.isError || q.data.items.length === 0) return null
  return (
    <Card title="Emballages dus au fournisseur">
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
    </Card>
  )
}

function SupplierView({ supplier }: { supplier: Supplier }) {
  const [sheet, setSheet] = useState<'edit' | 'pay' | null>(null)
  const sign = compareDecimal(supplier.balance, '0')
  return (
    <>
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="flex flex-wrap items-center gap-2 text-2xl font-extrabold">
            {supplier.name}
            {!supplier.is_active && (
              <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-normal text-slate-600">Inactif</span>
            )}
          </h1>
          <p className="text-sm text-slate-500">
            {supplier.code}
            {supplier.address && ` · ${supplier.address}`}
          </p>
          {supplier.phone && (
            <a href={`tel:${supplier.phone}`} className="inline-flex items-center gap-1 text-sm text-brand-700">
              <Phone className="size-3.5" aria-hidden /> {supplier.phone}
            </a>
          )}
        </div>
        <Button variant="secondary" onClick={() => setSheet('edit')}>
          <Pencil className="size-4" aria-hidden /> Modifier
        </Button>
      </header>
      <Card>
        <p className="text-[0.8125rem] font-semibold text-slate-500">{sign < 0 ? 'Avance versée' : 'Dû au fournisseur'}</p>
        <p className={sign > 0 ? 'text-2xl font-bold tabular-nums text-red-700' : 'text-2xl font-bold tabular-nums'}>
          {formatMoney(sign < 0 ? subtractDecimal('0', supplier.balance) : supplier.balance)}
        </p>
        <div className="mt-3 grid gap-2 sm:grid-cols-2">
          {sign > 0 && (
            <Button onClick={() => setSheet('pay')} className="min-h-12">
              <HandCoins className="size-4" aria-hidden /> Payer
            </Button>
          )}
          {supplier.is_active && (
            <Link
              to={`/purchases/new?supplier=${supplier.id}`}
              className="inline-flex min-h-12 items-center justify-center gap-2 rounded-lg border border-slate-300 px-4 text-sm font-medium hover:bg-slate-50"
            >
              <Truck className="size-4" aria-hidden /> Nouvel achat
            </Link>
          )}
        </div>
      </Card>
      <Containers supplierId={supplier.id} />
      <Card title="Historique du compte">
        <Ledger supplierId={supplier.id} />
      </Card>
      <Sheet open={sheet === 'edit'} onOpenChange={(o) => setSheet(o ? 'edit' : null)} title="Modifier le fournisseur">
        {sheet === 'edit' && <SupplierForm supplier={supplier} onDone={() => setSheet(null)} />}
      </Sheet>
      <Sheet open={sheet === 'pay'} onOpenChange={(o) => setSheet(o ? 'pay' : null)} title={`Paiement — ${supplier.name}`}>
        {sheet === 'pay' && <SupplierPaymentForm supplier={supplier} onDone={() => setSheet(null)} />}
      </Sheet>
    </>
  )
}

export function SupplierPage() {
  const { id } = useParams()
  const q = useSupplier(id)
  return (
    <div className="space-y-3">
      <Link to="/suppliers" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Fournisseurs
      </Link>
      {q.isPending ? <Spinner /> : q.isError ? <ErrorBox message={errorMessage(q.error)} /> : <SupplierView supplier={q.data} />}
    </div>
  )
}
