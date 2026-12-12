import clsx from 'clsx'
import { Download } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { Button, ErrorBox } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { Field, input } from '../treasury/fields'

export function PeriodField({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => void }) {
  return (
    <Field label={label}>
      <input
        type="month"
        required
        value={value}
        onChange={(e) => e.target.value && onChange(e.target.value)}
        className={clsx(input, 'max-w-48')}
      />
    </Field>
  )
}

/** Boutons d'export : un téléchargement à la fois, erreur affichée sous les boutons. */
export function ExportButtons<F extends string>({
  formats,
  onDownload,
  disabled,
}: {
  formats: [F, string][]
  onDownload: (format: F) => Promise<void>
  disabled?: boolean
}) {
  const [busy, setBusy] = useState<F | null>(null)
  const [error, setError] = useState<unknown>(null)
  const run = async (f: F) => {
    setBusy(f)
    setError(null)
    try {
      await onDownload(f)
    } catch (e) {
      setError(e)
    } finally {
      setBusy(null)
    }
  }
  return (
    <div className="space-y-2">
      <div className="flex flex-wrap gap-2">
        {formats.map(([f, label]) => (
          <Button key={f} variant="secondary" loading={busy === f} disabled={disabled || busy !== null} onClick={() => run(f)}>
            <Download className="size-4" aria-hidden /> {label}
          </Button>
        ))}
      </div>
      {error != null && <ErrorBox message={errorMessage(error)} />}
    </div>
  )
}

const PROVISIONAL_TEXT = {
  journal: 'Provisoire — période ouverte : les écritures sont recalculées à chaque lecture et seront numérotées à la clôture.',
  range: 'Provisoire — la période comprend un mois ouvert : les montants peuvent encore changer jusqu’à sa clôture.',
}

export function ProvisionalBanner({ scope = 'journal' }: { scope?: keyof typeof PROVISIONAL_TEXT }) {
  return (
    <p className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-900">
      {PROVISIONAL_TEXT[scope]}
    </p>
  )
}

/**
 * Résultat d'un rapport : atténué et signalé (« Mise à jour… ») tant qu'il ne correspond pas
 * encore aux filtres affichés (saisie en attente ou ancien résultat conservé pendant la requête).
 */
export function ReportResult({ stale, children }: { stale: boolean; children: ReactNode }) {
  return (
    <div data-testid="report-result" aria-busy={stale} className="space-y-2">
      {stale && (
        <p role="status" className="text-xs text-slate-500">
          Mise à jour…
        </p>
      )}
      <div className={clsx('space-y-2 transition-opacity', stale && 'opacity-50')}>{children}</div>
    </div>
  )
}

export function Empty({ children }: { children: string }) {
  return <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">{children}</p>
}
