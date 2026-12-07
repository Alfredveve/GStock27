import { X } from 'lucide-react'
import { Dialog } from 'radix-ui'
import type { ReactNode } from 'react'

/** Fenêtre modale : feuille en bas sur mobile, centrée sur grand écran. */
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
          className="fixed inset-x-0 bottom-0 z-50 max-h-[92vh] overflow-y-auto rounded-t-2xl bg-white p-4 shadow-xl sm:inset-auto sm:top-1/2 sm:left-1/2 sm:w-[30rem] sm:-translate-x-1/2 sm:-translate-y-1/2 sm:rounded-2xl"
        >
          <div className="mb-4 flex items-center justify-between">
            <Dialog.Title className="text-lg font-semibold">{title}</Dialog.Title>
            <Dialog.Close
              disabled={busy}
              className="grid size-10 place-items-center rounded-lg hover:bg-slate-100"
              aria-label="Fermer"
            >
              <X className="size-5" aria-hidden />
            </Dialog.Close>
          </div>
          {children}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
