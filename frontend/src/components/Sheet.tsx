import { X } from 'lucide-react'
import { Dialog } from 'radix-ui'
import type { ReactNode } from 'react'
import { InSheet } from './sheetContext'

/**
 * Fenêtre modale : feuille en bas sur mobile, centrée sur grand écran.
 * Trois zones séparées par une ligne fine : en-tête (titre, fermer), corps, pied : les boutons
 * d'un formulaire enveloppés dans `FormActions` (components/ui) s'y affichent, collés en bas.
 */
export function Sheet({
  open,
  onOpenChange,
  title,
  busy,
  children,
}: {
  open: boolean
  onOpenChange: (o: boolean) => void
  title: string
  /** Empêche la fermeture pendant un envoi. */
  busy?: boolean
  children: ReactNode
}) {
  const block = (e: Event) => busy && e.preventDefault()
  return (
    <Dialog.Root open={open} onOpenChange={(o) => !busy && onOpenChange(o)}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-slate-900/40" />
        <Dialog.Content
          aria-describedby={undefined}
          onEscapeKeyDown={block}
          onPointerDownOutside={block}
          className="fixed inset-x-0 bottom-0 z-50 flex max-h-[92vh] flex-col rounded-t-2xl bg-white shadow-xl sm:inset-auto sm:top-1/2 sm:left-1/2 sm:w-[30rem] sm:-translate-x-1/2 sm:-translate-y-1/2 sm:rounded-2xl"
        >
          <div className="flex shrink-0 items-center justify-between gap-3 border-b border-slate-100 py-2 pr-2 pl-5">
            <Dialog.Title className="text-lg font-semibold">{title}</Dialog.Title>
            <Dialog.Close
              disabled={busy}
              className="grid size-10 place-items-center rounded-lg hover:bg-slate-100"
              aria-label="Fermer"
            >
              <X className="size-5" aria-hidden />
            </Dialog.Close>
          </div>
          <div className="min-h-0 flex-1 overflow-y-auto p-5 has-[[data-form-actions]]:pb-0">
            <InSheet.Provider value={true}>{children}</InSheet.Provider>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
