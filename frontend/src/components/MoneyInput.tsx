import type { InputHTMLAttributes } from 'react'
import { useCurrency } from '../stores/currency'

/**
 * Champ de montant : le libellé de la devise est affiché dans le champ, à droite.
 * Les marges (`m*-…`) passées dans `className` s'appliquent au conteneur.
 */
export function MoneyInput({ className = '', style, ...props }: InputHTMLAttributes<HTMLInputElement>) {
  const label = useCurrency((s) => s.label)
  const classes = className.split(/\s+/).filter(Boolean)
  const isMargin = (c: string) => /^-?m[trblxy]?-/.test(c)
  const outer = classes.filter(isMargin).join(' ')
  const inner = classes.filter((c) => !isMargin(c)).join(' ')
  return (
    <span className={`relative block ${outer}`}>
      <input
        inputMode="decimal"
        {...props}
        className={inner}
        style={{ ...style, paddingRight: `calc(${label.length}ch + 1.25rem)` }}
      />
      <span
        aria-hidden
        className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-sm font-normal text-slate-500"
      >
        {label}
      </span>
    </span>
  )
}
