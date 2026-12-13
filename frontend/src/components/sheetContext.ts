import { createContext, useContext } from 'react'

/** Vrai à l'intérieur d'une fenêtre `Sheet` (pied de formulaire collé en bas). */
export const InSheet = createContext(false)

export function useInSheet() {
  return useContext(InSheet)
}
