/** Sélecteur de mois AAAA-MM. */
export function MonthPicker({ value, onChange }: { value: string; onChange: (m: string) => void }) {
  return (
    <label className="flex items-center gap-2 text-sm font-medium">
      Mois
      <input
        type="month"
        value={value}
        onChange={(e) => e.target.value && onChange(e.target.value)}
        className="min-h-10 rounded-lg border border-slate-300 px-3 font-normal outline-brand-500 print:hidden"
      />
    </label>
  )
}
