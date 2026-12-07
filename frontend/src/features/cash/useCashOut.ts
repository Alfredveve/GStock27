import { useCashSession } from '../../api/queries'
import { compareDecimal } from '../../lib/money'

/**
 * Sortie d'espèces depuis la caisse de l'opérateur : session ouverte et espèces suffisantes
 * requises (le serveur refuse sinon). `amount` = '0' ⇒ aucun contrôle.
 */
export function useCashOut(amount: string) {
  const session = useCashSession()
  const needed = compareDecimal(amount, '0') > 0
  const noSession = needed && session.data === null
  const short = needed && !!session.data && compareDecimal(session.data.current_cash, amount) < 0
  return { blocked: noSession || short, noSession, short, current: session.data?.current_cash ?? '0' }
}

export type CashOutCheck = ReturnType<typeof useCashOut>
