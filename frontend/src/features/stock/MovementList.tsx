import { Link } from 'react-router'
import { useStockMovements } from '../../api/queries'
import { ActivityList } from '../../components/ActivityList'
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
      <ActivityList
        label="Mouvements de stock"
        items={items.map((m) => ({
          key: String(m.id),
          title: (
            <>
              {MOVEMENT_LABEL[m.movement_type]}
              {!productId && <> · {m.product_name}</>}
            </>
          ),
          meta: (
            <>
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
            </>
          ),
          note: m.reason || undefined,
          amount: `${m.quantity > 0 ? '+' : '−'}${formatInt(Math.abs(m.quantity))} ${m.packaging_name}`,
          tone: m.quantity < 0 ? 'out' : 'in',
          aside: manager ? formatMoney(m.value_delta) : undefined,
        }))}
      />
      {q.hasNextPage && (
        <Button variant="secondary" className="mt-2 w-full" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
          Charger plus
        </Button>
      )}
    </>
  )
}
