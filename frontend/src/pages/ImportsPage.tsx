import { useImports } from '../api/queries'
import { Card, ErrorBox, Spinner } from '../components/ui'
import { ImportPanel } from '../features/imports/ImportPanel'
import { kindLabel, summaryLines } from '../features/imports/imports'
import { errorMessage } from '../lib/api'
import { dateTime } from '../lib/format'
import { useCurrency } from '../stores/currency'

/** Admin : reprise des données d'un ancien logiciel (catalogue, tiers, stock, emballages). */
export function ImportsPage() {
  const history = useImports()
  const label = useCurrency((s) => s.label)
  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Reprise des données</h1>
      <p className="text-sm text-slate-600">
        Ordre conseillé : catalogue, clients, fournisseurs, stock, emballages. Chaque fichier est d'abord contrôlé sans
        rien enregistrer ; l'import est appliqué en entier ou pas du tout. Les soldes d'ouverture ne peuvent être repris
        qu'une fois.
      </p>
      <ImportPanel />
      <Card title="Reprises effectuées">
        {history.isPending ? (
          <Spinner />
        ) : history.isError ? (
          <ErrorBox message={errorMessage(history.error)} />
        ) : history.data.length === 0 ? (
          <p className="text-sm text-slate-500">Aucune reprise pour l'instant.</p>
        ) : (
          <ul className="divide-y divide-slate-100">
            {history.data.map((i) => (
              <li key={i.id} className="py-2 text-sm">
                <p className="font-medium">
                  {kindLabel(i.kind)}
                  {i.depot_code && <span className="ml-2 text-xs font-normal text-slate-500">{i.depot_code}</span>}
                </p>
                <p className="text-xs text-slate-500">
                  {dateTime(i.created_at)} · {i.user_name} · {i.row_count} ligne(s)
                </p>
                <p className="text-xs text-slate-600">
                  {summaryLines({ summary: i.summary } as Parameters<typeof summaryLines>[0], label).join(' · ')}
                </p>
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  )
}
