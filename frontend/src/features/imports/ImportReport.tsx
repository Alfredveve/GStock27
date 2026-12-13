import type { ImportReport as Report } from '../../api/types'
import { useCurrency } from '../../stores/currency'
import { summaryLines } from './imports'

/** Rapport d'un contrôle ou d'une application : erreurs par ligne, sinon récapitulatif. */
export function ImportReport({ report }: { report: Report }) {
  const label = useCurrency((s) => s.label)
  if (report.errors.length > 0) {
    return (
      <div className="space-y-2">
        <p className="text-sm font-semibold text-red-800">
          {report.errors.length} erreur(s) sur {report.rows} ligne(s) : rien n'a été enregistré. Corrigez le fichier puis
          choisissez-le à nouveau.
        </p>
        <div className="max-h-96 overflow-auto rounded-lg border border-slate-200">
          <table className="w-full text-sm">
            <thead className="sticky top-0 bg-slate-50 text-left text-xs text-slate-600">
              <tr>
                <th className="px-3 py-2">Ligne</th>
                <th className="px-3 py-2">Colonne</th>
                <th className="px-3 py-2">Erreur</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {report.errors.map((e, i) => (
                <tr key={i}>
                  <td className="px-3 py-2 tabular-nums">{e.line === 0 ? 'Fichier' : e.line}</td>
                  <td className="px-3 py-2">{e.column ?? '—'}</td>
                  <td className="px-3 py-2">{e.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    )
  }
  return (
    <div className="rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2.5 text-sm text-emerald-900">
      <p className="font-semibold">
        {report.mode === 'apply' ? 'Import enregistré' : `Fichier valide : ${report.rows} ligne(s)`}
      </p>
      <ul className="mt-1 list-disc pl-5">
        {summaryLines(report, label).map((l) => (
          <li key={l}>{l}</li>
        ))}
      </ul>
    </div>
  )
}
