import { describe, expect, it } from 'vitest'
import type { ImportReport } from '../../api/types'
import { XLSX_TYPE, contentTypeFor, summaryLines } from './imports'

const file = (name: string, type = '') => new File(['x'], name, { type })

const report = (summary: Partial<ImportReport['summary']>): ImportReport => ({
  kind: 'customers',
  mode: 'check',
  rows: 2,
  valid: true,
  errors: [],
  summary: {
    created: 2,
    updated: 0,
    stock_value: null,
    customer_balance: null,
    supplier_balance: null,
    container_quantity: null,
    ...summary,
  },
  file_hash: 'abc',
  import_id: null,
})

describe('contentTypeFor', () => {
  it('extension_decides', () => {
    expect(contentTypeFor(file('a.xlsx'))).toBe(XLSX_TYPE)
    expect(contentTypeFor(file('a.CSV'))).toBe('text/csv')
    expect(contentTypeFor(file('a.ods'))).toBeNull()
    expect(contentTypeFor(file('a.csv', 'application/vnd.ms-excel'))).toBe('text/csv')
  })
})

describe('summaryLines', () => {
  it('formats_amounts', () => {
    expect(summaryLines(report({ customer_balance: '1234567.5' }), 'FCFA')).toEqual([
      '2 créé(s), 0 mis à jour',
      'Soldes clients repris : 1\u202f234\u202f567,5\u00a0FCFA',
    ])
    expect(summaryLines(report({ created: 1, stock_value: '184000', container_quantity: 12 }), 'FCFA')).toEqual([
      '1 créé(s), 0 mis à jour',
      'Valeur du stock repris : 184\u202f000\u00a0FCFA',
      'Emballages repris : 12',
    ])
  })
})
