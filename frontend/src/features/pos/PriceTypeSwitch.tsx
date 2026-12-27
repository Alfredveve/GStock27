import clsx from 'clsx'
import { priceTypeOf, useCart } from './cart'

/**
 * Type de prix de la vente : Détail / Gros / Mixte. Visible hors du panier (téléphone : au-dessus
 * de la grille, le panier est une feuille masquée tant qu'il est vide). Même store que le panier.
 * Impossible de changer de type si une ligne n'a pas de prix dans le type demandé, ou si un devis est chargé.
 */
export function PriceTypeSwitch({ className }: { className?: string }) {
  const lines = useCart((s) => s.lines)
  const quote = useCart((s) => s.quote)
  const priceType = useCart((s) => s.priceType)
  const setPriceType = useCart((s) => s.setPriceType)
  const frozen = quote !== null

  return (
    <div role="group" aria-label="Type de prix" className={clsx('inline-flex rounded-lg border border-slate-300 bg-white p-0.5', className)}>
      {(['retail', 'wholesale', 'mixed'] as const).map((t) => {
        // Impossible de passer à ce type si une ligne n'a pas de prix dans ce type.
        const blocked = priceType !== t && lines.some((l) => l.prices[priceTypeOf(l.unitsPerPackage, t)] === null)
        return (
          <button
            key={t}
            type="button"
            aria-pressed={priceType === t}
            disabled={frozen || blocked}
            title={blocked ? 'Le panier contient un produit sans ce prix : videz le panier pour changer' : undefined}
            onClick={() => setPriceType(t)}
            className={clsx(
              'min-h-9 rounded-md px-3 text-sm',
              priceType === t ? 'bg-brand-600 text-white' : 'text-slate-600',
            )}
          >
            {t === 'retail' ? 'Détail' : t === 'wholesale' ? 'Gros' : 'Mixte'}
          </button>
        )
      })}
    </div>
  )
}
