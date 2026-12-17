import { useCurrency } from '../stores/currency'

/**
 * Montants : l'API envoie des chaînes décimales exactes (« 1234.5 »). Aucun calcul en `number`
 * côté client : formatage textuel uniquement (« 1 234,5 »), sans arrondi.
 */
/** Nombre décimal exact au format français (« 1 234 567,5 »), sans devise. */
export function formatAmount(value: string | null | undefined): string {
  if (value == null || value === '') return '—'
  const m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(value.trim())
  if (!m) return value
  const [, sign, int, frac = ''] = m
  const grouped = int.replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f')
  const trimmed = frac.replace(/0+$/, '')
  return `${sign}${grouped}${trimmed ? `,${trimmed}` : ''}`
}

/**
 * Montant affiché avec le libellé de la devise de l'installation : « 5 000,00GNF ».
 * Au moins 2 décimales, libellé collé au montant. Arrondi à 2 décimales pour l'affichage seulement
 * (demi-supérieur, en chaînes ; le calcul reste exact côté serveur).
 */
export function formatMoney(value: string | null | undefined, label: string = useCurrency.getState().label): string {
  const m = value == null ? null : /^(-?)(\d+)(?:\.(\d+))?$/.exec(value.trim())
  if (!m) return formatAmount(value)
  const [, sign, int, frac = ''] = m
  // Centimes entiers (BigInt, sans flottant) : arrondi au centime le plus proche, demi-supérieur.
  const cents = BigInt(int) * 100n + BigInt((frac + '00').slice(0, 2)) + (Number(frac[2] ?? '0') >= 5 ? 1n : 0n)
  const whole = (cents / 100n).toString().replace(/\B(?=(\d{3})+(?!\d))/g, '\u202f')
  const dec = (cents % 100n).toString().padStart(2, '0')
  const negative = sign === '-' && cents > 0n
  return `${negative ? '-' : ''}${whole},${dec}${label}`
}

export function formatInt(value: number): string {
  return formatAmount(String(value))
}

/** Pour les graphiques uniquement (affichage approché) — jamais pour un calcul métier. */
export function chartNumber(value: string): number {
  const n = Number(value)
  return Number.isFinite(n) ? n : 0
}

type Dec = { int: bigint; scale: number }

function parseDecimal(v: string): Dec | null {
  const m = /^(-?)(\d+)(?:\.(\d+))?$/.exec(v.trim())
  if (!m) return null
  const [, sign, i, f = ''] = m
  return { int: BigInt(`${sign}${i}${f}`), scale: f.length }
}

function align(a: Dec, b: Dec): [bigint, bigint, number] {
  const scale = Math.max(a.scale, b.scale)
  return [a.int * 10n ** BigInt(scale - a.scale), b.int * 10n ** BigInt(scale - b.scale), scale]
}

function render(n: bigint, scale: number): string {
  const neg = n < 0n
  const digits = (neg ? -n : n).toString().padStart(scale + 1, '0')
  const int = digits.slice(0, digits.length - scale)
  const frac = scale > 0 ? digits.slice(-scale).replace(/0+$/, '') : ''
  return `${neg ? '-' : ''}${int}${frac ? `.${frac}` : ''}`
}

/** Montant valide pour l'API : ≥ 0, 4 décimales max (même règle que le serveur). */
export function isValidAmount(v: string): boolean {
  return /^\d+(\.\d{1,4})?$/.test(v.trim())
}

/**
 * Saisie utilisateur « 1 500,5 » → « 1500.5 » (null si invalide ou si plus de décimales
 * significatives que `decimals`, par défaut celles de la devise de l'installation).
 */
export function parseAmountInput(v: string, decimals: number = useCurrency.getState().decimals): string | null {
  const s = v.replace(/[\s ]/g, '').replace(',', '.')
  if (!isValidAmount(s)) return null
  const out = render(parseDecimal(s)!.int, parseDecimal(s)!.scale)
  return (out.split('.')[1] ?? '').length > decimals ? null : out
}

/** a + b exact. */
export function addDecimal(a: string, b: string): string {
  const x = parseDecimal(a)
  const y = parseDecimal(b)
  if (!x || !y) throw new Error(`montant invalide : ${a} / ${b}`)
  const [p, q, scale] = align(x, y)
  return render(p + q, scale)
}

/** a − b exact. `null` si une entrée est invalide. */
export function subtractDecimal(a: string, b: string): string | null {
  const x = parseDecimal(a)
  const y = parseDecimal(b)
  if (!x || !y) return null
  const [p, q, scale] = align(x, y)
  return render(p - q, scale)
}

/** a × n (entier) exact. */
export function mulDecimalInt(a: string, n: number): string {
  const x = parseDecimal(a)
  if (!x || !Number.isSafeInteger(n)) throw new Error(`montant invalide : ${a} × ${n}`)
  return render(x.int * BigInt(n), x.scale)
}

/** a × n / d arrondi à 4 décimales (demi loin de zéro), comme le serveur. */
export function prorata4(a: string, n: number, d: number): string {
  const x = parseDecimal(a)
  if (!x || !Number.isSafeInteger(n) || !Number.isSafeInteger(d) || d <= 0) throw new Error(`prorata invalide : ${a}`)
  // Mise à l'échelle 4 décimales (x.scale ≤ 4 ou au-delà : on garde 4 + scale pour l'exactitude).
  const num = x.int * BigInt(n) * 10n ** 4n
  const den = BigInt(d) * 10n ** BigInt(x.scale)
  const neg = num < 0n
  const abs = neg ? -num : num
  const q = (abs * 2n + den) / (2n * den)
  return render(neg ? -q : q, 4)
}

/** Comparaison exacte : −1, 0 ou 1. */
export function compareDecimal(a: string, b: string): number {
  const x = parseDecimal(a)
  const y = parseDecimal(b)
  if (!x || !y) throw new Error(`montant invalide : ${a} / ${b}`)
  const [p, q] = align(x, y)
  return p < q ? -1 : p > q ? 1 : 0
}
