import { useEffect, useState } from 'react'

/** Valeur stabilisée : ne suit `value` qu'après `ms` sans changement (saisie au clavier). */
export function useDebounced<T>(value: T, ms: number): T {
  const [settled, setSettled] = useState(value)
  useEffect(() => {
    const t = setTimeout(() => setSettled(value), ms)
    return () => clearTimeout(t)
  }, [value, ms])
  return settled
}
