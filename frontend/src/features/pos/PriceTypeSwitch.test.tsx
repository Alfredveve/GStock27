import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { useCart } from './cart'
import { PriceTypeSwitch } from './PriceTypeSwitch'

beforeEach(() => useCart.setState({ priceType: 'retail', lines: [], quote: null }))
afterEach(cleanup)

describe('PriceTypeSwitch', () => {
  it('affiche les trois modes de prix, visibles sans article au panier', () => {
    render(<PriceTypeSwitch />)
    const group = screen.getByRole('group', { name: 'Type de prix' })
    expect(group).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Détail' })).toHaveAttribute('aria-pressed', 'true')
    expect(screen.getByRole('button', { name: 'Gros' })).toHaveAttribute('aria-pressed', 'false')
    expect(screen.getByRole('button', { name: 'Mixte' })).toBeEnabled()
  })

  it('change le mode de prix du panier', () => {
    render(<PriceTypeSwitch />)
    fireEvent.click(screen.getByRole('button', { name: 'Mixte' }))
    expect(useCart.getState().priceType).toBe('mixed')
  })

  it('reste bloqué quand un devis est chargé', () => {
    useCart.setState({ quote: { number: 'D1-D2026-000001' } as never })
    render(<PriceTypeSwitch />)
    expect(screen.getByRole('button', { name: 'Gros' })).toBeDisabled()
  })
})
