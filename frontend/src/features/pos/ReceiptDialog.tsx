import { CheckCircle2 } from 'lucide-react'
import { Dialog } from 'radix-ui'
import type { SaleResponse } from '../../api/types'
import { Button } from '../../components/ui'
import { formatMoney } from '../../lib/money'
import { isZero } from './totals'

const METHOD_LABEL: Record<string, string> = {
  cash: 'Espèces',
  mobile_money: 'Mobile money',
  card: 'Carte',
  bank_transfer: 'Virement',
  credit: 'Crédit client',
}

export function ReceiptDialog({ sale, onClose }: { sale: SaleResponse | null; onClose: () => void }) {
  return (
    <Dialog.Root open={sale !== null} onOpenChange={(o) => !o && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-slate-900/40" />
        <Dialog.Content className="fixed top-1/2 left-1/2 z-50 w-[min(24rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 rounded-2xl bg-white p-6 text-center shadow-xl">
          {sale && (
            <>
              <CheckCircle2 className="mx-auto size-12 text-emerald-600" aria-hidden />
              <Dialog.Title className="mt-2 text-lg font-semibold">Vente enregistrée</Dialog.Title>
              <Dialog.Description className="text-sm text-slate-500">{sale.number}</Dialog.Description>
              <dl className="mt-4 space-y-1 text-left text-sm">
                {!isZero(sale.discount_total) && (
                  <>
                    <div className="flex justify-between text-slate-500">
                      <dt>Sous-total</dt>
                      <dd className="tabular-nums">{formatMoney(sale.subtotal)}</dd>
                    </div>
                    <div className="flex justify-between text-slate-500">
                      <dt>Remises</dt>
                      <dd className="tabular-nums">−{formatMoney(sale.discount_total)}</dd>
                    </div>
                  </>
                )}
                <div className="flex justify-between">
                  <dt>Total</dt>
                  <dd className="tabular-nums">{formatMoney(sale.total)}</dd>
                </div>
                {!isZero(sale.deposit_total) && (
                  <div className="flex justify-between">
                    <dt>Consigne</dt>
                    <dd className="tabular-nums">{formatMoney(sale.deposit_total)}</dd>
                  </div>
                )}
                {sale.payments.map((p) => (
                  <div key={p.method} className="flex justify-between text-slate-500">
                    <dt>{METHOD_LABEL[p.method] ?? p.method}</dt>
                    <dd className="tabular-nums">{formatMoney(p.amount)}</dd>
                  </div>
                ))}
                <div className="flex justify-between border-t border-slate-100 pt-1">
                  <dt>Payé</dt>
                  <dd className="tabular-nums">{formatMoney(sale.paid_total)}</dd>
                </div>
                {!isZero(sale.change_due) && (
                  <div className="flex justify-between text-lg font-semibold">
                    <dt>Monnaie</dt>
                    <dd className="tabular-nums">{formatMoney(sale.change_due)}</dd>
                  </div>
                )}
              </dl>
              <Button autoFocus onClick={onClose} className="mt-6 min-h-12 w-full">
                Nouvelle vente
              </Button>
            </>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
