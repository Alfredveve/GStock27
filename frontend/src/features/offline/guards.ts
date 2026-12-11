export const plural = (n: number, one: string, many: string) => `${n} ${n > 1 ? many : one}`

/** Motif de blocage (déconnexion, clôture, changement de dépôt) tant que la file n'est pas vide. */
export function pendingBlockReason(pending: number): string | null {
  return pending > 0 ? `${plural(pending, 'vente', 'ventes')} en attente d'envoi` : null
}
