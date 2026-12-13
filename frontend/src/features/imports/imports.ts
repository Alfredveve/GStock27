import type { ImportKind, ImportReport } from '../../api/types'
import { formatMoney } from '../../lib/money'

export const XLSX_TYPE = 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'

export const IMPORT_KINDS: { kind: ImportKind; label: string; needsDepot: boolean; help: string }[] = [
  { kind: 'products', label: 'Catalogue (produits et conditionnements)', needsDepot: false, help: 'À importer en premier : le stock et les emballages s’y réfèrent par SKU.' },
  { kind: 'customers', label: 'Clients et soldes dus', needsDepot: true, help: 'Solde dû positif = le client vous doit, négatif = avoir.' },
  { kind: 'suppliers', label: 'Fournisseurs et soldes dus', needsDepot: true, help: 'Solde dû positif = vous devez au fournisseur.' },
  { kind: 'stock', label: 'Stock initial', needsDepot: true, help: 'Quantités et coût unitaire par conditionnement, dans le dépôt courant.' },
  { kind: 'containers', label: 'Emballages (vides et consignes détenues)', needsDepot: true, help: 'Vides au dépôt, détenus par les clients, dus aux fournisseurs.' },
]

export const kindLabel = (k: ImportKind) => IMPORT_KINDS.find((x) => x.kind === k)?.label ?? k

/** Type envoyé au serveur, d'après l'extension (le type du navigateur n'est pas fiable). */
export function contentTypeFor(file: File): string | null {
  const ext = /\.([^.]+)$/.exec(file.name)?.[1]?.toLowerCase()
  if (ext === 'xlsx') return XLSX_TYPE
  if (ext === 'csv') return 'text/csv'
  return null
}

/** Récapitulatif lisible d'un rapport (montants exacts, devise en suffixe). */
export function summaryLines(report: ImportReport, currencyLabel: string): string[] {
  const s = report.summary
  const out = [`${s.created} créé(s), ${s.updated} mis à jour`]
  if (s.customer_balance != null) out.push(`Soldes clients repris : ${formatMoney(s.customer_balance)} ${currencyLabel}`)
  if (s.supplier_balance != null) out.push(`Soldes fournisseurs repris : ${formatMoney(s.supplier_balance)} ${currencyLabel}`)
  if (s.stock_value != null) out.push(`Valeur du stock repris : ${formatMoney(s.stock_value)} ${currencyLabel}`)
  if (s.container_quantity != null) out.push(`Emballages repris : ${s.container_quantity}`)
  return out
}
