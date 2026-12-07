import { describe, expect, it } from 'vitest'
import type { SaleResponse } from '../../api/types'
import { cancellationEffects } from './refund'

const sale = (payments: SaleResponse['payments'], change_due: string) =>
  ({ payments, change_due }) as SaleResponse

describe('cancellationEffects', () => {
  it('espèces nettes de la monnaie, crédit et autres moyens séparés', () => {
    expect(
      cancellationEffects(
        sale(
          [
            { method: 'mobile_money', amount: '500', reference: null },
            { method: 'cash', amount: '1000', reference: null },
          ],
          '750',
        ),
      ),
    ).toEqual({ cash: '250', credit: '0', other: '500' })
    expect(
      cancellationEffects(
        sale(
          [
            { method: 'cash', amount: '2000', reference: null },
            { method: 'credit', amount: '3600.5', reference: null },
          ],
          '0',
        ),
      ),
    ).toEqual({ cash: '2000', credit: '3600.5', other: '0' })
  })
})
