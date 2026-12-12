import type { ReactNode } from 'react'
import { useDepots } from '../../api/queries'
import type { SaleResponse } from '../../api/types'
import { dateTime, PAYMENT_LABEL } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { useCurrency } from '../../stores/currency'
import { isProvisional } from '../offline/offlineSale'
import { isZero } from './totals'

function Row({ label, value, strong }: { label: ReactNode; value: string; strong?: boolean }) {
  return (
    <div className={strong ? 'flex justify-between text-base font-extrabold' : 'flex justify-between'}>
      <dt>{label}</dt>
      <dd className="tabular-nums">{value}</dd>
    </div>
  )
}

/** Ticket de caisse (largeur 80 mm à l'impression). Les montants viennent du serveur. */
export function Receipt({ sale, duplicate }: { sale: SaleResponse; duplicate?: boolean }) {
  const depotId = useAuth((s) => s.depotId)
  const currency = useCurrency((s) => s.label)
  const depot = useDepots().data?.find((d) => d.id === depotId)
  const rule = 'border-t border-dashed border-slate-300'
  return (
    <article
      data-receipt
      aria-label={`Reçu ${sale.number}`}
      className="mx-auto w-full bg-white px-5 py-5 text-left text-[0.8125rem] leading-snug text-slate-800"
    >
      <header className="text-center">
        <p className="text-base font-extrabold tracking-tight text-brand-950">{depot?.name ?? 'GStock27'}</p>
        {depot && <p className="text-xs text-slate-500">Dépôt {depot.code}</p>}
        <p className="mt-3 font-bold">
          {isProvisional(sale) ? `Ticket provisoire ${sale.number}` : `Reçu ${sale.number}`}
        </p>
        {isProvisional(sale) && (
          <p className="mx-auto mt-1 w-fit rounded border border-slate-400 px-2 text-xs font-bold text-slate-600">
            Vente hors ligne — numéro définitif à la synchronisation
          </p>
        )}
        {duplicate && (
          <p className="mx-auto mt-1 w-fit rounded border border-slate-400 px-2 text-xs font-bold text-slate-600">
            Duplicata
          </p>
        )}
        <p className="text-xs text-slate-500">
          {dateTime(sale.created_at)}, vendeur : {sale.seller_name}
        </p>
        {sale.customer_name && <p className="text-xs text-slate-500">Client : {sale.customer_name}</p>}
      </header>

      <ul className={`mt-4 space-y-2 pt-3 ${rule}`}>
        {sale.lines.map((l) => (
          <li key={l.id}>
            <div className="flex justify-between gap-3">
              <span className="font-semibold">
                {l.product_name} <span className="font-normal text-slate-500">{l.packaging_name}</span>
              </span>
              <span className="shrink-0 font-semibold tabular-nums">{formatMoney(l.line_total)}</span>
            </div>
            <div className="text-xs text-slate-500 tabular-nums">
              {l.quantity} × {formatMoney(l.unit_price)}
              {!isZero(l.discount) && <> , remise −{formatMoney(l.discount)}</>}
            </div>
          </li>
        ))}
      </ul>

      <dl className={`mt-3 space-y-1 pt-3 ${rule}`}>
        {!isZero(sale.discount_total) && (
          <>
            <Row label="Sous-total" value={formatMoney(sale.subtotal)} />
            <Row label="Remises" value={`−${formatMoney(sale.discount_total)}`} />
          </>
        )}
        <Row label="Total" value={formatMoney(sale.total)} strong />
        {!isZero(sale.deposit_total) && <Row label="Consigne emballages" value={formatMoney(sale.deposit_total)} />}
      </dl>

      <dl className={`mt-3 space-y-1 pt-3 ${rule}`}>
        {sale.payments.map((p) => (
          <Row key={p.method} label={PAYMENT_LABEL[p.method] ?? p.method} value={formatMoney(p.amount)} />
        ))}
        {!isZero(sale.change_due) && <Row label="Monnaie rendue" value={formatMoney(sale.change_due)} strong />}
      </dl>

      <footer className={`mt-4 pt-3 text-center text-xs text-slate-500 ${rule}`}>
        Montants en {currency}. Merci de votre visite.
      </footer>
    </article>
  )
}
