import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { Button, Card, Spinner } from '../../components/ui'
import { dateTime } from '../../lib/format'
import { addDecimal, formatMoney } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'
import { dismissRejected, listRejected, listRejectedForDepot } from './outbox'
import { refreshCounts } from './useOffline'

/**
 * Ventes hors ligne refusées définitivement par le serveur : conservées sur l'appareil avec
 * le motif, à régulariser à la main par le gérant (puis retirées de la liste).
 */
export function RejectedSalesPage() {
  const userId = useAuth((s) => s.user?.id ?? '')
  const depotId = useAuth((s) => s.depotId ?? '')
  // Gérant : toutes les ventes refusées de l'appareil pour ce dépôt, et lui seul les retire.
  const manager = isManager(useAuth((s) => s.user))
  const qc = useQueryClient()
  const key = ['offline-rejected', userId, depotId, manager]
  const list = useQuery({
    queryKey: key,
    queryFn: () => (manager ? listRejectedForDepot(depotId) : listRejected(userId, depotId)),
  })
  const [confirm, setConfirm] = useState<string | null>(null)

  const dismiss = async (id: string) => {
    await dismissRejected(id)
    setConfirm(null)
    await refreshCounts(userId, depotId)
    await qc.invalidateQueries({ queryKey: key })
  }

  return (
    <div className="space-y-3">
      <h1 className="text-2xl font-extrabold">Ventes à traiter</h1>
      <p className="text-sm text-slate-600">
        Ventes encaissées hors ligne que le serveur a refusées (aussi inscrites au journal d'audit).
        L'argent a été encaissé : {manager
          ? 'régularisez chaque vente (nouvelle vente, ajustement…) puis retirez-la de la liste.'
          : 'signalez-les au gérant, qui les régularise.'}
      </p>
      {list.isPending ? (
        <Spinner />
      ) : (list.data ?? []).length === 0 ? (
        <Card>
          <p className="text-sm text-slate-500">Aucune vente à traiter.</p>
        </Card>
      ) : (
        (list.data ?? []).map((r) => {
          const paid = r.sale.payments.reduce((s, p) => addDecimal(s, p.amount), '0')
          return (
            <Card key={r.operation_id} title={`Ticket ${r.offline_ref}`}>
              <p className="text-sm text-slate-600">
                Vendue le {dateTime(r.createdAt)} · {r.sale.lines.length} ligne(s) · encaissé {formatMoney(paid)}
              </p>
              <p className="mt-1 text-sm font-medium text-red-700">{r.error.message}</p>
              <ul className="mt-2 text-sm text-slate-600">
                {r.sale.lines.map((l) => (
                  <li key={l.packaging_id}>
                    {l.quantity} × {formatMoney(l.unit_price)}
                  </li>
                ))}
              </ul>
              <div className="mt-3">
                {!manager ? null : confirm === r.operation_id ? (
                  <div className="flex flex-wrap gap-2">
                    <Button variant="secondary" onClick={() => setConfirm(null)}>
                      Garder
                    </Button>
                    <Button onClick={() => void dismiss(r.operation_id)}>Confirmer : vente régularisée</Button>
                  </div>
                ) : (
                  <Button variant="secondary" onClick={() => setConfirm(r.operation_id)}>
                    Retirer de la liste
                  </Button>
                )}
              </div>
            </Card>
          )
        })
      )}
    </div>
  )
}
