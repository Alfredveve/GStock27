import clsx from 'clsx'
import { CircleAlert, Loader2 } from 'lucide-react'
import type { ButtonHTMLAttributes, ReactNode } from 'react'

export function Button({
  variant = 'primary',
  type = 'button',
  loading,
  className,
  children,
  disabled,
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: 'primary' | 'secondary' | 'ghost'
  loading?: boolean
}) {
  return (
    <button
      {...props}
      // `button` par défaut : un bouton d'action dans un <form> ne doit pas le soumettre.
      type={type}
      disabled={disabled || loading}
      className={clsx(
        'inline-flex min-h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-semibold transition-colors',
        'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500',
        'disabled:cursor-not-allowed disabled:opacity-55',
        variant === 'primary' &&
          'bg-brand-600 text-white shadow-sm shadow-brand-950/15 enabled:hover:bg-brand-700 enabled:active:bg-brand-800',
        variant === 'secondary' &&
          'border border-slate-300 bg-white text-slate-800 shadow-xs enabled:hover:border-slate-400 enabled:hover:bg-slate-50',
        variant === 'ghost' && 'text-slate-600 enabled:hover:bg-slate-900/5 enabled:hover:text-slate-900',
        className,
      )}
    >
      {loading && <Loader2 className="size-4 animate-spin" aria-hidden />}
      {children}
    </button>
  )
}

export function Card({
  title,
  action,
  className,
  children,
}: {
  title?: ReactNode
  action?: ReactNode
  className?: string
  children: ReactNode
}) {
  return (
    <section className={clsx('rounded-xl border border-slate-200/90 bg-white p-4 md:p-5', className)}>
      {(title || action) && (
        <header className="mb-4 flex items-center justify-between gap-2">
          {title && <h2 className="text-[0.9375rem] font-bold text-slate-900">{title}</h2>}
          {action}
        </header>
      )}
      {children}
    </section>
  )
}

export function Spinner({ label = 'Chargement…' }: { label?: string }) {
  return (
    <div role="status" className="flex items-center gap-2 p-6 text-sm text-slate-500">
      <Loader2 className="size-4 animate-spin text-brand-600" aria-hidden />
      {label}
    </div>
  )
}

export function ErrorBox({ message }: { message: string }) {
  return (
    <div
      role="alert"
      className="flex items-start gap-2 rounded-lg border border-red-200 bg-red-50 px-3 py-2.5 text-sm text-red-800"
    >
      <CircleAlert className="mt-0.5 size-4 shrink-0 text-red-600" aria-hidden />
      <span>{message}</span>
    </div>
  )
}
