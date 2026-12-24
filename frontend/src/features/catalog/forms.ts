import type { Packaging, Product } from '../../api/types'
import type { ProductInput } from '../../api/queries'
import { compareDecimal, mulDecimalInt, parseAmountInput, subtractDecimal } from '../../lib/money'

/** Prix optionnel saisi : vide → `null` (non vendu à ce tarif), sinon décimal normalisé. */
export type Price = { ok: true; value: string | null } | { ok: false }

export function parsePrice(input: string): Price {
  if (input.trim() === '') return { ok: true, value: null }
  const v = parseAmountInput(input)
  return v === null ? { ok: false } : { ok: true, value: v }
}

const samePrice = (a: string | null, b: string | null) =>
  a === null || b === null ? a === b : compareDecimal(a, b) === 0

export interface PackagingForm {
  name: string
  barcode: string
  priceRetail: string
  priceWholesale: string
  purchasePrice: string
  isSellable: boolean
  isPurchasable: boolean
  isActive: boolean
}

export const packagingForm = (p: Packaging): PackagingForm => ({
  name: p.name,
  barcode: p.barcode ?? '',
  priceRetail: p.price_retail ?? '',
  priceWholesale: p.price_wholesale ?? '',
  purchasePrice: p.purchase_price ?? '',
  isSellable: p.is_sellable,
  isPurchasable: p.is_purchasable,
  isActive: p.is_active,
})

export type FormResult<T> = { ok: true; value: T } | { ok: false; errors: Record<string, string> }

const PRICE_ERROR = 'Montant invalide (≥ 0, 4 décimales max)'

/** Champs modifiés uniquement ; `null` efface un prix ou un code-barres. */
export function packagingPatch(orig: Packaging, f: PackagingForm): FormResult<Record<string, unknown>> {
  const errors: Record<string, string> = {}
  const retail = parsePrice(f.priceRetail)
  const wholesale = parsePrice(f.priceWholesale)
  const purchase = parsePrice(f.purchasePrice)
  if (!retail.ok) errors.priceRetail = PRICE_ERROR
  if (!wholesale.ok) errors.priceWholesale = PRICE_ERROR
  if (!purchase.ok) errors.purchasePrice = PRICE_ERROR
  if (f.name.trim() === '') errors.name = 'Nom requis'
  if (!retail.ok || !wholesale.ok || !purchase.ok || errors.name) return { ok: false, errors }

  const patch: Record<string, unknown> = {}
  if (f.name.trim() !== orig.name) patch.name = f.name.trim()
  const barcode = f.barcode.trim() || null
  if (barcode !== orig.barcode) patch.barcode = barcode
  if (!samePrice(retail.value, orig.price_retail)) patch.price_retail = retail.value
  if (!samePrice(wholesale.value, orig.price_wholesale)) patch.price_wholesale = wholesale.value
  if (!samePrice(purchase.value, orig.purchase_price)) patch.purchase_price = purchase.value
  if (f.isSellable !== orig.is_sellable) patch.is_sellable = f.isSellable
  if (f.isPurchasable !== orig.is_purchasable) patch.is_purchasable = f.isPurchasable
  if (f.isActive !== orig.is_active) patch.is_active = f.isActive
  return { ok: true, value: patch }
}

export interface ProductForm {
  sku: string
  name: string
  categoryId: string
  isAlcoholic: boolean
  trackStock: boolean
  isActive: boolean
  /** Seuil de marge du produit (%), vide = seuil global (Admin). */
  marginThreshold: string
}

/** Pourcentage 0 à 100 avec 4 décimales au plus (vide accepté par le formulaire). */
export const MARGIN_PERCENT = /^(100(\.0{1,4})?|\d{1,2}(\.\d{1,4})?)$/

export const productForm = (p: Product): ProductForm => ({
  sku: p.sku,
  name: p.name,
  categoryId: p.category_id ?? '',
  isAlcoholic: p.is_alcoholic,
  trackStock: p.track_stock,
  isActive: p.is_active,
  marginThreshold: p.margin_threshold ?? '',
})

export function productPatch(orig: Product, f: ProductForm): FormResult<Record<string, unknown>> {
  const errors: Record<string, string> = {}
  if (f.sku.trim() === '') errors.sku = 'SKU requis'
  if (f.name.trim() === '') errors.name = 'Nom requis'
  if (Object.keys(errors).length) return { ok: false, errors }
  const patch: Record<string, unknown> = {}
  if (f.sku.trim() !== orig.sku) patch.sku = f.sku.trim()
  if (f.name.trim() !== orig.name) patch.name = f.name.trim()
  if ((f.categoryId || null) !== orig.category_id) patch.category_id = f.categoryId || null
  if (f.isAlcoholic !== orig.is_alcoholic) patch.is_alcoholic = f.isAlcoholic
  if (orig.kind === 'product' && f.trackStock !== orig.track_stock) patch.track_stock = f.trackStock
  if (f.isActive !== orig.is_active) patch.is_active = f.isActive
  const threshold = f.marginThreshold.trim()
  if (threshold !== '' && !MARGIN_PERCENT.test(threshold)) {
    return { ok: false, errors: { marginThreshold: '0 à 100 %, 4 décimales maximum' } }
  }
  if (threshold !== (orig.margin_threshold ?? '')) patch.margin_threshold = threshold === '' ? null : threshold
  return { ok: true, value: patch }
}

/** Règle de prix : prix détail sur l'unité de base, prix gros sur carton/casier/pack. */
export interface PackRow {
  name: string
  units: string
  barcode: string
  priceWholesale: string
  purchasePrice: string
}

/** Conditionnements gros standards (alignés sur GestionSTOCK_VEVE) : le facteur est fixé par le type. */
export const PACKAGING_PRESETS = [
  { key: 'carton', name: 'carton', label: 'Carton (12 bouteilles)', units: '12' },
  { key: 'casier', name: 'casier', label: 'Casier (24 bouteilles)', units: '24' },
  { key: 'pack', name: 'pack', label: 'Pack (12 canettes)', units: '12' },
] as const

/** Référence d'un colis : prix d'une unité × unités. `null` si un montant manque ou est invalide. */
export function packReference(unitPrice: string, units: string): string | null {
  const n = Number(units.trim())
  if (unitPrice.trim() === '' || !/^\d+$/.test(units.trim()) || n < 2) return null
  const u = parseAmountInput(unitPrice)
  return u === null ? null : mulDecimalInt(u, n)
}

/**
 * Un colis ne peut pas coûter (ou se vendre) moins qu'une unité du même type. Message avec la
 * référence « prix unitaire × unités » ; `null` si cohérent ou si la saisie est incomplète.
 */
export function grosPriceError(gros: string, unit: string, units: string): string | null {
  if (gros.trim() === '' || unit.trim() === '') return null
  const g = parseAmountInput(gros)
  const u = parseAmountInput(unit)
  const ref = packReference(unit, units)
  if (g === null || u === null || ref === null) return null
  if (compareDecimal(g, u) < 0) {
    return `Prix d'un colis de ${units.trim()} unités : il ne peut pas être inférieur au prix d'une unité (référence ${u} × ${units.trim()} = ${ref}).`
  }
  return null
}

/** Marge par unité ou par colis (vente − achat), exacte ; `null` si un montant manque ou est invalide. */
export function marginOf(sale: string, purchase: string): string | null {
  const s = parseAmountInput(sale)
  const p = parseAmountInput(purchase)
  return s === null || p === null ? null : subtractDecimal(s, p)
}

/** Ligne de conditionnement pré-remplie (nom, facteur) ; le prix gros reste à saisir. */
export const presetPack = (key: (typeof PACKAGING_PRESETS)[number]['key']): PackRow => {
  const p = PACKAGING_PRESETS.find((x) => x.key === key)
  return { name: p?.name ?? '', units: p?.units ?? '', barcode: '', priceWholesale: '', purchasePrice: '' }
}

export interface NewProductForm {
  sku: string
  name: string
  categoryId: string
  kind: 'product' | 'service'
  isAlcoholic: boolean
  base: { name: string; barcode: string; priceRetail: string; purchasePrice: string }
  packs: PackRow[]
}

/** Création : unité de base (facteur 1, prix détail) + conditionnements (facteur entier > 1, prix gros). */
export function newProductPayload(f: NewProductForm): FormResult<ProductInput> {
  const errors: Record<string, string> = {}
  if (f.sku.trim() === '') errors.sku = 'SKU requis'
  if (f.name.trim() === '') errors.name = 'Nom requis'
  if (f.base.name.trim() === '') errors['base.name'] = "Nom de l'unité requis"
  const price = (key: string, v: string) => {
    const p = parsePrice(v)
    if (!p.ok) errors[key] = PRICE_ERROR
    return p.ok && p.value !== null ? p.value : undefined
  }
  const base = {
    name: f.base.name.trim(),
    barcode: f.base.barcode.trim() || undefined,
    price_retail: price('base.priceRetail', f.base.priceRetail),
    purchase_price: price('base.purchasePrice', f.base.purchasePrice),
  }
  const names = new Set([base.name.toLowerCase()])
  const packagings = f.packs.map((r, i) => {
    const name = r.name.trim()
    if (name === '') errors[`packs.${i}.name`] = 'Nom requis'
    else if (names.has(name.toLowerCase())) errors[`packs.${i}.name`] = 'Nom déjà utilisé'
    names.add(name.toLowerCase())
    const units = Number(r.units)
    if (!/^\d+$/.test(r.units.trim()) || units < 2 || units > 100_000) {
      errors[`packs.${i}.units`] = 'Entier ≥ 2'
    }
    return {
      name,
      units_per_package: units,
      barcode: r.barcode.trim() || undefined,
      price_wholesale: price(`packs.${i}.priceWholesale`, r.priceWholesale),
      purchase_price: price(`packs.${i}.purchasePrice`, r.purchasePrice),
    }
  })
  if (Object.keys(errors).length) return { ok: false, errors }
  return {
    ok: true,
    value: {
      sku: f.sku.trim(),
      name: f.name.trim(),
      category_id: f.categoryId || undefined,
      kind: f.kind,
      is_alcoholic: f.isAlcoholic,
      base_unit: base,
      packagings: f.kind === 'service' ? [] : packagings,
    },
  }
}
