import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { MarginForm } from './MarginForm'

const mutate = vi.fn()
vi.mock('../../api/queries', () => ({
  useMarginSettings: () => ({ isPending: false, isError: false, data: { min_margin_percent: '20' } }),
  useSetMarginSettings: () => ({ mutate, isPending: false, isError: false, reset: vi.fn() }),
}))

afterEach(() => {
  cleanup()
  mutate.mockReset()
})

describe('MarginForm', () => {
  it('affiche le seuil courant et ne propose rien tant que la saisie est inchangée', () => {
    render(<MarginForm />)
    expect(screen.getByText('20 %')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Enregistrer le seuil' })).toBeDisabled()
  })

  it('refuse une valeur hors 0–100 % ou à plus de 4 décimales', () => {
    render(<MarginForm />)
    const input = screen.getByRole('textbox')
    for (const bad of ['101', '12.34567', 'abc']) {
      fireEvent.change(input, { target: { value: bad } })
      expect(screen.getByRole('button', { name: 'Enregistrer le seuil' })).toBeDisabled()
    }
  })

  it('envoie le nouveau seuil en chaîne', () => {
    render(<MarginForm />)
    fireEvent.change(screen.getByRole('textbox'), { target: { value: '12.5' } })
    fireEvent.click(screen.getByRole('button', { name: 'Enregistrer le seuil' }))
    expect(mutate).toHaveBeenCalledWith({ min_margin_percent: '12.5' }, expect.any(Object))
  })
})
