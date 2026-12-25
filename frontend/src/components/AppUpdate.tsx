import { useRegisterSW } from 'virtual:pwa-register/react'
import { Button } from './ui'

/**
 * Application installable : propose la nouvelle version (jamais de rechargement imposé en
 * pleine vente) et signale qu'un accès non sécurisé (HTTP hors localhost) prive du hors ligne.
 */
const UPDATE_CHECK_MS = 30 * 60 * 1000

/**
 * Sans cette vérification, un onglet laissé ouvert (caisse) ne voit jamais la nouvelle version :
 * le navigateur ne cherche de mise à jour qu'au chargement. On la cherche toutes les 30 min et
 * au retour sur l'onglet. `registration` n'est présent qu'une fois le service worker enregistré.
 */
let updateCheckInstalled = false

export function AppUpdate() {
  const {
    needRefresh: [needRefresh, setNeedRefresh],
    updateServiceWorker,
  } = useRegisterSW({
    onRegisteredSW(_swUrl, registration) {
      if (!registration || updateCheckInstalled) return
      updateCheckInstalled = true
      const check = () => {
        if (navigator.onLine) void registration.update()
      }
      window.setInterval(check, UPDATE_CHECK_MS)
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') check()
      })
    },
  })
  const insecure = typeof window !== 'undefined' && !window.isSecureContext
  if (!needRefresh && !insecure) return null
  return (
    <div className="fixed right-3 bottom-20 z-50 max-w-sm space-y-2 md:bottom-4 print:hidden">
      {insecure && (
        <p role="status" className="rounded-lg bg-amber-100 px-3 py-2 text-sm text-amber-900 shadow">
          Mode hors ligne indisponible (HTTPS requis).
        </p>
      )}
      {needRefresh && (
        <div role="alert" className="rounded-lg bg-white p-3 text-sm shadow-lg ring-1 ring-slate-200">
          <p className="font-medium">Nouvelle version disponible.</p>
          <p className="text-slate-500">Les ventes en attente sont conservées.</p>
          <div className="mt-2 flex gap-2">
            <Button onClick={() => void updateServiceWorker(true)}>Mettre à jour</Button>
            <Button variant="ghost" onClick={() => setNeedRefresh(false)}>
              Plus tard
            </Button>
          </div>
        </div>
      )}
    </div>
  )
}
