import { ShoppingCart } from 'lucide-react'
import { Dialog } from 'radix-ui'
import { useEffect, useState } from 'react'
import type { SaleResponse } from '../api/types'
import { useCart } from '../features/pos/cart'
import { CartPanel } from '../features/pos/CartPanel'
import { CheckoutDialog } from '../features/pos/CheckoutDialog'
import { PriceTypeSwitch } from '../features/pos/PriceTypeSwitch'
import { ProductGrid } from '../features/pos/ProductGrid'
import { ReceiptDialog } from '../features/pos/ReceiptDialog'
import { SessionGate } from '../features/pos/SessionGate'
import { useCartRepricing } from '../features/offline/posData'
import { useCartSummary } from '../features/pos/useCartSummary'
import { formatMoney } from '../lib/money'
import { useMediaQuery } from '../lib/useMediaQuery'
import { useAuth } from '../stores/auth'

export function PosPage() {
  const depotId = useAuth((s) => s.depotId)
  const ensureDepot = useCart((s) => s.ensureDepot)
  const clear = useCart((s) => s.clear)
  const sum = useCartSummary()
  useCartRepricing()
  const desktop = useMediaQuery('(min-width: 1024px)')
  const [cartOpen, setCartOpen] = useState(false)
  const [checkout, setCheckout] = useState(false)
  const [receipt, setReceipt] = useState<SaleResponse | null>(null)

  // Le panier appartient à un dépôt : changer de dépôt le vide.
  useEffect(() => {
    if (depotId) ensureDepot(depotId)
  }, [depotId, ensureDepot])

  const startCheckout = () => {
    setCartOpen(false)
    setCheckout(true)
  }

  return (
    <SessionGate>
      <div className="lg:grid lg:grid-cols-[1fr_24rem] lg:gap-4">
        <div className="min-w-0">
          {/* Téléphone : le mode de prix reste visible avant tout article (le panier est masqué tant qu'il est vide). */}
          {!desktop && <PriceTypeSwitch className="mb-3" />}
          <ProductGrid />
        </div>
        {desktop && (
          <aside className="sticky top-0 h-[calc(100dvh-3.5rem)] rounded-xl border border-slate-200 bg-white p-3">
            <CartPanel onCheckout={startCheckout} />
          </aside>
        )}
      </div>

      {/* Mobile : panier en feuille, accessible depuis une barre fixe au-dessus de la navigation. */}
      {!desktop && (
      <Dialog.Root open={cartOpen} onOpenChange={setCartOpen}>
        <Dialog.Trigger
          disabled={sum.itemCount === 0}
          className="fixed inset-x-3 bottom-16 z-30 flex min-h-12 items-center justify-between rounded-xl bg-brand-600 px-4 text-white shadow-lg disabled:hidden"
        >
          <span className="flex items-center gap-2">
            <ShoppingCart className="size-5" aria-hidden />
            {sum.itemCount} article(s)
          </span>
          <span className="font-semibold tabular-nums">
            {sum.due === null ? '—' : formatMoney(sum.due)}
          </span>
        </Dialog.Trigger>
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 z-40 bg-slate-900/40" />
          <Dialog.Content className="fixed inset-x-0 bottom-0 z-50 h-[88vh] rounded-t-2xl bg-slate-50 p-3 shadow-xl">
            <Dialog.Title className="sr-only">Panier</Dialog.Title>
            <Dialog.Description className="sr-only">Articles, client, emballages et total</Dialog.Description>
            <CartPanel onCheckout={startCheckout} />
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
      )}

      <CheckoutDialog
        open={checkout}
        onOpenChange={setCheckout}
        onDone={(s) => {
          setCheckout(false)
          clear()
          setReceipt(s)
        }}
      />
      <ReceiptDialog sale={receipt} onClose={() => setReceipt(null)} />
    </SessionGate>
  )
}
