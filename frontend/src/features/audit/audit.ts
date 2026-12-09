export const CATEGORIES: { id: string; label: string }[] = [
  { id: '', label: 'Tout' },
  { id: 'sale', label: 'Ventes' },
  { id: 'quote', label: 'Devis' },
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
  { id: 'user', label: 'Utilisateurs' },
  { id: 'depot', label: 'Dépôts' },
]

export const ACTION_LABEL: Record<string, string> = {
  'sale.create': 'Vente',
  'sale.cancel': 'Annulation de vente',
  'sale.return': 'Retour de vente',
  'quote.cancel': 'Annulation de devis',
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
  'customer.payment': 'Règlement client',
  'container.adjust': "Ajustement d'emballages",
  'container.operation': "Opération d'emballages",
  'container.deposit_price': 'Prix de consigne',
  'container.deposit_refund': 'Remboursement de consigne',
  'commission.rate': 'Taux de commission',
  'commission.payout': 'Versement de commission',
  'treasury.transfer': 'Versement coffre / banque',
  'treasury.adjust': 'Ajustement de trésorerie',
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

/** Lien vers l'élément audité quand un écran existe. */
export function entityLink(type: string, id: string | null): string | null {
  if (!id) return null
  const base: Record<string, string> = {
    sale: '/sales/',
    quote: '/quotes/',
    purchase: '/purchases/',
    inventory: '/inventories/',
    stock_transfer: '/transfers/',
    cash_session: '/cash/',
    customer: '/customers/',
    supplier: '/suppliers/',
  }
  return base[type] ? base[type] + id : null
}
