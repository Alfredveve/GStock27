import { Minus, Plus } from 'lucide-react'

/** Saisie de quantité au pouce : boutons ≥ 40 px, saisie directe possible. */
export function Stepper({
  value,
  onChange,
  min = 0,
  max,
  label,
}: {
  value: number
  onChange: (v: number) => void
  min?: number
  /** Plafond optionnel (ex. stock disponible) : saisie et boutons ne le dépassent pas. */
  max?: number
  label: string
}) {
  const clamp = (n: number) => Math.min(max ?? Number.POSITIVE_INFINITY, Math.max(min, n))
  return (
    <div className="inline-flex items-center rounded-lg border border-slate-300 bg-white">
      <button
        type="button"
        aria-label={`Diminuer ${label}`}
        onClick={() => onChange(clamp(value - 1))}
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
          onChange(Number.isFinite(n) ? clamp(n) : min)
        }}
        className="w-12 text-center tabular-nums outline-none"
      />
      <button
        type="button"
        aria-label={`Augmenter ${label}`}
        disabled={max !== undefined && value >= max}
        onClick={() => onChange(clamp(value + 1))}
        className="grid size-10 place-items-center text-slate-600 hover:bg-slate-100"
      >
        <Plus className="size-4" aria-hidden />
      </button>
    </div>
  )
}
