import clsx from 'clsx'
import { useState } from 'react'
import { downloadLedger, useAccounts, useLedger, type LedgerFilter } from '../../api/queries'
import { ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { compareDecimal, formatMoney } from '../../lib/money'
import { Field, input } from '../treasury/fields'
import { currentPeriod } from './accounting'
import { Empty, ExportButtons, PeriodField, ProvisionalBanner, ReportResult } from './parts'
import { amount, td, tdNum, th, thNum } from './table'
import { useDebounced } from './useDebounced'

const dateFr = (d: string) => d.split('-').reverse().join('/')

export function LedgerTab() {
  const [filter, setFilter] = useState<LedgerFilter>(() => {
    const p = currentPeriod(new Date())
    return { account: '411', auxiliary: '', fromPeriod: p, toPeriod: p }
  })
  const accounts = useAccounts()
  // Compte et auxiliaire saisis au clavier : une requête quand la frappe s'arrête.
  const settled = useDebounced(filter, 400)
  const q = useLedger(settled)
  const validAccount = /^[0-9]{2,12}$/.test(filter.account.trim())
  const validRange = filter.fromPeriod <= filter.toPeriod
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-end gap-3">
        <Field label="Compte">
          <input
            list="accounting-accounts"
            inputMode="numeric"
            value={filter.account}
            onChange={(e) => setFilter({ ...filter, account: e.target.value })}
            className={clsx(input, 'max-w-40')}
          />
          <datalist id="accounting-accounts">
            {accounts.data?.map((a) => (
              <option key={a.number} value={a.number}>
                {a.label}
              </option>
            ))}
          </datalist>
        </Field>
        <Field label="Auxiliaire (code tiers)">
          <input
            value={filter.auxiliary ?? ''}
            onChange={(e) => setFilter({ ...filter, auxiliary: e.target.value })}
            placeholder="Tous"
            className={clsx(input, 'max-w-48')}
          />
        </Field>
        <PeriodField label="Du mois" value={filter.fromPeriod} onChange={(fromPeriod) => setFilter({ ...filter, fromPeriod })} />
        <PeriodField label="Au mois" value={filter.toPeriod} onChange={(toPeriod) => setFilter({ ...filter, toPeriod })} />
      </div>
      <ExportButtons
        formats={[
          ['xlsx', 'Excel'],
          ['pdf', 'PDF'],
        ]}
        disabled={!validAccount || !validRange}
        onDownload={(f) => downloadLedger(filter, f)}
      />
      {!validAccount ? (
        <p className="text-sm text-red-700">Numéro de compte : chiffres uniquement (2 à 12).</p>
      ) : !validRange ? (
        <p className="text-sm text-red-700">Le mois de début doit précéder le mois de fin.</p>
      ) : q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <ReportResult stale={settled !== filter || q.isPlaceholderData}>
          {q.data.provisional && <ProvisionalBanner scope="range" />}
          <h2 className="font-bold">
            {q.data.account} — {q.data.account_label}
            {q.data.auxiliary && <span className="font-normal text-slate-500"> · {q.data.auxiliary}</span>}
          </h2>
          {q.data.lines.length === 0 && compareDecimal(q.data.opening, '0') === 0 ? (
            <Empty>Aucun mouvement sur ce compte pour la période.</Empty>
          ) : (
            <div className="overflow-x-auto rounded-xl border border-slate-200 bg-white">
              <table className="w-full text-sm">
                <thead>
                  <tr>
                    <th className={th}>Date</th>
                    <th className={th}>Journal</th>
                    <th className={th}>N°</th>
                    <th className={th}>Pièce</th>
                    <th className={th}>Libellé</th>
                    <th className={th}>Aux.</th>
                    <th className={thNum}>Débit</th>
                    <th className={thNum}>Crédit</th>
                    <th className={thNum}>Solde</th>
                  </tr>
                </thead>
                <tbody>
                  <tr className="border-t border-slate-100 bg-slate-50 font-medium">
                    <td className={td} colSpan={8}>
                      Solde d'ouverture
                    </td>
                    <td className={tdNum}>{formatMoney(q.data.opening)}</td>
                  </tr>
                  {q.data.lines.map((l, i) => (
                    <tr key={i} className="border-t border-slate-100">
                      <td className={clsx(td, 'whitespace-nowrap')}>{dateFr(l.date)}</td>
                      <td className={td}>{l.journal}</td>
                      <td className={clsx(td, 'whitespace-nowrap')}>{l.number ?? '—'}</td>
                      <td className={td}>{l.piece}</td>
                      <td className={td}>{l.label}</td>
                      <td className={td}>{l.auxiliary ?? ''}</td>
                      <td className={tdNum}>{amount(l.debit)}</td>
                      <td className={tdNum}>{amount(l.credit)}</td>
                      <td className={tdNum}>{formatMoney(l.balance)}</td>
                    </tr>
                  ))}
                  <tr className="border-t border-slate-200 font-bold">
                    <td className={td} colSpan={6}>
                      Totaux et solde final
                    </td>
                    <td className={tdNum}>{formatMoney(q.data.debit_total)}</td>
                    <td className={tdNum}>{formatMoney(q.data.credit_total)}</td>
                    <td className={tdNum}>{formatMoney(q.data.closing)}</td>
                  </tr>
                </tbody>
              </table>
            </div>
          )}
          <p className="text-xs text-slate-500">Solde = débit − crédit (négatif : solde créditeur).</p>
        </ReportResult>
      )}
    </div>
  )
}
