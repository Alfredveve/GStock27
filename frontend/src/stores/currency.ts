import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type { Currency } from '../api/types'

/** Devise initiale du serveur (migration 0023) : affichée tant qu'aucune n'a été reçue. */
export const INITIAL_CURRENCY: Currency = {
  code: 'XOF',
  label: 'FCFA',
  decimals: 0,
  denominations: ['10000', '5000', '2000', '1000', '500', '250', '200', '100', '50', '25', '10', '5'],
}

interface CurrencyState extends Currency {
  setCurrency: (c: Currency) => void
}

/**
 * Devise de l'installation, gardée sur l'appareil (ticket et billetage hors ligne) ;
 * mise à jour par `GET /settings/currency` et par chaque instantané de caisse.
 */
export const useCurrency = create<CurrencyState>()(
  persist(
    (set) => ({
      ...INITIAL_CURRENCY,
      setCurrency: ({ code, label, decimals, denominations }) => set({ code, label, decimals, denominations }),
    }),
    { name: 'gstock27-currency' },
  ),
)
