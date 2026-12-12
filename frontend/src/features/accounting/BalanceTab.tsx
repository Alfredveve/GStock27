import { useState } from 'react'
import { downloadBalance, useBalance, type BalanceFilter } from '../../api/queries'
import { ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { formatMoney } from '../../lib/money'
import { currentPeriod } from './accounting'
import { Empty, ExportButtons, PeriodField, ProvisionalBanner, ReportResult } from './parts'
import { amount, td, tdNum, th, thNum } from './table'

export function BalanceTab() {
  const [filter, setFilter] = useState<BalanceFilter>(() => {
    const p = currentPeriod(new Date())
    return { fromPeriod: p, toPeriod: p, auxiliaries: false }
  })
  const q = useBalance(filter)
  const validRange = filter.fromPeriod <= filter.toPeriod
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-end gap-3">
        <PeriodField label="Du mois" value={filter.fromPeriod} onChange={(fromPeriod) => setFilter({ ...filter, fromPeriod })} />
        <PeriodField label="Au mois" value={filter.toPeriod} onChange={(toPeriod) => setFilter({ ...filter, toPeriod })} />
        <label className="flex min-h-11 items-center gap-2 text-sm font-medium">
          <input
            type="checkbox"
            checked={filter.auxiliaries}
            onChange={(e) => setFilter({ ...filter, auxiliaries: e.target.checked })}
            className="size-4"
          />
          Détail par tiers
        </label>
      </div>
      <ExportButtons
        formats={[
          ['xlsx', 'Excel'],
          ['pdf', 'PDF'],
        ]}
        disabled={!validRange}
        onDownload={(f) => downloadBalance(filter, f)}
      />
      {!validRange ? (
        <p className="text-sm text-red-700">Le mois de début doit précéder le mois de fin.</p>
      ) : q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <ReportResult stale={q.isPlaceholderData}>
          {q.data.provisional && <ProvisionalBanner scope="range" />}
          {q.data.rows.length === 0 ? (
            <Empty>Aucun compte mouvementé.</Empty>
          ) : (
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
              <table className="w-full text-sm">
                <thead>
                  <tr>
                    <th className={th}>Compte</th>
                    <th className={th}>Intitulé</th>
                    {filter.auxiliaries && <th className={th}>Tiers</th>}
                    <th className={thNum}>Ouverture</th>
                    <th className={thNum}>Débit</th>
                    <th className={thNum}>Crédit</th>
                    <th className={thNum}>Clôture</th>
                  </tr>
                </thead>
                <tbody>
                  {q.data.rows.map((r) => (
                    <tr key={`${r.account}-${r.auxiliary ?? ''}`} className="border-t border-slate-100">
                      <td className={`${td} font-medium tabular-nums`}>{r.account}</td>
                      <td className={td}>{r.account_label}</td>
                      {filter.auxiliaries && <td className={td}>{r.auxiliary ?? ''}</td>}
                      <td className={tdNum}>{formatMoney(r.opening)}</td>
                      <td className={tdNum}>{amount(r.debit)}</td>
                      <td className={tdNum}>{amount(r.credit)}</td>
                      <td className={tdNum}>{formatMoney(r.closing)}</td>
                    </tr>
                  ))}
                  <tr className="border-t border-slate-200 font-bold">
                    <td className={td} colSpan={filter.auxiliaries ? 3 : 2}>
                      Totaux
                    </td>
                    <td className={tdNum}>{formatMoney(q.data.totals.opening)}</td>
                    <td className={tdNum}>{formatMoney(q.data.totals.debit)}</td>
                    <td className={tdNum}>{formatMoney(q.data.totals.credit)}</td>
                    <td className={tdNum}>{formatMoney(q.data.totals.closing)}</td>
                  </tr>
                </tbody>
              </table>
            </div>
          )}
        </ReportResult>
      )}
    </div>
  )
}
