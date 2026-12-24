import type { ActivityMovement, StockMovementType } from '../../api/types'
import { MOVEMENT_LABEL } from '../stock/stock'

/** Une opération de stock (vente, réception, transfert…) d'un dépôt : ses lignes regroupées. */
export interface Activity {
  key: string
  depotId: string
  depotCode: string
  depotName: string
  type: StockMovementType
  label: string
  /** Produits distincts touchés. */
  products: string[]
  user: string | null
  at: string
  /** Document lié ; journal des mouvements pour le dépôt courant ; `null` sinon (rien à ouvrir). */
  to: string | null
}

/** Horodatage comparable quel que soit le format ISO (`Z`, `+00:00`, microsecondes). */
const time = (iso: string) => Date.parse(iso)

const LINK: Record<string, (id: string) => string> = {
  sale: (id) => `/sales/${id}`,
  purchase: (id) => `/purchases/${id}`,
  transfer: (id) => `/transfers/${id}`,
  inventory: (id) => `/inventories/${id}`,
}

function linkOf(m: ActivityMovement, currentDepot: string | null): string | null {
  const to = m.reference_type && m.reference_id ? LINK[m.reference_type] : undefined
  if (to && m.reference_id) return to(m.reference_id)
  return m.depot_id === currentDepot ? '/stock?tab=movements' : null
}

/**
 * Regroupe les mouvements de tous les dépôts (du plus récent au plus ancien) par opération. Les déconditionnements
 * automatiques accompagnent une autre opération : ils ne donnent pas d'activité à eux seuls.
 */
export function groupActivity(movements: readonly ActivityMovement[], currentDepot: string | null = null): Activity[] {
  const byOp = new Map<string, ActivityMovement[]>()
  for (const m of movements) {
    const list = byOp.get(m.operation_id)
    if (list) list.push(m)
    else byOp.set(m.operation_id, [m])
  }
  const out: Activity[] = []
  for (const [key, ms] of byOp) {
    const main = ms.find((m) => m.movement_type !== 'unpack')
    if (!main) continue
    const products = [...new Set(ms.filter((m) => m.movement_type !== 'unpack').map((m) => m.product_name))]
    const at = ms.reduce((a, m) => (time(m.created_at) > time(a) ? m.created_at : a), main.created_at)
    out.push({
      key,
      depotId: main.depot_id,
      depotCode: main.depot_code,
      depotName: main.depot_name,
      type: main.movement_type,
      label: MOVEMENT_LABEL[main.movement_type] ?? main.movement_type,
      products,
      user: main.user_name,
      at,
      to: linkOf(main, currentDepot),
    })
  }
  return out.sort((a, b) => time(b.at) - time(a.at))
}

/** Opérations postérieures au dernier passage (aucun passage : rien de nouveau, pas d'historique en alerte). */
export function unseen(activities: readonly Activity[], lastSeen: string | null): Activity[] {
  if (!lastSeen) return []
  const seen = time(lastSeen)
  return activities.filter((a) => time(a.at) > seen)
}

/** « Bière 65cl », « Bière 65cl et Soda », « Bière 65cl et 2 autres ». */
export function productsText(products: readonly string[]): string {
  if (products.length <= 1) return products[0] ?? ''
  if (products.length === 2) return `${products[0]} et ${products[1]}`
  return `${products[0]} et ${products.length - 1} autres`
}

/** « à l'instant », « il y a 5 min », « il y a 2 h », sinon date courte. */
export function ago(iso: string, now = Date.now()): string {
  const min = Math.floor((now - new Date(iso).getTime()) / 60_000)
  if (min < 1) return "à l'instant"
  if (min < 60) return `il y a ${min} min`
  if (min < 24 * 60) return `il y a ${Math.floor(min / 60)} h`
  return new Date(iso).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' })
}
