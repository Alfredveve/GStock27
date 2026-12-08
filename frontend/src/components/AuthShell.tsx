import clsx from 'clsx'
import { type InputHTMLAttributes, type ReactNode, useId } from 'react'

/** Écrans hors session (connexion, inscription, mot de passe) : panneau de marque + formulaire. */
export function AuthShell({ children }: { children: ReactNode }) {
  return (
    <div className="grid min-h-full lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
      <aside className="relative hidden overflow-hidden bg-brand-950 p-12 text-white lg:flex lg:flex-col">
        <span className="inline-flex items-center gap-2 text-xl font-extrabold tracking-tight">
          <svg viewBox="0 0 24 24" className="size-7" aria-hidden>
            <rect x="2" y="12" width="20" height="10" rx="2.5" fill="currentColor" opacity="0.28" />
            <path
              d="M10 2h4v4.2c1.8.9 3 2.7 3 4.8v9.5a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 7 20.5V11c0-2.1 1.2-3.9 3-4.8V2Z"
              fill="currentColor"
            />
          </svg>
          GStock27
        </span>
        <div className="mt-auto max-w-md">
          <p className="text-4xl leading-tight font-extrabold tracking-tight text-balance">
            Ventes, stock et caisse de vos dépôts de boissons.
          </p>
          <p className="mt-4 text-brand-200">
            Cartons, casiers et bouteilles consignées suivis en temps réel, dépôt par dépôt.
          </p>
        </div>
        {/* Rangées de casiers en filigrane. */}
        <svg
          className="pointer-events-none absolute -top-10 -right-24 h-[34rem] text-white/[0.035]"
          viewBox="0 0 200 200"
          aria-hidden
        >
          {Array.from({ length: 5 }, (_, r) =>
            Array.from({ length: 5 }, (_, c) => (
              <circle key={`${r}-${c}`} cx={20 + c * 40} cy={20 + r * 40} r="15" fill="none" stroke="currentColor" strokeWidth="5" />
            )),
          )}
        </svg>
      </aside>
      <main className="flex items-center justify-center p-6">
        <div className="w-full max-w-sm">
          <span className="mb-6 inline-flex items-center gap-2 text-lg font-extrabold tracking-tight text-brand-800 lg:hidden">
            GStock27
          </span>
          {children}
        </div>
      </main>
    </div>
  )
}

/** En-tête d'écran d'authentification : titre et consigne. */
export function AuthHeading({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="space-y-1">
      <h1 className="text-2xl font-extrabold">{title}</h1>
      {children && <p className="text-sm text-slate-500">{children}</p>}
    </div>
  )
}

export function AuthField({
  label,
  hint,
  error,
  className,
  ...props
}: InputHTMLAttributes<HTMLInputElement> & { label: string; hint?: string; error?: string }) {
  const id = useId()
  const note = error ?? hint
  return (
    <div className="space-y-1.5">
      <label htmlFor={id} className="block text-sm font-semibold text-slate-700">
        {label}
      </label>
      <input
        {...props}
        id={id}
        aria-describedby={note ? `${id}-note` : undefined}
        aria-invalid={!!error}
        className={clsx(
          'min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 text-[0.9375rem] shadow-xs outline-brand-500 transition-colors hover:border-slate-400 aria-invalid:border-red-400',
          className,
        )}
      />
      {note && (
        <p id={`${id}-note`} className={clsx('text-xs', error ? 'text-red-600' : 'text-slate-500')}>
          {note}
        </p>
      )}
    </div>
  )
}

/** Confirmation d'envoi (inscription, demande de mot de passe). */
export function AuthNotice({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div role="status" className="rounded-xl border border-brand-200 bg-brand-50 p-4 text-sm text-brand-950">
      <p className="font-bold">{title}</p>
      <div className="mt-1 space-y-2 text-brand-900">{children}</div>
    </div>
  )
}
