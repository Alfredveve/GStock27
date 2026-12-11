/**
 * Données de la caisse : l'instantané local du dépôt est la source (en ligne comme hors ligne)
 * dès qu'il existe ; sinon repli sur l'API. Les clients restent lus en ligne quand c'est
 * possible (solde et plafond nécessaires au crédit), dans l'instantané sinon.
 */
import { useEffect, useMemo } from 'react'
import { useCompositions, useContainers, useCustomers, useProducts, useStock } from '../../api/queries'
import { useAuth } from '../../stores/auth'
import {
  snapshotCompositions,
  snapshotContainers,
  snapshotCustomers,
  snapshotProducts,
  snapshotStock,
  useSnapshot,
} from './snapshot'
import { syncNow, useOffline } from './useOffline'
import { type CatalogPrices, useCart } from '../pos/cart'

/** Résultat minimal commun aux deux sources. */
interface PosQuery<T> {
  data: T | undefined
  isPending: boolean
  isError: boolean
  error: unknown
}

function local<T>(data: T): PosQuery<T> {
  return { data, isPending: false, isError: false, error: null }
}

export function usePosProducts(search: string) {
  const snap = useSnapshot()
  const useLocal = !!snap.data
  const remote = useProducts(search, snap.isFetched && !useLocal)
  const data = useMemo(() => (snap.data ? snapshotProducts(snap.data, search) : undefined), [snap.data, search])
  if (snap.isPending) return { ...local(undefined), isPending: true }
  return useLocal ? local(data) : remote
}

export function usePosStock() {
  const depotId = useAuth((s) => s.depotId)
  const snap = useSnapshot()
  const remote = useStock(depotId, snap.isFetched && !snap.data)
  const data = useMemo(() => (snap.data ? snapshotStock(snap.data) : undefined), [snap.data])
  return snap.data ? local(data) : remote
}

export function usePosCustomers(search: string) {
  const { online } = useOffline()
  const snap = useSnapshot()
  const useLocal = !online && !!snap.data
  const remote = useCustomers(search, !useLocal)
  const data = useMemo(() => (snap.data ? snapshotCustomers(snap.data, search) : undefined), [snap.data, search])
  return useLocal ? local(data) : remote
}

export function usePosContainers() {
  const snap = useSnapshot()
  const remote = useContainers(snap.isFetched && !snap.data)
  const data = useMemo(() => (snap.data ? snapshotContainers(snap.data) : undefined), [snap.data])
  return snap.data ? local(data) : remote
}

export function usePosCompositions(lines: { productId: string; packagingId: string }[]) {
  const snap = useSnapshot()
  const remote = useCompositions(lines, snap.isFetched && !snap.data)
  const ids = lines.map((l) => l.packagingId).join(',')
  const data = useMemo(
    () => (snap.data ? snapshotCompositions(snap.data, ids ? ids.split(',') : []) : undefined),
    [snap.data, ids],
  )
  if (snap.data) return { data: data ?? [], isPending: false, isError: false }
  return remote
}

/**
 * Caisse ouverte : instantané rafraîchi tout de suite (pas d'attente de 2 min), puis chaque
 * nouvelle version remet les lignes du panier au prix catalogue courant — le serveur facture
 * ce prix, l'écran et la monnaie rendue doivent l'afficher aussi.
 */
export function useCartRepricing() {
  const snap = useSnapshot()
  const reprice = useCart((s) => s.reprice)
  useEffect(() => {
    syncNow()
  }, [])
  useEffect(() => {
    if (!snap.data) return
    const catalog: CatalogPrices = new Map()
    for (const p of snap.data.products) {
      for (const k of p.packagings) catalog.set(k.id, { retail: k.price_retail, wholesale: k.price_wholesale })
    }
    reprice(catalog)
  }, [snap.data, reprice])
}
