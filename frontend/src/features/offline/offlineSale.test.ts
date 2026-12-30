import { describe, expect, it } from 'vitest'
import type { CreateSale, SyncSnapshot } from '../../api/types'
import type { CartLine } from '../pos/cart'
import { canSellOffline, newSaleKey, provisionalReceipt, toOfflineSale, unqueueableReason } from './offlineSale'
import { snapshotCustomers, snapshotProducts, snapshotStock } from './snapshot'

const line = (over: Partial<CartLine> = {}): CartLine => ({
  productId: 'prod',
  packagingId: 'bouteille',
  productName: 'Bière',
  packagingName: 'bouteille',
  unitsPerPackage: 1,
  prices: { retail: '650', wholesale: '600' },
  quantity: 2,
  discount: '0',
  ...over,
})

const payload: CreateSale = {
  idempotency_key: '0b7f9a3e-7c1d-4f7e-9f00-3a2b1c0d9e8f',
  price_type: 'wholesale',
  lines: [{ packaging_id: 'bouteille', quantity: 2 }],
  payments: [{ method: 'cash', amount: '1200' }],
  containers_returned: [],
}

describe('offline sale', () => {
  it('offline_sale_carries_unit_prices', () => {
    const sale = toOfflineSale(payload, [line()], 'wholesale')
    expect(sale.lines).toEqual([{ packaging_id: 'bouteille', quantity: 2, unit_price: '600' }])
    expect(sale.price_type).toBe('wholesale')
    expect('idempotency_key' in sale).toBe(false)
  })

  it('offline_sale_uses_cart_idempotency_key', () => {
    // La clé du panier sert d'operation_id : un UUID accepté par le serveur.
    expect(newSaleKey()).toMatch(/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/)
  })

  it('credit_blocks_offline', () => {
    expect(canSellOffline([{ method: 'cash', amount: '1' }])).toBe(true)
    expect(canSellOffline([{ method: 'cash', amount: '1' }, { method: 'credit', amount: '1' }])).toBe(false)
  })
})

const snap = {
  products: [
    {
      id: 'prod',
      sku: 'BRA',
      name: 'Bière',
      track_stock: true,
      packagings: [
        {
          id: 'bouteille',
          name: 'bouteille',
          units_per_package: 1,
          is_base: true,
          is_sellable: true,
          price_retail: '650',
          price_wholesale: null,
          containers: [],
        },
      ],
    },
    { id: 'eau', sku: 'EAU', name: 'Eau', track_stock: true, packagings: [] },
  ],
  stock: [{ product_id: 'prod', quantity_base: -6, min_quantity_base: null, balances: [] }],
  customers: [{ id: 'c1', code: 'C1', name: 'Awa', phone: '620', containers: [] }],
  containers: [],
} as unknown as SyncSnapshot

describe('snapshot mapping', () => {
  it('filters products by name or sku', () => {
    expect(snapshotProducts(snap, 'bra').map((p) => p.id)).toEqual(['prod'])
    expect(snapshotProducts(snap, '').map((p) => p.packagings[0]?.price_retail)).toEqual(['650', undefined])
  })

  it('stock map keeps negative quantities', () => {
    expect(snapshotStock(snap).get('prod')).toBe(-6)
  })

  it('customers searchable by phone, no balance', () => {
    const [c] = snapshotCustomers(snap, '620')
    expect(c).toMatchObject({ id: 'c1', balance: '0', credit_limit: '0' })
  })
})

describe('unqueueableReason', () => {
  it('credit_sale_on_network_error_explains_why', () => {
    expect(unqueueableReason([{ method: 'cash', amount: '1' }])).toBeNull()
    expect(unqueueableReason([{ method: 'credit', amount: '1' }])).toBe(
      'Connexion perdue : vente à crédit impossible hors ligne. Réessayez une fois le réseau revenu.',
    )
  })
})

describe('provisionalReceipt', () => {
  it('provisional_receipt_keeps_deposit_container_lines', () => {
    const r = provisionalReceipt({
      offlineRef: 'HL-C1-AB12-0001',
      sale: { price_type: 'retail', lines: [], payments: [{ method: 'cash', amount: '20000' }], containers_returned: [] },
      cart: [],
      sellerName: 'Caissier',
      customerName: null,
      total: '15600',
      discount: '0',
      deposit: '3600',
      createdAt: '2026-12-11T10:00:00Z',
      flows: [
        { containerId: 'k1', code: 'CAS', name: 'Casier', depositPrice: '3000', out: 1, returned: 0, deposit: '3000' },
        { containerId: 'k2', code: 'BTL', name: 'Bouteille', depositPrice: '50', out: 24, returned: 12, deposit: '600' },
      ],
    })
    expect(r.containers).toEqual([
      { container_id: 'k1', quantity_out: 1, quantity_returned: 0, deposit_amount: '3000' },
      { container_id: 'k2', quantity_out: 24, quantity_returned: 12, deposit_amount: '600' },
    ])
    expect(r.deposit_total).toBe('3600')
    expect(r.change_due).toBe('800')
  })
})
