import { useState } from 'react'
import { downloadTemplate, useDepots, useImportApply, useImportCheck, type ImportRequest } from '../../api/queries'
import type { ImportKind, ImportReport as Report } from '../../api/types'
import { Button, Card, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { useAuth } from '../../stores/auth'
import { useCurrency } from '../../stores/currency'
import { IMPORT_KINDS, contentTypeFor, summaryLines } from './imports'
import { ImportReport } from './ImportReport'
import { newUuid } from '../../lib/uuid'

const select = 'mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500'
const newKey = () => `import-${newUuid()}`

/** Choix du type et du fichier, contrôle automatique, application confirmée en deux temps. */
export function ImportPanel() {
  const depotId = useAuth((s) => s.depotId)
  const depot = useDepots().data?.find((d) => d.id === depotId)
  const label = useCurrency((s) => s.label)
  const check = useImportCheck()
  const apply = useImportApply()
  const [kind, setKind] = useState<ImportKind>('products')
  const [request, setRequest] = useState<ImportRequest | null>(null)
  const [report, setReport] = useState<Report | null>(null)
  const [confirming, setConfirming] = useState(false)
  const [fileError, setFileError] = useState('')
  const [inputKey, setInputKey] = useState(0)
  const meta = IMPORT_KINDS.find((k) => k.kind === kind) ?? IMPORT_KINDS[0]
  const blocked = meta.needsDepot && !depotId

  const reset = () => {
    setRequest(null)
    setReport(null)
    setConfirming(false)
    setFileError('')
    check.reset()
    apply.reset()
    setInputKey((k) => k + 1)
  }

  const choose = (file: File | undefined) => {
    setReport(null)
    setConfirming(false)
    apply.reset()
    if (!file) return setRequest(null)
    const contentType = contentTypeFor(file)
    if (!contentType) {
      setRequest(null)
      return setFileError('Format non pris en charge : enregistrez le fichier en .xlsx ou en .csv.')
    }
    setFileError('')
    // Nouvelle clé à chaque fichier choisi : elle sert au contrôle puis à l'application.
    const r: ImportRequest = { kind, file, contentType, depotId, idempotencyKey: newKey() }
    setRequest(r)
    check.mutate(r, { onSuccess: setReport })
  }

  const applied = report?.mode === 'apply' && report.valid
  return (
    <Card title="Importer un fichier">
      <div className="space-y-4">
        <label className="block text-sm font-medium">
          Type de données
          <select
            value={kind}
            className={select}
            onChange={(e) => {
              setKind(e.target.value as ImportKind)
              reset()
            }}
          >
            {IMPORT_KINDS.map((k) => (
              <option key={k.kind} value={k.kind}>
                {k.label}
              </option>
            ))}
          </select>
        </label>
        <p className="text-sm text-slate-600">{meta.help}</p>
        {meta.needsDepot && (
          <p className="text-sm">
            Dépôt : <span className="font-semibold">{depot ? `${depot.code} — ${depot.name}` : 'aucun dépôt choisi'}</span>
          </p>
        )}
        <div className="flex flex-wrap gap-2">
          <Button variant="secondary" onClick={() => void downloadTemplate(kind, 'xlsx')}>
            Modèle Excel
          </Button>
          <Button variant="secondary" onClick={() => void downloadTemplate(kind, 'csv')}>
            Modèle CSV
          </Button>
        </div>
        <label className="block text-sm font-medium">
          Fichier (.xlsx ou .csv)
          <input
            key={inputKey}
            type="file"
            accept=".xlsx,.csv"
            disabled={blocked}
            className="mt-1 block w-full text-sm"
            onChange={(e) => choose(e.target.files?.[0])}
          />
        </label>
        {fileError && <ErrorBox message={fileError} />}
        {check.isPending && <p className="text-sm text-slate-500">Contrôle du fichier…</p>}
        {check.isError && <ErrorBox message={errorMessage(check.error)} />}
        {apply.isError && <ErrorBox message={errorMessage(apply.error)} />}
        {report && <ImportReport report={report} />}
        {request && report && !applied && (
          <div className="space-y-2">
            {confirming && (
              <div className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2.5 text-sm text-amber-900">
                <p className="font-semibold">Définitif : les données et soldes d'ouverture seront enregistrés.</p>
                <ul className="mt-1 list-disc pl-5">
                  {summaryLines(report, label).map((l) => (
                    <li key={l}>{l}</li>
                  ))}
                </ul>
              </div>
            )}
            {confirming ? (
              <div className="flex gap-2">
                <Button
                  loading={apply.isPending}
                  onClick={() => apply.mutate(request, { onSuccess: setReport })}
                >
                  Confirmer l'import
                </Button>
                <Button variant="ghost" onClick={() => setConfirming(false)}>
                  Annuler
                </Button>
              </div>
            ) : (
              <Button disabled={!report.valid} onClick={() => setConfirming(true)}>
                Appliquer
              </Button>
            )}
          </div>
        )}
        {applied && (
          <Button variant="secondary" onClick={reset}>
            Importer un autre fichier
          </Button>
        )}
      </div>
    </Card>
  )
}
