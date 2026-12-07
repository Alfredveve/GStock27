/**
 * Montants : l'API envoie des chaînes décimales exactes (« 1234.5 »). Aucun calcul en `number`
 * côté client : formatage textuel uniquement (« 1 234,5 »), sans arrondi.
 */
export function formatMoney(value: string | null | undefined): string {
  if (value == null || value === '') return '—'
  const m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(value.trim())
  if (!m) return value
  const [, sign, int, frac = ''] = m
  const grouped = int.replace(/\B(?=(\d{3})+(?!\d))/g, ' ')
  const trimmed = frac.replace(/0+$/, '')
  return `${sign}${grouped}${trimmed ? `,${trimmed}` : ''}`
}

export function formatInt(value: number): string {
  return formatMoney(String(value))
}

/** Pour les graphiques uniquement (affichage approché) — jamais pour un calcul métier. */
export function chartNumber(value: string): number {
  const n = Number(value)
  return Number.isFinite(n) ? n : 0
}

function parseDecimal(v: string): { int: bigint; scale: number } | null {
  const m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(v.trim())
  if (!m) return null
  const [, sign, i, f = ''] = m
  return { int: BigInt(`${sign}${i}${f}`), scale: f.length }
}

/** a − b exact (chaînes décimales, BigInt ; aucun flottant). `null` si une entrée est invalide. */
export function subtractDecimal(a: string, b: string): string | null {
  const x = parseDecimal(a)
  const y = parseDecimal(b)
  if (!x || !y) return null
  const scale = Math.max(x.scale, y.scale)
  const diff = x.int * 10n ** BigInt(scale - x.scale) - y.int * 10n ** BigInt(scale - y.scale)
  const neg = diff < 0n
  const digits = (neg ? -diff : diff).toString().padStart(scale + 1, '0')
  const int = digits.slice(0, digits.length - scale)
  const frac = scale > 0 ? `.${digits.slice(-scale)}` : ''
  return `${neg ? '-' : ''}${int}${frac}`
}
