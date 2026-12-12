import { act, renderHook } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { useDebounced } from './useDebounced'

afterEach(() => vi.useRealTimers())

describe('useDebounced', () => {
  it('waits_for_typing_to_stop', () => {
    vi.useFakeTimers()
    const { result, rerender } = renderHook(({ v }) => useDebounced(v, 400), { initialProps: { v: '4' } })
    expect(result.current).toBe('4')
    rerender({ v: '41' })
    act(() => vi.advanceTimersByTime(200))
    rerender({ v: '411' })
    act(() => vi.advanceTimersByTime(399))
    expect(result.current).toBe('4')
    act(() => vi.advanceTimersByTime(1))
    expect(result.current).toBe('411')
  })
})
