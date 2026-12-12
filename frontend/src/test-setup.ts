import '@testing-library/jest-dom/vitest'
import 'fake-indexeddb/auto'
import { beforeEach } from 'vitest'
import { useCurrency } from './stores/currency'

// Devise de test à 4 décimales : les tests métier gardent la règle serveur (4 décimales) ;
// les règles propres à la devise sont testées explicitement (stores/currency, lib/money).
beforeEach(() => {
  useCurrency.setState({ code: 'TST', label: 'TST', decimals: 4, denominations: ['1'] })
})
