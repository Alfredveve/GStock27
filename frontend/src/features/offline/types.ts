import type { OfflineSale, SyncError, SyncSnapshot } from '../../api/types'

/** Vente en attente d'envoi (file locale, par utilisateur et dépôt). */
export interface OutboxItem {
  /** Clé d'idempotence de la vente (UUID), aussi utilisée en ligne. */
  operation_id: string
  userId: string
  depotId: string
  /** Heure de la vente sur l'appareil (ISO). */
  createdAt: string
  /** Référence du ticket provisoire (`HL-…`). */
  offline_ref: string
  sale: OfflineSale
  /** Dernier refus relançable (ex. session de caisse fermée). */
  lastError?: SyncError
}

/** Vente refusée définitivement : à traiter par le vendeur ou le gérant. */
export interface RejectedItem extends OutboxItem {
  error: SyncError
  rejectedAt: string
}

export interface StoredSnapshot {
  etag: string
  data: SyncSnapshot
  savedAt: string
}
