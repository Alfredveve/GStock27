import clsx from 'clsx'
import type { ReactNode } from 'react'

export type ActivityTone = 'in' | 'out' | 'neutral'

export interface ActivityItem {
  key: string
  /** Libellé principal : opération · objet. */
  title: ReactNode
  /** Ligne secondaire : date · utilisateur · lien vers la pièce. */
  meta?: ReactNode
  /** Motif ou précision, en italique sous la ligne secondaire. */
  note?: ReactNode
  /** Valeur alignée à droite (quantité, montant). */
  amount?: ReactNode
  /** Détail discret sous la valeur (valeur, solde…). */
  aside?: ReactNode
  tone?: ActivityTone
}

const TONE: Record<ActivityTone, string> = {
  in: 'text-emerald-700',
  out: 'text-red-700',
  neutral: 'text-slate-900',
}

/**
 * Liste d'activité (mouvements, écritures) : une ligne par élément, titre et détail à gauche,
 * valeur alignée à droite. `bare` : sans bordure ni fond, pour un usage dans une carte.
 */
export function ActivityList({
  items,
  label,
  bare,
}: {
  items: ActivityItem[]
  label: string
  bare?: boolean
}) {
  return (
    <ul
      aria-label={label}
      className={clsx(
        'divide-y divide-slate-100',
        !bare && 'overflow-hidden rounded-xl border border-slate-200/90 bg-white shadow-xs',
      )}
    >
      {items.map((it) => (
        <li
          key={it.key}
          className={clsx('flex items-start justify-between gap-4 py-4', !bare && 'px-4 md:px-5')}
        >
          <div className="min-w-0">
            <p className="text-base text-slate-900 [overflow-wrap:anywhere]">{it.title}</p>
            {it.meta && <p className="mt-0.5 text-sm text-slate-500">{it.meta}</p>}
            {it.note && <p className="mt-0.5 text-sm text-slate-600 italic">{it.note}</p>}
          </div>
          {(it.amount !== undefined || it.aside !== undefined) && (
            <div className="shrink-0 text-right tabular-nums">
              {it.amount !== undefined && (
                <p className={clsx('text-base font-semibold whitespace-nowrap', TONE[it.tone ?? 'neutral'])}>
                  {it.amount}
                </p>
              )}
              {it.aside !== undefined && <p className="mt-0.5 text-xs text-slate-500">{it.aside}</p>}
            </div>
          )}
        </li>
      ))}
    </ul>
  )
}
