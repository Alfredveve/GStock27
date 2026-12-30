import { DataTable } from '../components/DataTable'
import { useImports } from '../api/queries'
import { Button, Card, ErrorBox, Spinner } from '../components/ui'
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
          <DataTable
            bare
            label="Historique des reprises"
            rows={history.data}
            rowKey={(i) => i.id}
            columns={[
              { key: 'date', header: 'Date', cell: (i) => <span className="whitespace-nowrap">{dateTime(i.created_at)}</span> },
              { key: 'kind', header: 'Type', primary: true, cell: (i) => <span className="font-medium">{kindLabel(i.kind)}</span> },
              { key: 'depot', header: 'Dépôt', cell: (i) => i.depot_code ?? '—' },
              { key: 'user', header: 'Par', hideOnMobile: true, cell: (i) => i.user_name },
              { key: 'rows', header: 'Lignes', align: 'right', cell: (i) => i.row_count },
              {
                key: 'summary',
                header: 'Résultat',
                cell: (i) => (
                  <span className="text-xs text-slate-600">
                    {summaryLines({ summary: i.summary } as Parameters<typeof summaryLines>[0], label).join(' · ')}
                  </span>
                ),
              },
            ]}
          />
        )}
        {history.hasNextPage && (
          <Button variant="secondary" className="mt-3 w-full" loading={history.isFetchingNextPage} onClick={() => history.fetchNextPage()}>
            Charger plus
          </Button>
        )}
      </Card>
    </div>
  )
}
