import { ChevronRight } from 'lucide-react'
import type { AccountingEntry } from '../../api/types'
import { formatMoney } from '../../lib/money'
import { amount, td, tdNum, th, thNum } from './table'

const dateFr = (d: string) => d.split('-').reverse().join('/')

/** Écritures repliables (en-tête : date, journal, numéro, pièce, libellé, total). */
export function EntryList({ entries }: { entries: AccountingEntry[] }) {
  return (
    <ul className="divide-y divide-slate-100 overflow-hidden rounded-xl border border-slate-200 bg-white">
      {entries.map((e) => (
        <li key={`${e.journal}-${e.source_type}-${e.source_id}-${e.piece}-${e.date}`}>
          <details className="group">
            <summary className="flex cursor-pointer list-none items-center gap-3 px-4 py-3 hover:bg-slate-50">
              <ChevronRight className="size-4 shrink-0 text-slate-400 transition-transform group-open:rotate-90" aria-hidden />
              <div className="min-w-0 flex-1">
                <p className="truncate font-medium">{e.label}</p>
                <p className="truncate text-xs text-slate-500">
                  {dateFr(e.date)} · {e.journal} · {e.number ?? 'brouillard'} · {e.piece} · {e.depot_code}
                </p>
              </div>
              <p className="font-semibold tabular-nums">{formatMoney(e.debit_total)}</p>
            </summary>
            <div className="overflow-x-auto border-t border-slate-100 bg-slate-50/60">
              <table className="w-full text-sm">
                <thead>
                  <tr>
                    <th className={th}>Compte</th>
                    <th className={th}>Auxiliaire</th>
                    <th className={th}>Libellé</th>
                    <th className={thNum}>Débit</th>
                    <th className={thNum}>Crédit</th>
                  </tr>
                </thead>
                <tbody>
                  {e.lines.map((l, i) => (
                    <tr key={i} className="border-t border-slate-100">
                      <td className={td}>
                        <span className="font-medium tabular-nums">{l.account}</span>
                        <span className="block text-xs text-slate-500">{l.account_label}</span>
                      </td>
                      <td className={td}>{l.auxiliary ?? ''}</td>
                      <td className={td}>{l.label}</td>
                      <td className={tdNum}>{amount(l.debit)}</td>
                      <td className={tdNum}>{amount(l.credit)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </details>
        </li>
      ))}
    </ul>
  )
}
