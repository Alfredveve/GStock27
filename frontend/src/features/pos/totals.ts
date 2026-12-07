import type { CompositionItem, Container, PriceType } from '../../api/types'
import { addDecimal, compareDecimal, mulDecimalInt } from '../../lib/money'
import { type CartLine, unitPrice } from './cart'

export interface ContainerFlow {
  containerId: string
  code: string
  name: string
  depositPrice: string
  /** Emballages partis avec la marchandise. */
  out: number
  returned: number
  /** Consigne estimée (vente anonyme) = (partis − rendus) × prix. */
  deposit: string
}

/** Total du panier ; `null` si une ligne n'a pas de prix au type courant. */
export function cartTotal(lines: CartLine[], priceType: PriceType): string | null {
  let acc = '0'
  for (const l of lines) {
    const p = unitPrice(l, priceType)
    if (p === null) return null
    acc = addDecimal(acc, mulDecimalInt(p, l.quantity))
  }
  return acc
}

/**
 * Emballages du panier (même éclatement que le serveur : quantité × composition) et consigne
 * estimée. Le serveur reste l'autorité : la vente renvoie la consigne réellement facturée.
 */
export function containerFlows(
  lines: CartLine[],
  compositions: CompositionItem[],
  containers: Container[],
  returned: Record<string, number>,
  anonymous: boolean,
): ContainerFlow[] {
  const qtyByPackaging = new Map(lines.map((l) => [l.packagingId, l.quantity]))
  const out = new Map<string, number>()
  for (const c of compositions) {
    const q = qtyByPackaging.get(c.packaging_id)
    if (q) out.set(c.container_id, (out.get(c.container_id) ?? 0) + q * c.quantity)
  }
  const byId = new Map(containers.map((c) => [c.id, c]))
  const ids = new Set([...out.keys(), ...Object.keys(returned)])
  return [...ids]
    .flatMap((id) => {
      const c = byId.get(id)
      if (!c) return []
      const o = out.get(id) ?? 0
      const r = returned[id] ?? 0
      const charged = anonymous ? Math.max(0, o - r) : 0
      return [
        {
          containerId: id,
          code: c.code,
          name: c.name,
          depositPrice: c.deposit_price,
          out: o,
          returned: r,
          deposit: mulDecimalInt(c.deposit_price, charged),
        },
      ]
    })
    .sort((a, b) => a.code.localeCompare(b.code))
}

export function depositTotal(flows: ContainerFlow[]): string {
  return flows.reduce((acc, f) => addDecimal(acc, f.deposit), '0')
}

/** Vente anonyme : on ne peut rendre plus de vides que d'emballages partis (règle serveur). */
export function returnedExceedsOut(flows: ContainerFlow[], anonymous: boolean): boolean {
  return anonymous && flows.some((f) => f.returned > f.out)
}

export function isZero(v: string): boolean {
  return compareDecimal(v, '0') === 0
}
