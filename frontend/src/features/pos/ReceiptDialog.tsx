import { CheckCircle2, Printer } from 'lucide-react'
import { Dialog } from 'radix-ui'
import type { SaleResponse } from '../../api/types'
import { Button } from '../../components/ui'
import { formatMoney } from '../../lib/money'
import { isProvisional } from '../offline/offlineSale'
import { Receipt } from './Receipt'
import { isZero } from './totals'

/** Reçu : après encaissement (`new`) ou réimpression depuis la fiche vente (`duplicate`). */
export function ReceiptDialog({
  sale,
  onClose,
  mode = 'new',
}: {
  sale: SaleResponse | null
  onClose: () => void
  mode?: 'new' | 'duplicate'
}) {
  const fresh = mode === 'new'
  return (
    <Dialog.Root open={sale !== null} onOpenChange={(o) => !o && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay data-print-hide className="fixed inset-0 z-40 bg-brand-950/50" />
        <Dialog.Content
          data-receipt-dialog
          className="fixed top-1/2 left-1/2 z-50 flex max-h-[92dvh] w-[min(24rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 flex-col overflow-hidden rounded-2xl bg-slate-100 shadow-2xl"
        >
          {sale && (
            <>
              {fresh ? (
                <div data-print-hide className="flex items-center gap-3 bg-emerald-600 px-5 py-4 text-white">
                  <CheckCircle2 className="size-8 shrink-0" aria-hidden />
                  <div className="min-w-0">
                    <Dialog.Title className="text-base font-bold">
                      {isProvisional(sale) ? 'Vente enregistrée hors ligne' : 'Vente enregistrée'}
                    </Dialog.Title>
                    <Dialog.Description className="text-sm text-emerald-50">
                      {isZero(sale.change_due)
                        ? `${sale.number}, total ${formatMoney(sale.total)}`
                        : `Monnaie à rendre : ${formatMoney(sale.change_due)}`}
                    </Dialog.Description>
                  </div>
                </div>
              ) : (
                <div data-print-hide className="border-b border-slate-200 bg-white px-5 py-4">
                  <Dialog.Title className="text-base font-bold">Duplicata du reçu</Dialog.Title>
                  <Dialog.Description className="text-sm text-slate-500">
                    Copie du reçu de la vente {sale.number}, telle qu'encaissée.
                  </Dialog.Description>
                </div>
              )}
              {fresh && ((sale.loss_overrides?.length ?? 0) > 0 || (sale.margin_warnings?.length ?? 0) > 0) && (
                <div data-print-hide className="space-y-1 bg-amber-50 px-5 py-3 text-sm text-amber-900">
                  {(sale.loss_overrides?.length ?? 0) > 0 && (
                    <p>Vente à perte autorisée par un Admin : {sale.loss_overrides?.map((w) => w.name).join(', ')}.</p>
                  )}
                  {(sale.margin_warnings?.length ?? 0) > 0 && (
                    <p>Sous le seuil de marge : {sale.margin_warnings?.map((w) => w.name).join(', ')}.</p>
                  )}
                </div>
              )}
              <div className="overflow-y-auto p-4">
                <div className="rounded-lg shadow-sm ring-1 ring-slate-200">
                  <Receipt sale={sale} duplicate={!fresh} />
                </div>
              </div>
              <div data-print-hide className="grid grid-cols-[auto_1fr] gap-2 border-t border-slate-200 bg-white p-4">
                <Button variant="secondary" onClick={() => window.print()} className="min-h-12">
                  <Printer className="size-4" aria-hidden />
                  Imprimer
                </Button>
                <Button autoFocus onClick={onClose} className="min-h-12">
                  {fresh ? 'Nouvelle vente' : 'Fermer'}
                </Button>
              </div>
            </>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
