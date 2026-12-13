import { describe, expect, it } from 'vitest'
import { entryPayload, expensePayload, totalBalance, transferPayload } from './treasury'

describe('treasury', () => {
  it('transferPayload', () => {
    const base = { from: 'a', to: 'b', amount: '80 000', reference: ' BRD-12 ', notes: '' }
    expect(transferPayload(base, 'k')).toEqual({
      value: { idempotency_key: 'k', from_account_id: 'a', to_account_id: 'b', amount: '80000', reference: 'BRD-12' },
    })
    expect(transferPayload({ ...base, to: 'a' }, 'k')).toEqual({ error: 'Choisissez deux comptes différents.' })
    expect(transferPayload({ ...base, amount: '0' }, 'k')).toEqual({ error: 'Montant supérieur à 0, 4 décimales au plus.' })
  })
  it('expensePayload', () => {
    const f = { categoryId: 'c', amount: '12500,5', payee: ' Total ', reason: 'plein', receiptRef: '', accountId: '' }
    expect(expensePayload(f, 'k')).toEqual({
      value: { idempotency_key: 'k', category_id: 'c', amount: '12500.5', payee: 'Total', reason: 'plein' },
    })
    expect(expensePayload({ ...f, accountId: 'bank' }, 'k')).toMatchObject({ value: { account_id: 'bank' } })
    expect(expensePayload({ ...f, payee: ' ' }, 'k')).toEqual({ error: 'Bénéficiaire requis.' })
    expect(expensePayload({ ...f, categoryId: '' }, 'k')).toEqual({ error: 'Choisissez une catégorie.' })
  })
  it('entryPayload', () => {
    expect(entryPayload({ kind: 'adjustment', amount: '-9 900', reason: 'écart' }, 'k')).toEqual({
      value: { idempotency_key: 'k', kind: 'adjustment', amount: '-9900', reason: 'écart' },
    })
    expect(entryPayload({ kind: 'bank_out', amount: '-5', reason: 'x' }, 'k')).toEqual({
      error: 'Montant supérieur à 0, 4 décimales au plus.',
    })
    expect(entryPayload({ kind: 'bank_in', amount: '5', reason: '' }, 'k')).toEqual({ error: 'Motif requis.' })
    // Solde d'ouverture : motif facultatif, montant positif seulement.
    expect(entryPayload({ kind: 'opening', amount: '250 000', reason: '' }, 'k')).toEqual({
      value: { idempotency_key: 'k', kind: 'opening', amount: '250000' },
    })
    expect(entryPayload({ kind: 'opening', amount: '-5', reason: '' }, 'k')).toEqual({
      error: 'Montant supérieur à 0, 4 décimales au plus.',
    })
  })
  it('totalBalance', () => {
    expect(totalBalance([{ balance: '1000.5' }, { balance: '2500' }])).toBe('3500.5')
  })
})
