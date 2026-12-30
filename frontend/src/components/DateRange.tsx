import { Button } from './ui'
import { type DateRangeValue, isBadRange, NO_RANGE } from '../lib/dateRange'

const input = 'min-h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm outline-brand-500'

/** Filtre « du … au … » (jours inclus) ; le parent applique `rangeBounds` à sa requête. */
export function DateRange({
  value,
  onChange,
  label = 'Période',
}: {
  value: DateRangeValue
  onChange: (r: DateRangeValue) => void
  label?: string
}) {
  const active = value.from !== '' || value.to !== ''
  return (
    <div className="flex flex-wrap items-center gap-2" role="group" aria-label={label}>
      <label className="flex items-center gap-1.5 text-sm text-slate-600">
        Du
        <input
          type="date"
          aria-label={`${label} : date de début`}
          value={value.from}
          max={value.to || undefined}
          onChange={(e) => onChange({ ...value, from: e.target.value })}
          className={input}
        />
      </label>
      <label className="flex items-center gap-1.5 text-sm text-slate-600">
        au
        <input
          type="date"
          aria-label={`${label} : date de fin`}
          value={value.to}
          min={value.from || undefined}
          onChange={(e) => onChange({ ...value, to: e.target.value })}
          className={input}
        />
      </label>
      {active && (
        <Button variant="ghost" onClick={() => onChange(NO_RANGE)}>
          Effacer les dates
        </Button>
      )}
      {isBadRange(value) && (
        <p role="alert" className="w-full text-sm text-red-700">
          La date de début doit être antérieure ou égale à la date de fin : filtre ignoré.
        </p>
      )}
    </div>
  )
}
