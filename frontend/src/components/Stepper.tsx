import { Minus, Plus } from 'lucide-react'

/** Saisie de quantité au pouce : boutons ≥ 40 px, saisie directe possible. */
export function Stepper({
  value,
  onChange,
  min = 0,
  label,
}: {
  value: number
  onChange: (v: number) => void
  min?: number
  label: string
}) {
  return (
    <div className="inline-flex items-center rounded-lg border border-slate-300 bg-white">
      <button
        type="button"
        aria-label={`Diminuer ${label}`}
        onClick={() => onChange(Math.max(min, value - 1))}
        className="grid size-10 place-items-center text-slate-600 hover:bg-slate-100"
      >
        <Minus className="size-4" aria-hidden />
      </button>
      <input
        aria-label={label}
        inputMode="numeric"
        value={value}
        onChange={(e) => {
          const n = Number.parseInt(e.target.value.replace(/\D/g, '') || '0', 10)
          onChange(Number.isFinite(n) ? Math.max(min, n) : min)
        }}
        className="w-12 text-center tabular-nums outline-none"
      />
      <button
        type="button"
        aria-label={`Augmenter ${label}`}
        onClick={() => onChange(value + 1)}
        className="grid size-10 place-items-center text-slate-600 hover:bg-slate-100"
      >
        <Plus className="size-4" aria-hidden />
      </button>
    </div>
  )
}
