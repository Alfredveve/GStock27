import { useDepots } from '../../api/queries'
import type { Depot } from '../../api/types'

/** Libellé « CODE — Nom » d'un dépôt (identifiant brut si inconnu). */
export function useDepotLabel() {
  const { data } = useDepots()
  const byId = new Map((data ?? []).map((d: Depot) => [d.id, d]))
  return (id: string, short = false) => {
    const d = byId.get(id)
    if (!d) return id.slice(0, 8)
    return short ? d.code : `${d.code} — ${d.name}`
  }
}
