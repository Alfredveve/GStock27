import { describe, expect, it } from 'vitest'
import type { Packaging, Product } from '../../api/types'
import {
  type NewProductForm,
  grosPriceError,
  marginOf,
  newProductPayload,
  packReference,
  packagingForm,
  packagingPatch,
  parsePrice,
  presetPack,
  productForm,
  productPatch,
} from './forms'

describe('presetPack', () => {
  it('pré-remplit carton 12, casier 24 et pack 10, prix gros à saisir', () => {
    expect(presetPack('carton')).toEqual({ name: 'carton', units: '12', barcode: '', priceWholesale: '', purchasePrice: '' })
    expect(presetPack('casier')).toMatchObject({ name: 'casier', units: '24' })
    expect(presetPack('pack')).toMatchObject({ name: 'pack', units: '12' })
  })
})

const pack: Packaging = {
  id: 'k1',
  product_id: 'p1',
  name: 'casier',
  units_per_package: 24,
  is_base: false,
  barcode: null,
  price_retail: null,
  price_wholesale: '13800.50',
  purchase_price: null,
  is_sellable: true,
  is_purchasable: true,
  is_active: true,
}

describe('parsePrice', () => {
  it('vide = pas de prix, saisie FR normalisée, invalide refusée', () => {
    expect(parsePrice('  ')).toEqual({ ok: true, value: null })
    expect(parsePrice('1 500,5')).toEqual({ ok: true, value: '1500.5' })
    expect(parsePrice('-1').ok).toBe(false)
    expect(parsePrice('1.23456').ok).toBe(false)
  })
})

describe('packagingPatch', () => {
  it("n'envoie que les champs modifiés (égalité décimale exacte)", () => {
    expect(packagingPatch(pack, { ...packagingForm(pack), priceWholesale: '13800.5' })).toEqual({
      ok: true,
      value: {},
    })
    expect(
      packagingPatch(pack, { ...packagingForm(pack), priceWholesale: '', barcode: ' 123 ', isSellable: false }),
    ).toEqual({
      ok: true,
      value: { price_wholesale: null, barcode: '123', is_sellable: false },
    })
  })
  it("prix d'achat : seul le champ changé part, vide → null", () => {
    expect(packagingPatch(pack, { ...packagingForm(pack), purchasePrice: '9 600' })).toEqual({
      ok: true,
      value: { purchase_price: '9600' },
    })
    expect(packagingPatch({ ...pack, purchase_price: '9600' }, { ...packagingForm(pack), purchasePrice: '' })).toEqual({
      ok: true,
      value: { purchase_price: null },
    })
  })
  it('refuse un prix invalide ou un nom vide', () => {
    const r = packagingPatch(pack, { ...packagingForm(pack), name: ' ', priceRetail: 'abc' })
    expect(r.ok === false && Object.keys(r.errors).sort()).toEqual(['name', 'priceRetail'])
  })
})

describe('productPatch', () => {
  const p: Product = {
    id: 'p1', sku: 'BRA', name: 'Bière', category_id: 'c1', kind: 'service',
    is_alcoholic: true, track_stock: false, is_active: true, margin_threshold: null, packagings: [],
  }
  it('catégorie vidée → null ; suivi de stock ignoré pour un service', () => {
    expect(productPatch(p, { ...productForm(p), categoryId: '', trackStock: true })).toEqual({
      ok: true,
      value: { category_id: null },
    })
  })
})

describe('newProductPayload', () => {
  const base: NewProductForm = {
    sku: ' BRA-65 ', name: 'Bière 65cl', categoryId: '', kind: 'product', isAlcoholic: true,
    base: { name: 'bouteille', barcode: '', priceRetail: '650', purchasePrice: '400' },
    packs: [{ name: 'casier', units: '24', barcode: '', priceWholesale: '13800', purchasePrice: '' }],
  }
  it('construit la charge utile', () => {
    expect(newProductPayload(base)).toEqual({
      ok: true,
      value: {
        sku: 'BRA-65', name: 'Bière 65cl', category_id: undefined, kind: 'product', is_alcoholic: true,
        base_unit: { name: 'bouteille', barcode: undefined, price_retail: '650', purchase_price: '400' },
        packagings: [{ name: 'casier', units_per_package: 24, barcode: undefined, price_wholesale: '13800', purchase_price: undefined }],
      },
    })
  })
  it('facteur entier ≥ 2 et noms uniques', () => {
    const r = newProductPayload({
      ...base,
      packs: [
        { ...base.packs[0], units: '1' },
        { ...base.packs[0], name: 'Bouteille', units: '2.5' },
      ],
    })
    expect(r.ok === false && r.errors).toEqual({
      'packs.0.units': 'Entier ≥ 2',
      'packs.1.name': 'Nom déjà utilisé',
      'packs.1.units': 'Entier ≥ 2',
    })
  })
})

describe('seuil de marge du produit', () => {
  const p: Product = {
    id: 'p1', sku: 'BRA', name: 'Bière', category_id: null, kind: 'product',
    is_alcoholic: false, track_stock: true, is_active: true, margin_threshold: null, packagings: [],
  }
  it('vide → aucun changement ; valeur → patch ; vidée après définition → null', () => {
    expect(productPatch(p, productForm(p))).toEqual({ ok: true, value: {} })
    expect(productPatch(p, { ...productForm(p), marginThreshold: '12.5' })).toEqual({
      ok: true,
      value: { margin_threshold: '12.5' },
    })
    const set = { ...p, margin_threshold: '8' }
    expect(productPatch(set, { ...productForm(set), marginThreshold: '' })).toEqual({
      ok: true,
      value: { margin_threshold: null },
    })
  })
  it('refuse hors 0–100 % et plus de 4 décimales', () => {
    for (const bad of ['101', '-1', '1.23456', 'abc']) {
      const r = productPatch(p, { ...productForm(p), marginThreshold: bad })
      expect(r.ok).toBe(false)
    }
  })
})

describe('prix gros (règles GestionSTOCK_VEVE)', () => {
  it('référence du colis = prix unitaire × unités, vide ou invalide → aucune', () => {
    expect(packReference('400', '12')).toBe('4800')
    expect(packReference('', '12')).toBeNull()
    expect(packReference('400', '1')).toBeNull()
    expect(packReference('400', '2.5')).toBeNull()
  })
  it('colis inférieur à l’unité refusé, avec la référence ; cohérent ou incomplet accepté', () => {
    expect(grosPriceError('300', '400', '12')).toContain('400 × 12 = 4800')
    expect(grosPriceError('400', '400', '12')).toBeNull()
    expect(grosPriceError('', '400', '12')).toBeNull()
    expect(grosPriceError('300', '', '12')).toBeNull()
  })
  it('marge exacte (vente − achat), absente si un montant manque', () => {
    expect(marginOf('650', '400')).toBe('250')
    expect(marginOf('1 500,5', '1 000')).toBe('500.5')
    expect(marginOf('', '400')).toBeNull()
  })
})
