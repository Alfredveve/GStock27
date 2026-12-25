import clsx from 'clsx'
import { useState } from 'react'
import { useReplenishment } from '../../api/queries'
import type { ReplenishmentItem } from '../../api/types'
import { DataTable } from '../../components/DataTable'
import { Card, ErrorBox, Spinner } from '../../components/ui'
import { Check } from '../catalog/fields'
import { errorMessage } from '../../lib/api'
import { formatInt } from '../../lib/money'
import { useAuth } from '../../stores/auth'
import { replenishmentLine } from './replenishment'

const HORIZONS = [7, 14, 30, 60] as const

/** Prévision : vendu sur la fenêtre du serveur (90 j), stock courant, quantité pour couvrir l'horizon. */
export function ReplenishmentPanel() {
  const depotId = useAuth((s) => s.depotId)
  const [horizon, setHorizon] = useState<number>(30)
  const [onlyOrder, setOnlyOrder] = useState(false)
  const q = useReplenishment(depotId, horizon)

  return (
    <Card>
      <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
        <div role="group" aria-label="Horizon de couverture" className="flex flex-wrap gap-2">
          {HORIZONS.map((h) => (
            <button
              key={h}
              type="button"
              aria-pressed={horizon === h}
              onClick={() => setHorizon(h)}
              className={clsx(
                'min-h-10 rounded-full px-3 text-sm font-medium outline-none focus-visible:ring-2 focus-visible:ring-brand-500',
                horizon === h ? 'bg-brand-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200',
              )}
            >
              {h} jours
            </button>
          ))}
        </div>
        <Check label="À commander seulement" checked={onlyOrder} onChange={setOnlyOrder} />
      </div>

      {q.isPending ? (
        <Spinner />
      ) : q.isError ? (
        <ErrorBox message={errorMessage(q.error)} />
      ) : (
        <Body
          windowDays={q.data.window_days}
          horizon={q.data.horizon_days}
          items={q.data.items.filter((i) => !onlyOrder || i.needs_reorder)}
          total={q.data.items.length}
        />
      )}
      {q.data && (
        <p className="mt-3 text-xs text-slate-500">
          Calcul sur les ventes des {q.data.window_days} derniers jours, retours déduits. Quantités en unité de base.
        </p>
      )}
    </Card>
  )
}

function Body({
  windowDays,
  horizon,
  items,
  total,
}: {
  windowDays: number
  horizon: number
  items: ReplenishmentItem[]
  total: number
}) {
  if (total === 0) return <p className="text-sm text-slate-500">Aucune vente sur les {windowDays} derniers jours.</p>
  if (items.length === 0) return <p className="text-sm text-slate-500">Aucun produit à commander pour {horizon} jours.</p>
  return (
    <DataTable
      bare
      label="Prévision de réapprovisionnement"
      rows={items}
      rowKey={(r) => r.product_id}
      columns={[
        {
          key: 'name',
          header: 'Produit',
          primary: true,
          cell: (r) => (
            <span>
              {r.name} <span className="text-slate-500">{r.sku}</span>
            </span>
          ),
        },
        {
          key: 'current',
          header: 'Stock',
          align: 'right',
          cell: (r) => (
            <span className={clsx(r.current_base <= 0 && 'font-semibold text-red-700')}>{formatInt(r.current_base)}</span>
          ),
        },
        {
          key: 'sold',
          header: `Vendu (${windowDays} j)`,
          align: 'right',
          hideOnMobile: true,
          cell: (r) => formatInt(r.sold_base),
        },
        {
          key: 'cover',
          header: 'Couverture',
          align: 'right',
          cell: (r) => {
            const { daysLeft } = replenishmentLine(r, windowDays, horizon)
            return daysLeft === null ? '—' : `${formatInt(daysLeft)} j`
          },
        },
        {
          key: 'order',
          header: 'À commander',
          align: 'right',
          cell: (r) => {
            const { toOrder } = replenishmentLine(r, windowDays, horizon)
            return toOrder > 0 ? (
              <span className="font-semibold text-amber-700">{formatInt(toOrder)}</span>
            ) : (
              <span className="text-slate-500">—</span>
            )
          },
        },
      ]}
    />
  )
}
