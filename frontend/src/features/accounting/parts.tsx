import clsx from 'clsx'
import { Download } from 'lucide-react'
import { useState } from 'react'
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

export function ProvisionalBanner() {
  return (
    <p className="rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-sm text-amber-900">
      Provisoire — période ouverte : les écritures sont recalculées à chaque lecture et seront numérotées à la clôture.
    </p>
  )
}

export function Empty({ children }: { children: string }) {
  return <p className="rounded-xl border border-slate-200 bg-white p-6 text-center text-slate-500">{children}</p>
}
