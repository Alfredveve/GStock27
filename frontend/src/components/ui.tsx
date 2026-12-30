import clsx from 'clsx'
import { CircleAlert, Loader2 } from 'lucide-react'
import type { ButtonHTMLAttributes, ComponentType, ReactNode } from 'react'
import { Link } from 'react-router'
import { useInSheet } from './sheetContext'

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
    <section className={clsx('rounded-xl border border-slate-200/90 bg-white shadow-xs', className)}>
      {(title || action) && (
        // En-tête séparé du contenu ; actions (exports…) alignées à droite.
        <header className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 border-b border-slate-100 px-4 py-3 md:px-6">
          {title && <h2 className="text-[0.9375rem] font-bold text-slate-900">{title}</h2>}
          {action && <div className="ml-auto flex items-center gap-1">{action}</div>}
        </header>
      )}
      <div className="p-4 md:p-6">{children}</div>
    </section>
  )
}

/** Carte d'indicateur : libellé discret, valeur principale, détail contextuel. */
/** Couleur de la bordure gauche d'une carte KPI (classes complètes pour Tailwind). */
const KPI_ACCENT = {
  brand: 'border-l-4 border-l-brand-600',
  emerald: 'border-l-4 border-l-emerald-500',
  amber: 'border-l-4 border-l-amber-500',
  rose: 'border-l-4 border-l-rose-500',
  slate: 'border-l-4 border-l-slate-400',
} as const

export type KpiAccent = keyof typeof KPI_ACCENT

export function KpiCard({
  label,
  value,
  hint,
  icon: Icon,
  alert,
  to,
  danger,
  accent,
  compact,
}: {
  label: string
  value: ReactNode
  hint?: ReactNode
  icon?: ComponentType<{ className?: string; 'aria-hidden'?: boolean }>
  /** Détail mis en avant (seuil franchi, à régulariser…). */
  alert?: boolean
  /** Rend la carte cliquable vers l'écran détaillé. */
  to?: string
  /** Valeur en rouge (montant dû, dépassement). */
  danger?: boolean
  /** Bordure gauche colorée (repère visuel par famille d'indicateurs). */
  accent?: KpiAccent
  /** Valeur plus petite (montants longs). */
  compact?: boolean
}) {
  const body = (
    <>
      <span className="flex items-start justify-between gap-2">
        <span className="text-[0.8125rem] font-semibold text-slate-500">{label}</span>
        {Icon && (
          <span
            className={clsx(
              'grid size-8 shrink-0 place-items-center rounded-lg',
              alert ? 'bg-amber-100 text-amber-700' : 'bg-brand-50 text-brand-700',
            )}
          >
            <Icon className="size-4" aria-hidden />
          </span>
        )}
      </span>
      <span
        className={clsx(
          // Montant compact : jamais coupé au milieu (pas de rupture dans « 360000,00FCFA »).
          'mt-1 block font-extrabold tracking-tight tabular-nums',
          compact ? 'text-base whitespace-nowrap sm:text-lg' : 'text-lg sm:text-2xl [overflow-wrap:anywhere]',
          danger ? 'text-red-700' : 'text-brand-950',
        )}
      >
        {value}
      </span>
      {hint && (
        <span className={clsx('mt-1 block text-xs', alert ? 'font-semibold text-amber-700' : 'text-slate-500')}>
          {hint}
        </span>
      )}
    </>
  )
  const cls = clsx(
    'flex min-w-0 flex-col rounded-xl border border-slate-200/90 bg-white p-4 shadow-xs md:p-5',
    accent && KPI_ACCENT[accent],
  )
  return to ? (
    <Link
      to={to}
      className={clsx(cls, 'transition-colors hover:border-brand-300 focus-visible:outline-2 focus-visible:outline-brand-500')}
    >
      {body}
    </Link>
  ) : (
    <div className={cls}>{body}</div>
  )
}

/** Onglets : barre continue, onglet actif souligné (état conservé par l'appelant, ex. `?tab=`). */
export function Tabs<T extends string>({
  items,
  value,
  onChange,
  label,
  className,
}: {
  items: readonly { id: T; label: ReactNode }[]
  value: T
  onChange: (id: T) => void
  label?: string
  className?: string
}) {
  return (
    <div
      role="tablist"
      aria-label={label}
      // Ligne de base en ombre interne : pas de débordement vertical (barre de défilement parasite).
      className={clsx(
        'flex overflow-x-auto shadow-[inset_0_-1px_0_var(--color-slate-200)] [scrollbar-width:none]',
        className,
      )}
    >
      {items.map((t) => (
        <button
          key={t.id}
          type="button"
          role="tab"
          aria-selected={value === t.id}
          onClick={() => onChange(t.id)}
          className={clsx(
            'min-h-11 shrink-0 border-b-2 px-4 text-sm font-semibold whitespace-nowrap transition-colors outline-none focus-visible:bg-slate-100',
            value === t.id
              ? 'border-brand-600 text-brand-700'
              : 'border-transparent text-slate-500 hover:border-slate-300 hover:text-slate-800',
          )}
        >
          {t.label}
        </button>
      ))}
    </div>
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

/**
 * Boutons de validation d'un formulaire. Dans une fenêtre `Sheet` : pied séparé par une ligne
 * fine, collé en bas du corps ; ailleurs : alignés à droite sous le formulaire.
 */
export function FormActions({ children }: { children: ReactNode }) {
  const inSheet = useInSheet()
  return (
    <div
      data-form-actions={inSheet || undefined}
      className={clsx(
        'flex flex-col-reverse gap-2 sm:flex-row sm:flex-wrap sm:justify-end',
        inSheet ? 'sticky bottom-0 z-10 -mx-5 border-t border-slate-100 bg-white px-5 py-3' : 'pt-2',
      )}
    >
      {children}
    </div>
  )
}
