import { useQuery } from '@tanstack/react-query'
import type { CompositionItem, Container, Customer, Product, SyncSnapshot } from '../../api/types'
import { useAuth } from '../../stores/auth'
import { sellableStock } from '../pos/availability'
import { loadSnapshot } from './outbox'
import { refreshSnapshot } from './sync'

const norm = (s: string) => s.trim().toLowerCase()

/** Produits actifs de l'instantané au format du catalogue (recherche nom / SKU / code). */
export function snapshotProducts(snap: SyncSnapshot, search: string): Product[] {
  const q = norm(search)
  return snap.products
    .filter((p) => !q || norm(p.name).includes(q) || norm(p.sku).includes(q))
    .map((p) => ({
      id: p.id,
      sku: p.sku,
      name: p.name,
      category_id: null,
      kind: p.track_stock ? 'product' : 'service',
      is_alcoholic: false,
      track_stock: p.track_stock,
      is_active: true,
      // Seuil de marge absent de l'instantané caisse (contrôle au serveur) : seuil global.
      margin_threshold: null,
      packagings: p.packagings.map((k) => ({
        id: k.id,
        product_id: p.id,
        name: k.name,
        units_per_package: k.units_per_package,
        is_base: k.is_base,
        barcode: null,
        price_retail: k.price_retail,
        price_wholesale: k.price_wholesale,
        is_sellable: k.is_sellable,
        is_purchasable: true,
        is_active: true,
      })),
    }))
}

/** Stock vendable par produit (unité de base) : stock moins réserve, négatif compris. */
export function snapshotStock(snap: SyncSnapshot): Map<string, number> {
  return new Map(snap.stock.map((s) => [s.product_id, sellableStock(s.quantity_base, s.min_quantity_base)]))
}

/** Clients actifs (sans solde ni plafond : le crédit est impossible hors ligne). */
export function snapshotCustomers(snap: SyncSnapshot, search: string): Customer[] {
  const q = norm(search)
  return snap.customers
    .filter((c) => !q || [c.name, c.code, c.phone ?? ''].some((v) => norm(v).includes(q)))
    .slice(0, 20)
    .map((c) => ({
      id: c.id,
      code: c.code,
      name: c.name,
      phone: c.phone,
      address: null,
      credit_limit: '0',
      balance: '0',
      is_active: true,
    }))
}

export function snapshotContainers(snap: SyncSnapshot): Container[] {
  return snap.containers.map((c) => ({
    id: c.id,
    code: c.name,
    name: c.name,
    deposit_price: c.deposit_price,
    is_active: true,
  }))
}

export function snapshotCompositions(snap: SyncSnapshot, packagingIds: string[]): CompositionItem[] {
  const names = new Map(snap.containers.map((c) => [c.id, c.name]))
  const wanted = new Set(packagingIds)
  return snap.products.flatMap((p) =>
    p.packagings
      .filter((k) => wanted.has(k.id))
      .flatMap((k) =>
        k.containers.map((c) => ({
          packaging_id: k.id,
          container_id: c.container_id,
          code: names.get(c.container_id) ?? '',
          name: names.get(c.container_id) ?? '',
          quantity: c.quantity,
        })),
      ),
  )
}

export const snapshotKey = (userId: string, depotId: string) => ['snapshot', userId, depotId] as const

/**
 * Instantané local du dépôt courant (rafraîchi par la boucle de synchronisation) ; chargé
 * depuis le serveur s'il n'existe pas encore. `null` : jamais chargé (hors ligne dès le départ).
 */
export function useSnapshot() {
  const userId = useAuth((s) => s.user?.id ?? null)
  const depotId = useAuth((s) => s.depotId)
  return useQuery({
    queryKey: snapshotKey(userId ?? '', depotId ?? ''),
    enabled: !!userId && !!depotId,
    staleTime: Infinity,
    queryFn: async (): Promise<SyncSnapshot | null> => {
      if (!userId || !depotId) return null
      const stored = await loadSnapshot(userId, depotId)
      if (stored) return stored.data
      try {
        await refreshSnapshot(userId, depotId)
      } catch {
        return null
      }
      return (await loadSnapshot(userId, depotId))?.data ?? null
    },
  })
}
