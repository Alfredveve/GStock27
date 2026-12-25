import clsx from 'clsx'
import { ChevronRight } from 'lucide-react'
import type { ReactNode } from 'react'
import { Link, useNavigate } from 'react-router'
import { useMediaQuery } from '../lib/useMediaQuery'

export type Column<T> = {
  key: string
  /** Libellé de l'en-tête ; un bouton (tri) est accepté. */
  header: ReactNode
  /** Libellé texte sur mobile, requis quand `header` contient un bouton (pas de bouton dans une carte cliquable). */
  mobileLabel?: string
  cell: (row: T) => ReactNode
  /** `right` : nombres, quantités, montants (chiffres alignés). */
  align?: 'left' | 'right' | 'center'
  /** Colonne principale : lien de la ligne au clavier, titre de la carte sur mobile. */
  primary?: boolean
  /** Masquée dans la carte mobile (détail secondaire). */
  hideOnMobile?: boolean
  className?: string
}

const alignCls = {
  left: 'text-left',
  right: 'text-right tabular-nums',
  center: 'text-center',
}

/**
 * Tableau de données : quadrillé (lignes et colonnes) dès 768 px, cartes empilées en dessous
 * (une seule des deux présentations est rendue).
 * `rowLink` (navigation) ou `onRowClick` (panneau…) rendent chaque ligne cliquable ; la cellule
 * principale porte le lien ou le bouton pour le clavier.
 */
export function DataTable<T>({
  rows,
  columns,
  rowKey,
  rowLink,
  onRowClick,
  rowClassName,
  label,
  footer,
  bare,
}: {
  rows: readonly T[]
  columns: Column<T>[]
  rowKey: (row: T) => string
  rowLink?: (row: T) => string
  onRowClick?: (row: T) => void
  rowClassName?: (row: T) => string | undefined
  /** Nom accessible du tableau. */
  label?: string
  /** Ligne de totaux (cellules alignées sur les colonnes). */
  footer?: ReactNode
  /** Déjà dans une carte : pas de cadre extérieur (le quadrillage reste). */
  bare?: boolean
}) {
  const navigate = useNavigate()
  const primary = columns.find((c) => c.primary) ?? columns[0]
  const rest = columns.filter((c) => c !== primary && !c.hideOnMobile)
  const wide = useMediaQuery('(min-width: 768px)')
  const clickable = !!rowLink || !!onRowClick
  const activate = (r: T) => {
    const to = rowLink?.(r)
    if (to) navigate(to)
    else onRowClick?.(r)
  }
  const focusCls = 'rounded text-left outline-none focus-visible:ring-2 focus-visible:ring-brand-500'
  if (wide)
    return (
      <div
        className={clsx(
          'overflow-x-auto bg-white',
          bare ? 'rounded-lg border border-slate-200' : 'rounded-xl border border-slate-200 shadow-xs',
        )}
      >
        <table aria-label={label} className="w-full border-collapse text-sm">
          <thead className="bg-slate-50">
            <tr>
              {columns.map((c) => (
                <th
                  key={c.key}
                  scope="col"
                  className={clsx(
                    'border-r border-b border-slate-200 px-4 py-3 text-xs font-semibold whitespace-nowrap text-slate-600 last:border-r-0',
                    alignCls[c.align ?? 'left'],
                  )}
                >
                  {c.header}
                </th>
              ))}
              {clickable && <th className="w-8 border-b border-slate-200" aria-hidden />}
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => {
              const to = rowLink?.(r)
              return (
                <tr
                  key={rowKey(r)}
                  onClick={clickable ? () => activate(r) : undefined}
                  className={clsx(
                    'border-b border-slate-200 last:border-b-0',
                    clickable && 'cursor-pointer hover:bg-brand-50/50',
                    rowClassName?.(r),
                  )}
                >
                  {columns.map((c) => (
                    <td
                      key={c.key}
                      className={clsx(
                        'border-r border-slate-200 px-4 py-3 align-middle last:border-r-0',
                        alignCls[c.align ?? 'left'],
                        c.className,
                      )}
                    >
                      {c === primary && to ? (
                        <Link to={to} onClick={(e) => e.stopPropagation()} className={focusCls}>
                          {c.cell(r)}
                        </Link>
                      ) : c === primary && onRowClick ? (
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation()
                            onRowClick(r)
                          }}
                          className={focusCls}
                        >
                          {c.cell(r)}
                        </button>
                      ) : (
                        c.cell(r)
                      )}
                    </td>
                  ))}
                  {clickable && (
                    <td className="px-2 text-slate-400">
                      <ChevronRight className="size-4" aria-hidden />
                    </td>
                  )}
                </tr>
              )
            })}
          </tbody>
          {footer && <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">{footer}</tfoot>}
        </table>
      </div>
    )

  // Mobile : une carte par ligne, une colonne par ligne « libellé … valeur ».
  return (
    <ul
      aria-label={label}
      className={clsx(
        'divide-y divide-slate-100 overflow-hidden bg-white',
        bare ? '-mx-4 border-y border-slate-100' : 'rounded-xl border border-slate-200',
      )}
    >
      {rows.map((r) => {
        const to = rowLink?.(r)
        const body = (
          <>
            <div className="min-w-0 flex-1">
              <div className="font-medium">{primary.cell(r)}</div>
              {rest.length > 0 && (
                <dl className="mt-1.5 space-y-0.5 text-sm">
                  {rest.map((c) => (
                    <div key={c.key} className="flex items-baseline justify-between gap-3">
                      <dt className="shrink-0 text-xs text-slate-500">
                        {c.mobileLabel ?? (typeof c.header === 'string' ? c.header : '')}
                      </dt>
                      <dd className={clsx('min-w-0 text-right', c.align === 'right' && 'tabular-nums')}>{c.cell(r)}</dd>
                    </div>
                  ))}
                </dl>
              )}
            </div>
            {clickable && <ChevronRight className="size-4 shrink-0 text-slate-400" aria-hidden />}
          </>
        )
        return (
          <li key={rowKey(r)} className={rowClassName?.(r)}>
            {to ? (
              <Link to={to} className="flex items-center gap-3 px-4 py-3 hover:bg-slate-50">
                {body}
              </Link>
            ) : onRowClick ? (
              <button
                type="button"
                onClick={() => onRowClick(r)}
                className="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-slate-50"
              >
                {body}
              </button>
            ) : (
              <div className="flex items-center gap-3 px-4 py-3">{body}</div>
            )}
          </li>
        )
      })}
    </ul>
  )
}
