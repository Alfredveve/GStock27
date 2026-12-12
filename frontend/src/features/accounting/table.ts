import { compareDecimal, formatMoney } from '../../lib/money'

/** Montant de colonne débit/crédit : vide si nul. */
export const amount = (v: string) => (compareDecimal(v, '0') === 0 ? '' : formatMoney(v))

export const th = 'px-3 py-2 text-left text-xs font-semibold text-slate-500'
export const thNum = 'px-3 py-2 text-right text-xs font-semibold text-slate-500'
export const td = 'px-3 py-2 align-top'
export const tdNum = 'px-3 py-2 text-right align-top tabular-nums whitespace-nowrap'
