import { ArrowLeft, FileText } from 'lucide-react'
import { Dialog } from 'radix-ui'
import { useEffect, useState } from 'react'
import { Link } from 'react-router'
import { Sheet } from '../components/Sheet'
import { useCart } from '../features/pos/cart'
import { CartPanel } from '../features/pos/CartPanel'
import { ProductGrid } from '../features/pos/ProductGrid'
import { useCartSummary } from '../features/pos/useCartSummary'
import { CreateQuoteForm } from '../features/quotes/CreateQuoteForm'
import { formatMoney } from '../lib/money'
import { useMediaQuery } from '../lib/useMediaQuery'
import { useAuth } from '../stores/auth'

/** Nouveau devis : même sélection d'articles que la caisse, sans session de caisse. */
export function NewQuotePage() {
  const depotId = useAuth((s) => s.depotId)
  const ensureDepot = useCart((s) => s.ensureDepot)
  const sum = useCartSummary()
  const desktop = useMediaQuery('(min-width: 1024px)')
  const [cartOpen, setCartOpen] = useState(false)
  const [saving, setSaving] = useState(false)

  useEffect(() => {
    if (depotId) ensureDepot(depotId)
  }, [depotId, ensureDepot])

  const start = () => {
    setCartOpen(false)
    setSaving(true)
  }

  return (
    <div className="space-y-3">
      <Link to="/quotes" className="inline-flex items-center gap-1 text-sm text-slate-600 hover:text-brand-700">
        <ArrowLeft className="size-4" aria-hidden /> Devis
      </Link>
      <h1 className="text-2xl font-extrabold">Nouveau devis</h1>
      <div className="lg:grid lg:grid-cols-[1fr_24rem] lg:gap-4">
        <ProductGrid />
        {desktop && (
          <aside className="sticky top-0 h-[calc(100dvh-6.5rem)] rounded-xl border border-slate-200 bg-white p-3">
            <CartPanel mode="quote" onCheckout={start} />
          </aside>
        )}
      </div>
      {!desktop && (
        <Dialog.Root open={cartOpen} onOpenChange={setCartOpen}>
          <Dialog.Trigger
            disabled={sum.itemCount === 0}
            className="fixed inset-x-3 bottom-16 z-30 flex min-h-12 items-center justify-between rounded-xl bg-brand-600 px-4 text-white shadow-lg disabled:hidden"
          >
            <span className="flex items-center gap-2">
              <FileText className="size-5" aria-hidden />
              {sum.itemCount} article(s)
            </span>
            <span className="font-semibold tabular-nums">{sum.total === null ? '—' : formatMoney(sum.total)}</span>
          </Dialog.Trigger>
          <Dialog.Portal>
            <Dialog.Overlay className="fixed inset-0 z-40 bg-slate-900/40" />
            <Dialog.Content className="fixed inset-x-0 bottom-0 z-50 h-[88vh] rounded-t-2xl bg-slate-50 p-3 shadow-xl">
              <Dialog.Title className="sr-only">Devis</Dialog.Title>
              <Dialog.Description className="sr-only">Articles, client et total</Dialog.Description>
              <CartPanel mode="quote" onCheckout={start} />
            </Dialog.Content>
          </Dialog.Portal>
        </Dialog.Root>
      )}
      <Sheet open={saving} onOpenChange={setSaving} title="Enregistrer le devis">
        {saving && <CreateQuoteForm />}
      </Sheet>
    </div>
  )
}
