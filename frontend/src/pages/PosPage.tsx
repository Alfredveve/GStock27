import { ShoppingCart } from 'lucide-react'
import { Card } from '../components/ui'

/** Point de vente : prochaine étape. */
export function PosPage() {
  return (
    <Card>
      <div className="flex flex-col items-center gap-2 py-10 text-center text-slate-500">
        <ShoppingCart className="size-8" aria-hidden />
        <p className="font-medium text-slate-700">Caisse</p>
        <p className="text-sm">Le point de vente arrive à la prochaine étape.</p>
      </div>
    </Card>
  )
}
