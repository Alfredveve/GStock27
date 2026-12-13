import { describe, expect, it } from 'vitest'
import type { ActivityMovement } from '../../api/types'
import { ago, groupActivity, productsText, unseen } from './activity'

let n = 0
function mv(p: Partial<ActivityMovement>): ActivityMovement {
  n += 1
  return {
    id: n,
    operation_id: 'op',
    product_id: 'p',
    packaging_id: 'k',
    movement_type: 'sale',
    quantity: -1,
    quantity_base: -1,
    value_delta: '0',
    reference_type: null,
    reference_id: null,
    reason: null,
    created_at: '2026-12-13T10:00:00Z',
    product_name: 'Bière',
    packaging_name: 'bouteille',
    user_name: 'Awa',
    depot_id: 'd1',
    depot_code: 'D1',
    depot_name: 'Central',
    ...p,
  }
}

describe('groupActivity', () => {
  it('une opération à plusieurs produits = une activité, déconditionnement masqué', () => {
    const a = groupActivity([
      mv({ operation_id: 'v1', movement_type: 'unpack', product_name: 'Bière' }),
      mv({ operation_id: 'v1', product_name: 'Bière', reference_type: 'sale', reference_id: 's1' }),
      mv({ operation_id: 'v1', product_name: 'Soda', reference_type: 'sale', reference_id: 's1' }),
    ])
    expect(a).toHaveLength(1)
    expect(a[0]).toMatchObject({ label: 'Vente', products: ['Bière', 'Soda'], to: '/sales/s1', user: 'Awa' })
  })
  it('déconditionnement seul : aucune activité', () => {
    expect(groupActivity([mv({ operation_id: 'u', movement_type: 'unpack' })])).toEqual([])
  })
  it('du plus récent au plus ancien, lien par défaut vers le journal', () => {
    const a = groupActivity(
      [
      mv({ operation_id: 'old', movement_type: 'adjustment', created_at: '2026-12-13T08:00:00Z' }),
      mv({ operation_id: 'new', movement_type: 'receipt', created_at: '2026-12-13T09:00:00Z', reference_type: 'purchase', reference_id: 'a1' }),
      ],
      'd1',
    )
    expect(a.map((x) => x.key)).toEqual(['new', 'old'])
    expect(a[0].to).toBe('/purchases/a1')
    expect(a[1].to).toBe('/stock?tab=movements')
  })
})

describe('plusieurs dépôts', () => {
  it('dépôt porté par l’activité ; autre dépôt sans document : pas de lien', () => {
    const a = groupActivity(
      [
        mv({ operation_id: 'x', depot_id: 'd2', depot_code: 'D2', depot_name: 'Annexe', movement_type: 'adjustment' }),
        mv({ operation_id: 'y', depot_id: 'd2', depot_code: 'D2', reference_type: 'sale', reference_id: 's9', created_at: '2026-12-13T09:00:00Z' }),
      ],
      'd1',
    )
    expect(a.find((x) => x.key === 'x')).toMatchObject({ depotCode: 'D2', depotName: 'Annexe', to: null })
    expect(a.find((x) => x.key === 'y')?.to).toBe('/sales/s9')
  })
})

describe('unseen', () => {
  const acts = groupActivity([
    mv({ operation_id: 'a', created_at: '2026-12-13T08:00:00Z' }),
    mv({ operation_id: 'b', created_at: '2026-12-13T09:00:00Z' }),
  ])
  it('seulement après le dernier passage', () => {
    expect(unseen(acts, '2026-12-13T08:30:00Z').map((x) => x.key)).toEqual(['b'])
  })
  it('formats ISO différents (serveur +00:00 / navigateur Z)', () => {
    expect(unseen(acts, '2026-12-13T08:30:00.000Z').map((x) => x.key)).toEqual(['b'])
    const b = groupActivity([mv({ operation_id: 'x', created_at: '2026-12-13T09:00:00.123456+00:00' })])
    expect(unseen(b, '2026-12-13T09:00:00Z')).toHaveLength(1)
  })
  it('premier passage : rien en alerte', () => {
    expect(unseen(acts, null)).toEqual([])
  })
})

describe('textes', () => {
  it('produits', () => {
    expect(productsText(['A'])).toBe('A')
    expect(productsText(['A', 'B'])).toBe('A et B')
    expect(productsText(['A', 'B', 'C'])).toBe('A et 2 autres')
  })
  it('ancienneté', () => {
    const now = Date.parse('2026-12-13T10:00:00Z')
    expect(ago('2026-12-13T09:59:40Z', now)).toBe("à l'instant")
    expect(ago('2026-12-13T09:55:00Z', now)).toBe('il y a 5 min')
    expect(ago('2026-12-13T07:30:00Z', now)).toBe('il y a 2 h')
  })
})
