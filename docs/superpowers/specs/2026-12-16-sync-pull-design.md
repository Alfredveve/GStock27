# Design — synchronisation différentielle `GET /sync/pull`

Date : 2026-12-16 · Statut : **proposition, à valider** (aucun code écrit)

## 1. Constat (vérifié dans le code)

- `GET /depots/{id}/sync/snapshot` renvoie **tout l'état** du dépôt à chaque changement (ETag, 304).
  Il filtre les lignes inactives (`is_active`) : un article désactivé **disparaît** sans signal,
  le client ne peut pas le distinguer d'un article jamais existé.
- Les tables synchronisées portent `updated_at` avec un trigger `set_updated_at` (`BEFORE UPDATE`) :
  `products`, `product_packagings`, `containers`, `container_stock`, `customers`,
  `customer_containers`, `stock_items`, `stock_balances` (migrations 0001–0012).
- **Exception** : `packaging_containers` n'a pas de `updated_at`, et sa composition est
  **supprimée puis réinsérée** (`repositories/container_repo.rs:96`).
- Aucun `DELETE` sur les tables synchronisées, hors `packaging_containers`. Les retraits passent par `is_active`.
- Le client stocke l'instantané en un seul bloc IndexedDB (`features/offline/db.ts`).

## 2. Pièges à traiter avant tout code

1. **`now()` = début de transaction.** Une transaction longue peut committer avec un `updated_at`
   antérieur à un curseur déjà remis au client : la ligne est perdue pour ce client.
   → Nouvelle migration `0026` qui redéfinit `set_updated_at()` avec `clock_timestamp()`
   (la migration `0001` n'est pas modifiée) **et** un chevauchement de relecture de 60 s (voir §4).
2. **Écritures en masse.** Un import ou une transaction unique attribue le même `updated_at` à des
   milliers de lignes. Un curseur purement temporel bouclerait ou perdrait des lignes.
   → Pagination par clé composite `(updated_at, id)`, par entité.
3. **Composition d'emballage sans horodatage.** → Lors d'une modification de `packaging_containers`,
   la même transaction met à jour `product_packagings.updated_at` (l'emballage devient « modifié »).
   Pas de migration sur `packaging_containers`.
4. **Suppressions.** → Un article ou un client désactivé est renvoyé avec `is_active: false`
   (pierre tombale) ; le client le retire de son cache.
5. **Ventes hors ligne en attente.** Le stock serveur ne contient pas encore les ventes de la file.
   → Règle client : `stock affiché = base serveur − ventes en file`. Le pull met à jour la base,
   jamais l'affichage directement.

## 3. Périmètre

**Dans le pull** : produits, emballages (avec composition), consignes, soldes de stock
(`stock_items` + `stock_balances` par produit), clients (avec consignes détenues).

**Hors pull** (restent sur l'instantané, rafraîchi comme aujourd'hui toutes les 2 min) :
devise (`currency_settings`), session de caisse ouverte, identité, nom du dépôt.

**Stock : état par produit, pas mouvement.** Le pull renvoie, pour chaque produit changé, sa
quantité de base et l'ensemble de ses soldes par conditionnement (état absolu lu côté serveur).
La règle « deltas plutôt qu'états » du cahier des charges concerne les **écritures** envoyées au
serveur (déjà en place via `POST /sync/push`), pas la lecture : un état serveur cohérent par produit
évite de rejouer des mouvements et reste correct après un trou dans l'historique.

## 4. Contrat

```
GET /api/v1/depots/{depot_id}/sync/pull?cursor=<opaque>&limit=500
```

- Accès : `auth.ensure_depot_access` (même règle que le snapshot).
- `cursor` absent = premier appel (tout l'historique, paginé) ; à éviter après le premier instantané.
- Réponse :

```json
{
  "generated_at": "…",
  "has_more": true,
  "cursor": "<opaque>",
  "changes": {
    "products":   [ { "id", "sku", "name", "track_stock", "is_active", "updated_at" } ],
    "packagings": [ { "id", "product_id", "name", "units_per_package", "is_base", "is_sellable",
                      "price_retail", "price_wholesale", "containers": [ {container_id, quantity} ],
                      "is_active", "updated_at" } ],
    "containers": [ { "id", "name", "deposit_price", "is_active", "updated_at" } ],
    "stock":      [ { "product_id", "quantity_base", "balances": [ {packaging_id, quantity} ], "updated_at" } ],
    "customers":  [ { "id", "code", "name", "phone", "containers": [...], "is_active", "updated_at" } ]
  }
}
```

- **Curseur opaque** : un JSON encodé, une position `(updated_at, id)` **par entité**. Chaque entité
  est paginée indépendamment ; `has_more` vaut vrai si une entité a encore des lignes.
- **Chevauchement de 60 s** : à chaque cycle complet, la borne basse est reculée de 60 s. Les lignes
  relues sont sans effet grâce à l'idempotence (ci-dessous). Cela couvre les transactions qui
  committent après leur écriture.
- **Idempotence côté client** : chaque ligne porte son `updated_at` ; le client n'applique une
  ligne que si elle est plus récente que celle qu'il possède (`>`), sinon il l'ignore.
- **Limite** : `limit` par défaut 500 par entité, maximum 2000 (au-delà : 400).
- Hors contrat : la table de transactions `processed_events` n'est pas créée ; l'idempotence
  d'écriture reste celle de `POST /sync/push`.

### Implémentation prévue

- `migrations/0026_sync_pull.sql` : `set_updated_at()` avec `clock_timestamp()` ; index composites
  `(depot_id, updated_at)` sur `stock_items` et `stock_balances` (le pull est filtré par dépôt).
- `repositories/sync_repo.rs` : une requête SQL **littérale** par entité, keyset
  `(updated_at, id) > ($t, $id) ORDER BY updated_at, id LIMIT $n` (pas de `format!`, sqlx 0.9).
- `services/sync_service.rs` : `pull(state, auth, depot_id, cursor, limit)` ; assemblage des pages.
- `container_service` / `container_repo` : toucher `product_packagings.updated_at` dans la
  transaction qui modifie la composition.
- `handlers/sync.rs` + `dto/sync.rs` : `SyncPullQuery` (`IntoParams`, `AppQuery`), `SyncPullResponse`
  (`ToSchema`) ; route dans `routes/mod.rs` ; entrée `paths(...)` ; `openapi.json` régénéré.

### Tests prévus (`tests/sync_pull.rs`, base réelle)

1. Une modification (prix, stock, client) apparaît au pull suivant, et seulement celle-là.
2. Désactivation d'un article → renvoyé avec `is_active: false`.
3. Composition d'emballage modifiée → l'emballage est renvoyé.
4. Plus de `limit` lignes au **même** `updated_at` (import simulé) → toutes remises, aucune perdue.
5. Transaction longue (écriture, commit différé) : la ligne arrive au pull suivant grâce au chevauchement.
6. Dépôt non autorisé → 403.
7. Pagination : `has_more` et curseur suivant sans doublon non idempotent.

### Côté frontend (plus tard, après validation backend)

- `features/offline/sync.ts` : `pullChanges()` appelé après chaque cycle `pushPending` réussi,
  puis fusion dans le cache IndexedDB (par identifiant, règle `updated_at`).
- Le premier chargement reste l'instantané complet (ETag inchangé).
- Tests : fusion idempotente, pierre tombale, affichage `base − file`.

## 5. Décisions à valider

| # | Question | Proposition |
|---|---|---|
| A | Migration `0026` redéfinit `set_updated_at()` avec `clock_timestamp()` | Oui |
| B | Chevauchement de relecture | 60 s |
| C | Stock renvoyé en état par produit (et non en mouvements) | Oui |
| D | Taille de page | 500 par défaut, 2000 max |
| E | Devise et session de caisse hors pull | Oui, restent sur l'instantané |

## 6. Ordre de construction (inchangé dans la chronologie)

1. Migration `0026` + tests de la requête keyset.
2. Repository et service `pull`, sans route, avec tests 1 à 5.
3. Route, DTO, OpenAPI, test de documentation (`tests/openapi.rs`).
4. Touche `updated_at` sur la composition d'emballage + test 3.
5. Frontend (fusion et tests) — seulement après accord sur 1 à 4.

## 7. Révisions à l'implémentation (étape 2)

Écarts retenus pendant l'implémentation, à relire avant l'étape 3 :

- **Détenus clients séparés** : `customer_holdings` est une entité propre (horodatée sur
  `customer_containers`), et non imbriquée dans `customers`. Une variation de détenus ne touche pas
  forcément la ligne client : sans cela, elle serait invisible au pull.
- **Curseur à deux états** : `hw` (position haute, sans chevauchement) et `run` (pagination en
  cours). Le chevauchement de 60 s ne s'applique qu'au **début** d'un cycle. Sans cette séparation,
  chaque cycle reculerait la position de 60 s et relirait tout l'historique.
- **Code** : `repositories/sync_pull_repo.rs` (requêtes keyset littérales), `dto/sync_pull.rs`,
  `services/sync_pull_service.rs` (`pull(db, depot_id, cursor, limit)`, sans auth : le contrôle
  d'accès `ensure_depot_access` est fait par le handler à l'étape 3).
- **Composition d'emballage** : toujours sans horodatage propre, mais `container_repo::clear_composition`
  date désormais l'emballage parent dans la même transaction (étape 4, test
  `composition_change_returns_packaging`). Une composition modifiée est donc renvoyée.

Prochaine étape après validation : étape 1.
