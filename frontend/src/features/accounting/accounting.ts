import type { AccountRole, JournalCode } from '../../api/types'

const pad = (n: number) => String(n).padStart(2, '0')

/** Mois civil local de `today` au format AAAA-MM. */
export function currentPeriod(today: Date): string {
  return `${today.getFullYear()}-${pad(today.getMonth() + 1)}`
}

/** Mois précédant `p` (AAAA-MM). */
export function previousPeriod(p: string): string {
  const [y, m] = p.split('-').map(Number)
  return m === 1 ? `${y - 1}-12` : `${y}-${pad(m - 1)}`
}

/** Corps de `PUT /accounting/mappings` : numéro vide → `null` (retour au compte par défaut). */
export function mappingPayload(role: AccountRole, keyId: string | null, account: string) {
  const n = account.trim()
  return { role, key_id: keyId, account_number: n === '' ? null : n }
}

/** Contrôle de saisie d'un compte du plan (mêmes règles que le serveur). */
export function accountError(number: string, label: string): string | null {
  if (!/^[0-9]{2,12}$/.test(number.trim())) return 'Numéro : chiffres uniquement (2 à 12)'
  if (label.trim() === '') return 'Intitulé requis'
  return null
}

/**
 * Seule période clôturable : la plus ancienne période ouverte, à condition qu'elle soit terminée
 * (antérieure au mois courant) ; le serveur refuse de toute façon un mois dont le précédent est ouvert.
 */
export function closablePeriod(periods: { period: string; status: string }[], today: Date): string | null {
  const open = periods.filter((p) => p.status === 'open').map((p) => p.period).sort()
  const oldest = open[0]
  return oldest !== undefined && oldest < currentPeriod(today) ? oldest : null
}

export const JOURNALS: { code: JournalCode; label: string }[] = [
  { code: 'VE', label: 'Ventes' },
  { code: 'AC', label: 'Achats' },
  { code: 'CA', label: 'Caisse' },
  { code: 'BQ', label: 'Banque' },
  { code: 'OD', label: 'Opérations diverses' },
]

export const ROLE_LABEL: Record<AccountRole, string> = {
  sales_goods: 'Ventes de marchandises',
  sales_services: 'Services vendus',
  purchases: 'Achats de marchandises',
  stock_variation: 'Variation des stocks',
  stock: 'Stock de marchandises',
  customers: 'Clients',
  suppliers: 'Fournisseurs',
  container_deposits: 'Consignes clients',
  mobile_money: 'Mobile money',
  card: 'Carte bancaire',
  bank_transfer: 'Virement bancaire',
  other_refunds: 'Remboursements hors caisse',
  cash_shortage: 'Manquants de caisse',
  commissions: 'Commissions vendeurs',
  suspense: "Compte d'attente",
  cash_register: 'Caisse du dépôt',
  treasury: 'Trésorerie',
  expense_category: 'Catégorie de dépense',
}

/** « octobre 2026 ». */
export function periodLabel(p: string): string {
  const [y, m] = p.split('-').map(Number)
  return new Date(y, m - 1, 1).toLocaleDateString('fr-FR', { month: 'long', year: 'numeric' })
}
