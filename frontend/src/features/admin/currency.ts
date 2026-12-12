import type { Currency } from '../../api/types'
import { compareDecimal, parseAmountInput } from '../../lib/money'

export const CURRENCY_PRESETS: Record<'GNF' | 'XOF' | 'USD' | 'EUR', Currency> = {
  GNF: {
    code: 'GNF',
    label: 'GNF',
    decimals: 0,
    denominations: ['20000', '10000', '5000', '2000', '1000', '500', '100', '50', '25', '10', '5', '1'],
  },
  XOF: {
    code: 'XOF',
    label: 'FCFA',
    decimals: 0,
    denominations: ['10000', '5000', '2000', '1000', '500', '250', '200', '100', '50', '25', '10', '5'],
  },
  USD: {
    code: 'USD',
    label: '$',
    decimals: 2,
    denominations: ['100', '50', '20', '10', '5', '1', '0.25', '0.1', '0.05', '0.01'],
  },
  EUR: {
    code: 'EUR',
    label: '€',
    decimals: 2,
    denominations: ['500', '200', '100', '50', '20', '10', '5', '2', '1', '0.5', '0.2', '0.1', '0.05', '0.02', '0.01'],
  },
}

/** Saisie de l'écran : décimales en texte, coupures une par ligne. */
export interface CurrencyFormState {
  code: string
  label: string
  decimals: string
  denominations: string
}

export function currencyForm(c: Currency): CurrencyFormState {
  return {
    code: c.code,
    label: c.label,
    decimals: String(c.decimals),
    denominations: c.denominations.join('\n'),
  }
}

/** Mêmes règles que le serveur (`PUT /settings/currency`). */
export function currencyPayload(f: CurrencyFormState): { value: Currency } | { error: string } {
  const code = f.code.trim().toUpperCase()
  if (!/^[A-Z]{3}$/.test(code)) return { error: 'Code : 3 lettres (ex. GNF).' }
  const label = f.label.trim()
  if (label.length < 1 || [...label].length > 8) return { error: 'Libellé : 1 à 8 caractères.' }
  if (!/^[0-4]$/.test(f.decimals.trim())) return { error: 'Décimales : de 0 à 4.' }
  const decimals = Number(f.decimals.trim())
  const lines = f.denominations.split('\n').map((l) => l.trim()).filter((l) => l !== '')
  if (lines.length < 1 || lines.length > 20) return { error: 'Coupures : de 1 à 20, une par ligne.' }
  const denominations: string[] = []
  for (const l of lines) {
    const d = parseAmountInput(l, decimals)
    if (d === null || compareDecimal(d, '0') <= 0) {
      return { error: `Coupure « ${l} » invalide (montant > 0, ${decimals} décimale(s) au plus).` }
    }
    const prev = denominations.at(-1)
    if (prev !== undefined && compareDecimal(prev, d) <= 0) {
      return { error: 'Coupures : de la plus grande à la plus petite, sans doublon.' }
    }
    denominations.push(d)
  }
  return { value: { code, label, decimals, denominations } }
}
