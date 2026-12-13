import clsx from 'clsx'
import type { InputHTMLAttributes, ReactNode } from 'react'
import { useCategories } from '../../api/queries'
import { MoneyInput } from '../../components/MoneyInput'

export function Field({
  label,
  error,
  className,
  ...props
}: InputHTMLAttributes<HTMLInputElement> & { label: string; error?: string }) {
  const Input = props.inputMode === 'decimal' ? MoneyInput : 'input'
  return (
    <label className={clsx('block text-sm font-medium', className)}>
      {label}
      <Input
        {...props}
        aria-invalid={!!error}
        className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500 aria-invalid:border-red-400"
      />
      {error && <span className="mt-1 block text-xs font-normal text-red-600">{error}</span>}
    </label>
  )
}

export function Check({
  label,
  checked,
  onChange,
  hint,
  disabled,
}: {
  label: string
  checked: boolean
  onChange: (v: boolean) => void
  hint?: ReactNode
  disabled?: boolean
}) {
  return (
    <label className="flex min-h-10 items-start gap-2 text-sm">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
        className="mt-0.5 size-5 shrink-0 accent-brand-600"
      />
      <span>
        {label}
        {hint && <span className="block text-xs text-slate-500">{hint}</span>}
      </span>
    </label>
  )
}

/** Sélecteur de catégorie natif (ergonomie mobile). `''` = aucune. */
export function CategorySelect({
  value,
  onChange,
  label = 'Catégorie',
  emptyLabel = 'Aucune',
}: {
  value: string
  onChange: (v: string) => void
  label?: string
  emptyLabel?: string
}) {
  const { data } = useCategories()
  return (
    <label className="block text-sm font-medium">
      {label}
      <select
        value={value}
        onChange={(e) => onChange(e.target.value)}
        className="mt-1 block min-h-11 w-full rounded-lg border border-slate-300 bg-white px-3 font-normal outline-brand-500"
      >
        <option value="">{emptyLabel}</option>
        {(data ?? []).map((c) => (
          <option key={c.id} value={c.id} disabled={!c.is_active && c.id !== value}>
            {c.name}
            {!c.is_active && ' (inactive)'}
          </option>
        ))}
      </select>
    </label>
  )
}
