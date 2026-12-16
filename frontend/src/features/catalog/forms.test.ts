import { describe, expect, it } from 'vitest'
import type { Packaging, Product } from '../../api/types'
import {
  type NewProductForm,
  newProductPayload,
  packagingForm,
  packagingPatch,
  parsePrice,
  productForm,
  productPatch,
} from './forms'

const pack: Packaging = {
  id: 'k1',
  product_id: 'p1',
  name: 'casier',
  units_per_package: 24,
  is_base: false,
  barcode: null,
  price_retail: '14500',
  price_wholesale: '13800.50',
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
      packagingPatch(pack, { ...packagingForm(pack), priceRetail: '15 000', priceWholesale: '', barcode: ' 123 ', isSellable: false }),
    ).toEqual({
      ok: true,
      value: { price_retail: '15000', price_wholesale: null, barcode: '123', is_sellable: false },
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
    base: { name: 'bouteille', barcode: '', priceRetail: '650', priceWholesale: '' },
    packs: [{ name: 'casier', units: '24', barcode: '', priceRetail: '14 500', priceWholesale: '13800' }],
  }
  it('construit la charge utile', () => {
    expect(newProductPayload(base)).toEqual({
      ok: true,
      value: {
        sku: 'BRA-65', name: 'Bière 65cl', category_id: undefined, kind: 'product', is_alcoholic: true,
        base_unit: { name: 'bouteille', barcode: undefined, price_retail: '650', price_wholesale: undefined },
        packagings: [{ name: 'casier', units_per_package: 24, barcode: undefined, price_retail: '14500', price_wholesale: '13800' }],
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
