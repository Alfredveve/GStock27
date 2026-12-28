import { formatMoney } from '../../lib/money'

export const CATEGORIES: { id: string; label: string }[] = [
  { id: '', label: 'Tout' },
  { id: 'sale', label: 'Ventes' },
  { id: 'quote', label: 'Devis' },
  { id: 'purchase_order', label: 'Commandes fournisseurs' },
  { id: 'invoice', label: 'Factures' },
  { id: 'credit_note', label: 'Avoirs' },
  { id: 'cash', label: 'Caisse' },
  { id: 'stock', label: 'Stock' },
  { id: 'inventory', label: 'Inventaires' },
  { id: 'purchase', label: 'Achats' },
  { id: 'supplier', label: 'Fournisseurs' },
  { id: 'customer', label: 'Clients' },
  { id: 'container', label: 'Emballages' },
  { id: 'product', label: 'Produits' },
  { id: 'packaging', label: 'Conditionnements' },
  { id: 'category', label: 'Catégories' },
  { id: 'treasury', label: 'Trésorerie' },
  { id: 'expense', label: 'Dépenses' },
  { id: 'commission', label: 'Commissions' },
  { id: 'accounting', label: 'Comptabilité' },
  { id: 'import', label: 'Reprise des données' },
  { id: 'settings', label: 'Réglages' },
  { id: 'user', label: 'Utilisateurs' },
  { id: 'depot', label: 'Dépôts' },
]

export const ACTION_LABEL: Record<string, string> = {
  'sale.create': 'Vente',
  'sale.cancel': 'Annulation de vente',
  'sale.return': 'Retour de vente',
  'sale.offline_sync': 'Vente hors ligne synchronisée',
  'sale.offline_rejected': 'Vente hors ligne refusée',
  'quote.create': 'Devis',
  'quote.convert': 'Devis transformé en vente',
  'quote.cancel': 'Annulation de devis',
  'purchase_order.create': 'Commande fournisseur',
  'purchase_order.close': 'Commande fournisseur soldée',
  'purchase_order.cancel': 'Annulation de commande fournisseur',
  'invoice.issue': 'Émission de facture',
  'credit_note.issue': "Émission d'avoir",
  'cash.in': 'Apport en caisse',
  'cash.out': 'Retrait de caisse',
  'cash.close': 'Clôture de caisse',
  'stock.adjust': 'Ajustement de stock',
  'stock.threshold': "Seuil d'alerte",
  'stock.transfer': 'Transfert',
  'inventory.validate': "Validation d'inventaire",
  'inventory.cancel': "Annulation d'inventaire",
  'purchase.create': 'Réception d’achat',
  'supplier.payment': 'Règlement fournisseur',
  'customer.credit': 'Plafond / activation client',
  'customer.code': 'Changement de code client',
  'supplier.code': 'Changement de code fournisseur',
  'customer.payment': 'Règlement client',
  'container.adjust': "Ajustement d'emballages",
  'container.operation': "Opération d'emballages",
  'container.deposit_price': 'Prix de consigne',
  'container.deposit_refund': 'Remboursement de consigne',
  'commission.rate': 'Taux de commission',
  'commission.payout': 'Versement de commission',
  'treasury.transfer': 'Versement coffre / banque',
  'treasury.adjust': 'Ajustement de trésorerie',
  'treasury.entry': 'Écriture de trésorerie',
  'treasury.opening': "Solde d'ouverture de trésorerie",
  'treasury.bank_entry': 'Opération bancaire',
  'treasury.account_create': 'Compte bancaire créé',
  'treasury.account_update': 'Compte de trésorerie modifié',
  'expense.create': 'Dépense',
  'expense.cancel': 'Dépense annulée',
  'product.create': 'Création de produit',
  'product.update': 'Modification de produit',
  'packaging.create': 'Création de conditionnement',
  'packaging.update': 'Modification de conditionnement',
  'packaging.price_change': 'Changement de prix',
  'category.create': 'Création de catégorie',
  'category.update': 'Modification de catégorie',
  'user.create': "Création d'utilisateur",
  'user.update': "Modification d'utilisateur",
  'user.role_change': 'Changement de rôle',
  'user.deactivate': "Désactivation d'utilisateur",
  'user.password_reset': 'Réinitialisation de mot de passe',
  'user.password_change': 'Changement de mot de passe',
  'user.bootstrap_admin': 'Création du premier Admin',
  'user.register': 'Inscription',
  'user.approve': 'Inscription validée',
  'user.reject': 'Inscription refusée',
  'user.password_reset_request': 'Demande de réinitialisation',
  'user.password_reset_dismiss': 'Demande de réinitialisation ignorée',
  'accounting.close': 'Clôture comptable',
  'accounting.account': 'Plan de comptes',
  'accounting.mapping': 'Affectation comptable',
  'settings.currency': 'Changement de devise',
  'import.products': 'Reprise du catalogue',
  'import.customers': 'Reprise des clients',
  'import.suppliers': 'Reprise des fournisseurs',
  'import.stock': 'Reprise du stock',
  'import.containers': 'Reprise des emballages',
  'depot.create': 'Création de dépôt',
  'depot.update': 'Modification de dépôt',
  'depot.deactivate': 'Désactivation de dépôt',
}

export const actionLabel = (a: string) => ACTION_LABEL[a] ?? a

/** Valeur lisible : texte brut, `—` si absente, JSON compact sinon. */
export function display(v: unknown): string {
  if (v === undefined || v === null || v === '') return '—'
  if (typeof v === 'string') return v
  if (typeof v === 'number' || typeof v === 'boolean') return String(v)
  return JSON.stringify(v)
}

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v)

export interface Change {
  key: string
  before?: string
  after?: string
  /** Avant/après tous deux objets, clé absente du nouvel état : valeur de contexte, inchangée. */
  context?: string
}

/**
 * Lignes avant/après par clé (ordre : clés de `old` puis nouvelles). Clés inchangées omises
 * quand les deux côtés existent ; valeurs non objets → une seule ligne `valeur`.
 */
export function changes(old: unknown, now: unknown): Change[] {
  if (!isObj(old) && !isObj(now)) {
    if (old == null && now == null) return []
    return [{ key: 'valeur', ...(old != null ? { before: display(old) } : {}), ...(now != null ? { after: display(now) } : {}) }]
  }
  const o = isObj(old) ? old : {}
  const n = isObj(now) ? now : {}
  const both = isObj(old) && isObj(now)
  const keys = [...new Set([...Object.keys(o), ...Object.keys(n)])]
  const changed: Change[] = []
  const context: Change[] = []
  for (const k of keys) {
    if (both && !(k in n)) context.push({ key: k, context: display(o[k]) })
    else if (!both || display(o[k]) !== display(n[k])) {
      changed.push({
        key: k,
        ...(isObj(old) ? { before: display(o[k]) } : {}),
        ...(isObj(now) ? { after: display(n[k]) } : {}),
      })
    }
  }
  // Modifications d'abord, puis le contexte (instantané de l'élément avant l'action).
  return [...changed, ...context]
}

/** Nature de l'élément audité, en clair. */
export const ENTITY_LABEL: Record<string, string> = {
  sale: 'Vente',
  offline_sale: 'Vente hors ligne',
  quote: 'Devis',
  invoice: 'Facture',
  credit_note: 'Avoir',
  purchase: 'Achat',
  purchase_order: 'Commande fournisseur',
  inventory: 'Inventaire',
  stock_item: 'Stock',
  stock_operation: 'Opération de stock',
  stock_transfer: 'Transfert',
  cash_session: 'Caisse',
  customer: 'Client',
  supplier: 'Fournisseur',
  container: 'Emballage',
  container_operation: "Opération d'emballages",
  expense: 'Dépense',
  treasury_account: 'Compte de trésorerie',
  treasury_transfer: 'Versement',
  commission_payout: 'Versement de commission',
  accounting: 'Comptabilité',
  accounting_period: 'Période comptable',
  data_import: 'Reprise des données',
  settings: 'Réglages',
  user: 'Utilisateur',
  depot: 'Dépôt',
  product: 'Produit',
  packaging: 'Conditionnement',
  category: 'Catégorie',
}

export const entityLabel = (t: string) => ENTITY_LABEL[t] ?? t

/** Lien vers l'élément audité quand un écran existe. */
export function entityLink(type: string, id: string | null): string | null {
  if (!id) return null
  const base: Record<string, string> = {
    sale: '/sales/',
    quote: '/quotes/',
    purchase: '/purchases/',
    inventory: '/inventories/',
    stock_transfer: '/transfers/',
    purchase_order: '/purchase-orders/',
    expense: '/expenses/',
    product: '/catalog/',
    cash_session: '/cash/',
    customer: '/customers/',
    supplier: '/suppliers/',
  }
  return base[type] ? base[type] + id : null
}

/** Libellés lisibles des champs enregistrés dans `old_values` / `new_values`. */
export const FIELD_LABEL: Record<string, string> = {
  expected_cash: 'Espèces attendues',
  counted_cash: 'Espèces comptées',
  difference: 'Écart',
  total: 'Total',
  amount: 'Montant',
  balance: 'Solde',
  paid_total: 'Total payé',
  change_due: 'Monnaie rendue',
  status: 'Statut',
  reason: 'Motif',
  name: 'Nom',
  code: 'Code',
  price: 'Prix',
}

/** Champs dont la valeur est un montant (affiché avec la devise). */
const MONEY_FIELDS = new Set(['expected_cash', 'counted_cash', 'difference', 'total', 'amount', 'balance', 'paid_total', 'change_due', 'price'])

export const fieldLabel = (key: string) => FIELD_LABEL[key] ?? key

/** Valeur lisible d'un champ : montant formaté avec la devise si le champ en est un. */
export function fieldValue(key: string, value: string | undefined): string | undefined {
  if (value === undefined || !MONEY_FIELDS.has(key)) return value
  return formatMoney(value)
}
