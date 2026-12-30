import { describe, expect, it } from 'vitest'
import { actionLabel, changes, display, entityLabel, entityLink } from './audit'

describe('audit', () => {
  it('libellés et affichage', () => {
    expect(actionLabel('sale.cancel')).toBe('Annulation de vente')
    expect(actionLabel('x.y')).toBe('x.y')
    // Actions écrites par le backend pour les retours, factures, avoirs et devis.
    expect(['sale.return', 'invoice.issue', 'credit_note.issue', 'quote.cancel'].map(actionLabel)).toEqual([
      'Retour de vente',
      'Émission de facture',
      "Émission d'avoir",
      'Annulation de devis',
    ])
    expect(entityLink('quote', 'q1')).toBe('/quotes/q1')
    expect(entityLink('invoice', 'i1')).toBeNull()
    expect(entityLink('purchase_order', 'p1')).toBe('/purchase-orders/p1')
    expect([actionLabel('purchase_order.cancel'), actionLabel('settings.currency')]).toEqual([
      'Annulation de commande fournisseur',
      'Changement de devise',
    ])
    expect([entityLabel('stock_operation'), entityLabel('inconnu')]).toEqual(['Opération de stock', 'inconnu'])
    expect([display(null), display('a'), display(2), display(false), display({ a: 1 })]).toEqual(['—', 'a', '2', 'false', '{"a":1}'])
  })
  it('avant/après : clés modifiées seulement', () => {
    expect(changes({ price: '1500', name: 'Casier' }, { price: '2000', name: 'Casier', active: true })).toEqual([
      { key: 'price', before: '1500', after: '2000' },
      { key: 'active', before: '—', after: 'true' },
    ])
    // Instantané complet avant, seuls les champs modifiés après : le reste est du contexte.
    expect(changes({ status: 'completed', total: '5600' }, { status: 'cancelled' })).toEqual([
      { key: 'status', before: 'completed', after: 'cancelled' },
      { key: 'total', context: '5600' },
    ])
  })
  it('création, suppression, scalaires, vide', () => {
    expect(changes(null, { code: 'D2' })).toEqual([{ key: 'code', after: 'D2' }])
    expect(changes({ code: 'D2' }, undefined)).toEqual([{ key: 'code', before: 'D2' }])
    expect(changes('open', 'closed')).toEqual([{ key: 'valeur', before: 'open', after: 'closed' }])
    expect(changes(null, null)).toEqual([])
  })
})
