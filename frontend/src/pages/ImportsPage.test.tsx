import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { MemoryRouter } from 'react-router'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { ImportReport } from '../api/types'
import { ImportsPage } from './ImportsPage'

const check = vi.fn()
const apply = vi.fn()

vi.mock('../api/queries', () => ({
  useImports: () => ({ isPending: false, isError: false, data: [] }),
  useImportCheck: () => ({ mutate: check, isPending: false, isError: false, error: null, reset: vi.fn() }),
  useImportApply: () => ({ mutate: apply, isPending: false, isError: false, error: null, reset: vi.fn() }),
  useDepots: () => ({ data: [{ id: 'd1', code: 'D1', name: 'Central' }] }),
  downloadTemplate: vi.fn(),
}))

vi.mock('../stores/auth', () => ({
  useAuth: (sel: (s: { depotId: string }) => unknown) => sel({ depotId: 'd1' }),
}))

const base: ImportReport = {
  kind: 'customers',
  mode: 'check',
  rows: 2,
  valid: true,
  errors: [],
  summary: {
    created: 2,
    updated: 0,
    stock_value: null,
    customer_balance: '13000',
    supplier_balance: null,
    container_quantity: null,
  },
  file_hash: 'abc',
  import_id: null,
}

afterEach(() => {
  cleanup()
  check.mockReset()
  apply.mockReset()
})

function chooseFile() {
  render(
    <MemoryRouter>
      <ImportsPage />
    </MemoryRouter>,
  )
  fireEvent.change(screen.getByLabelText('Type de données'), { target: { value: 'customers' } })
  const f = new File(['Code;Nom\n'], 'clients.csv', { type: 'text/csv' })
  fireEvent.change(screen.getByLabelText('Fichier (.xlsx ou .csv)'), { target: { files: [f] } })
}

describe('ImportsPage', () => {
  it('errors_disable_apply', async () => {
    check.mockImplementation((_v, o) =>
      o.onSuccess({
        ...base,
        valid: false,
        errors: [{ line: 3, column: 'Code', code: 'REQUIRED', message: 'Code requis' }],
      }),
    )
    chooseFile()
    await waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    expect(screen.getByText('Code requis')).toBeInTheDocument()
    expect(screen.getByRole('cell', { name: '3' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Appliquer' })).toBeDisabled()
  })

  it('valid_report_confirm_then_apply_same_key', async () => {
    check.mockImplementation((_v, o) => o.onSuccess(base))
    chooseFile()
    await waitFor(() => expect(check).toHaveBeenCalledTimes(1))
    fireEvent.click(screen.getByRole('button', { name: 'Appliquer' }))
    expect(apply).not.toHaveBeenCalled()
    expect(screen.getByText(/Définitif/)).toBeInTheDocument()
    expect(screen.getAllByText(/Soldes clients repris : 13 000/)).toHaveLength(2)
    fireEvent.click(screen.getByRole('button', { name: "Confirmer l'import" }))
    expect(apply).toHaveBeenCalledTimes(1)
    const checked = check.mock.calls[0][0]
    const applied = apply.mock.calls[0][0]
    expect(applied.kind).toBe('customers')
    expect(applied.depotId).toBe('d1')
    expect(applied.file).toBe(checked.file)
    expect(applied.idempotencyKey).toMatch(/^import-/)
    expect(applied.idempotencyKey).toBe(checked.idempotencyKey)
  })
})
