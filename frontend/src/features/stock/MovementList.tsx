import { Link } from 'react-router'
import { useStockMovements } from '../../api/queries'
import { Button, ErrorBox, Spinner } from '../../components/ui'
import { errorMessage } from '../../lib/api'
import { dateTime } from '../../lib/format'
import { formatInt, formatMoney } from '../../lib/money'
import { isManager, useAuth } from '../../stores/auth'
import { MOVEMENT_LABEL } from './stock'

/** Journal des mouvements (dépôt courant, éventuellement un seul produit). Valeur : Admin/Superuser. */
export function MovementList({ productId }: { productId?: string }) {
  const depotId = useAuth((s) => s.depotId)
  const manager = isManager(useAuth((s) => s.user))
  const q = useStockMovements(depotId, productId)
  const items = q.data?.pages.flatMap((p) => p.items) ?? []
  if (q.isPending) return <Spinner />
  if (q.isError) return <ErrorBox message={errorMessage(q.error)} />
  if (items.length === 0) return <p className="text-sm text-slate-500">Aucun mouvement.</p>
  return (
    <>
      <ul className="divide-y divide-slate-100">
        {items.map((m) => (
          <li key={m.id} className="flex items-start justify-between gap-3 py-2 text-sm">
            <div className="min-w-0">
              <p className="font-medium">
                {MOVEMENT_LABEL[m.movement_type]}
                {!productId && <span className="font-normal text-slate-600"> · {m.product_name}</span>}
              </p>
              <p className="text-xs text-slate-500">
                {dateTime(m.created_at)}
                {m.user_name && ` · ${m.user_name}`}
                {m.reference_type === 'sale' && m.reference_id && (
                  <>
                    {' · '}
                    <Link to={`/sales/${m.reference_id}`} className="whitespace-nowrap text-brand-700 underline">
                      voir la vente
                    </Link>
                  </>
                )}
              </p>
              {m.reason && <p className="text-xs text-slate-600 italic">{m.reason}</p>}
            </div>
            <div className="shrink-0 text-right tabular-nums">
              <p className={m.quantity < 0 ? 'font-semibold text-red-700' : 'font-semibold text-emerald-700'}>
                {m.quantity > 0 ? '+' : '−'}
                {formatInt(Math.abs(m.quantity))} {m.packaging_name}
              </p>
              {manager && <p className="text-xs text-slate-500">{formatMoney(m.value_delta)}</p>}
            </div>
          </li>
        ))}
      </ul>
      {q.hasNextPage && (
        <Button variant="secondary" className="mt-2 w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </>
  )
}
