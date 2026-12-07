import { useMemo } from 'react'
import { useCompositions, useContainers } from '../../api/queries'
import { addDecimal } from '../../lib/money'
import { useCart } from './cart'
import { cartTotal, containerFlows, depositTotal, discountTotal, returnedExceedsOut } from './totals'

/** Totaux du panier : marchandise, emballages, consigne estimée et montant à encaisser. */
export function useCartSummary() {
  const lines = useCart((s) => s.lines)
  const priceType = useCart((s) => s.priceType)
  const customer = useCart((s) => s.customer)
  const returned = useCart((s) => s.returned)
  const containers = useContainers()
  const compositions = useCompositions(
    lines.map((l) => ({ productId: l.productId, packagingId: l.packagingId })),
  )
  const anonymous = customer === null

  return useMemo(() => {
    const total = cartTotal(lines, priceType)
    const flows = containerFlows(
      lines,
      compositions.data,
      containers.data ?? [],
      returned,
      anonymous,
    )
    const deposit = depositTotal(flows)
    return {
      total,
      discount: discountTotal(lines),
      flows,
      deposit,
      due: total === null ? null : addDecimal(total, deposit),
      itemCount: lines.reduce((n, l) => n + l.quantity, 0),
      returnedInvalid: returnedExceedsOut(flows, anonymous),
      containersLoading: compositions.isPending || containers.isPending,
      containersError: compositions.isError || containers.isError,
    }
  }, [lines, priceType, returned, anonymous, compositions, containers.data, containers.isPending, containers.isError])
}
