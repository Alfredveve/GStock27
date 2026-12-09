import { Link } from 'react-router'
import type { CommissionStatement } from '../../api/types'
import { dateTime } from '../../lib/format'
import { formatMoney } from '../../lib/money'
import { EVENT_LABEL } from './commission'

const pct = (r: string) => `${r.replace('.', ',')} %`

/** Relevé d'un mois : synthèse puis événements (ventes, annulations, retours). */
export function StatementView({ s, linkSales = true }: { s: CommissionStatement; linkSales?: boolean }) {
  return (
    <div className="space-y-3">
      <dl className="grid grid-cols-2 gap-2 text-sm sm:grid-cols-4">
        {[
          ['Marge du mois', formatMoney(s.margin)],
          ['Commission du mois', formatMoney(s.commission)],
          ['Solde dû fin de mois', formatMoney(s.due)],
          ['Taux actuel', pct(s.current_rate)],
        ].map(([k, v]) => (
          <div key={k} className="rounded-lg bg-slate-50 p-3">
            <dt className="text-slate-500">{k}</dt>
            <dd className="font-bold tabular-nums">{v}</dd>
          </div>
        ))}
      </dl>
      {s.payout ? (
        <p className="rounded-lg bg-emerald-50 p-3 text-sm text-emerald-900">
          Versé : {formatMoney(s.payout.amount)} le {dateTime(s.payout.created_at)} par {s.payout.user_name}
          {s.payout.notes ? ` (${s.payout.notes})` : ''}.
        </p>
      ) : s.superseded ? (
        <p className="rounded-lg bg-slate-50 p-3 text-sm text-slate-600">Solde inclus dans un versement ultérieur.</p>
      ) : null}
      {s.events.length === 0 ? (
        <p className="text-sm text-slate-500">Aucune vente, annulation ni retour ce mois-ci.</p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="text-left text-slate-500">
              <tr>
                <th className="py-2 pr-3 font-medium">Date</th>
                <th className="py-2 pr-3 font-medium">Opération</th>
                <th className="py-2 pr-3 font-medium">Document</th>
                <th className="py-2 pr-3 text-right font-medium">Marge</th>
                <th className="py-2 pr-3 text-right font-medium">Taux</th>
                <th className="py-2 text-right font-medium">Commission</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {s.events.map((e) => (
                <tr key={`${e.kind}-${e.document_number}-${e.at}`}>
                  <td className="py-2 pr-3 whitespace-nowrap">{dateTime(e.at)}</td>
                  <td className="py-2 pr-3">{EVENT_LABEL[e.kind]}</td>
                  <td className="py-2 pr-3">
                    {linkSales ? (
                      <Link to={`/sales/${e.sale_id}`} className="text-brand-700 underline">
                        {e.document_number}
                      </Link>
                    ) : (
                      e.document_number
                    )}
                  </td>
                  <td className="py-2 pr-3 text-right tabular-nums">{formatMoney(e.margin)}</td>
                  <td className="py-2 pr-3 text-right tabular-nums">{pct(e.rate)}</td>
                  <td className="py-2 text-right font-medium tabular-nums">{formatMoney(e.commission)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  )
}
