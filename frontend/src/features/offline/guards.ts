export const plural = (n: number, one: string, many: string) => `${n} ${n > 1 ? many : one}`

/** Motif de blocage (déconnexion, clôture, changement de dépôt) tant que la file n'est pas vide. */
export function pendingBlockReason(pending: number): string | null {
  return pending > 0 ? `${plural(pending, 'vente', 'ventes')} en attente d'envoi` : null
}

/**
 * Motif de blocage de la déconnexion : la file de chaque dépôt n'est envoyée que depuis ce
 * dépôt, et la déconnexion volontaire efface l'instantané — elle attend que tout soit parti.
 */
export function logoutBlockReason(pending: number, pendingElsewhere: number): string | null {
  if (pending > 0) return pendingBlockReason(pending)
  if (pendingElsewhere > 0) {
    return `${plural(pendingElsewhere, 'vente', 'ventes')} en attente d'envoi dans un autre dépôt : sélectionnez-le pour les envoyer`
  }
  return null
}
