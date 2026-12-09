# Commandes fournisseurs — conception

## Intention
Savoir à tout moment **ce qui reste à livrer** par fournisseur, avec des livraisons en
plusieurs fois. Une commande n'a aucun effet stock / caisse / dette ; seules les réceptions
en ont, via le flux d'achat existant (inchangé).

## Objectifs
- Saisir une commande (fournisseur, lignes conditionnement × quantité × coût prévu).
- Réceptionner partiellement, plusieurs fois ; chaque réception = un achat normal
  (`{code}-A…`) lié à la commande.
- Reliquat par ligne (commandé − reçu) et statut de commande à jour.
- Solder (reliquat abandonné) ou annuler (rien reçu).

## Non-objectifs (v1)
Bon de commande PDF / envoi au fournisseur, circuit de validation, acomptes à la commande,
modification d'une commande après création (annuler et recréer si rien reçu), emballages
attendus sur la commande, réception au-delà du reliquat, alertes de retard.

## Anti-objectifs
- Toucher au comportement de `purchase_service::create` pour les achats directs.
- Un reliquat faux (double réception concurrente, réception hors transaction).

## Approches
- **A (retenue)** : tables `purchase_orders` / `purchase_order_lines` (`received_quantity`),
  réception = `purchase_service::create_inner(.., Some(order))` qui met à jour le reçu dans
  la même transaction. Achats inchangés, une dette/numéro/référence par livraison.
- B : statut « commandé » dans `purchases` — écarté (un achat = une entrée de stock figée ;
  le partiel obligerait à scinder/modifier des écritures immuables).
- C : reliquat calculé par rapprochement sans lien — écarté (fragile, ambigu).

## Conception

### Données (migration `0019_purchase_orders.sql`)
- `purchase_orders` : `id`, `depot_id`, `number` UNIQUE (`{code_dépôt}-BC{année}-{seq:06}`,
  compteur `document_counters` 'purchase_order'), `supplier_id`, `status`
  (`open | partially_received | received | closed | cancelled`), `expected_date DATE NULL`,
  `total` (Σ lignes, estimatif), `notes`, `user_id`, `closed_by`, `closed_at`,
  `close_reason` (requis si `closed`/`cancelled`), horodatages + trigger `updated_at`.
- `purchase_order_lines` : `id`, `purchase_order_id`, `line_no`, `product_id`,
  `packaging_id`, `quantity > 0`, `received_quantity` (0 ≤ reçu ≤ quantité, CHECK),
  `unit_cost ≥ 0`, `line_total = unit_cost * quantity`. UNIQUE `(purchase_order_id, line_no)`
  et UNIQUE `(purchase_order_id, packaging_id)` *(mon choix : une ligne par conditionnement)*.
- `purchases.purchase_order_id UUID NULL` FK ; `purchase_lines.purchase_order_line_id UUID NULL` FK.

### Statut
Recalculé après chaque réception : tout reçu → `received`, sinon quelque chose reçu →
`partially_received`. `closed` (solder) : depuis `partially_received`, motif, audité
`purchase_order.close`. `cancelled` : depuis `open` uniquement, motif, audité
`purchase_order.cancel`. `received`/`closed`/`cancelled` = terminaux.

### API (Admin/Superuser + accès dépôt, comme les achats)
- `POST /depots/{id}/purchase-orders` (idempotent `purchase_order.create`, audité) :
  `supplier_id` (actif), `expected_date?`, `notes?`, `lines[{packaging_id, quantity, unit_cost}]`.
- `GET /depots/{id}/purchase-orders?status&supplier_id&q&from&to&limit&offset`
  (`q` = numéro) → résumé avec `supplier_name`, `user_name`, `remaining_lines`
  (nb de lignes avec reliquat).
- `GET /purchase-orders/{id}` → en-tête nommé, lignes nommées (`product_name`,
  `packaging_name`, `units_per_package`, `remaining_quantity`), réceptions liées
  (`purchase id/number/total/created_at`).
- `POST /purchase-orders/{id}/receive` : `idempotency_key`, `supplier_reference?`, `notes?`,
  `payments[]`, `containers_returned[]`, `lines[{order_line_id, quantity, unit_cost}]`
  (quantité 1..reliquat ; coût prérempli côté UI, modifiable — il fait foi pour le CUMP).
  Idempotence `purchase.create` réutilisée (même clé = rejeu de l'achat).
- `POST /purchase-orders/{id}/close` et `/cancel` : `{ reason }`.
- `PurchaseSummary` gagne `purchase_order_id` / `purchase_order_number`.

### Réception (une transaction)
`create_inner(.., Some(order_id))` : idempotence → **verrou commande `FOR UPDATE`**
(avant le stock, comme `quote_service::lock_for_sale` ; seuls réception/solde/annulation la
verrouillent) → contrôles (même dépôt, statut `open|partially_received`, lignes de cette
commande, quantité ≤ reliquat, fournisseur de la commande) → flux d'achat existant
(numéro A, stock, grand livre, caisse, emballages) avec `purchase_order_line_id` sur les
lignes → `received_quantity += q` → statut recalculé.

### Frontend (`features/purchases/`, `ManagerOnly`)
- Onglet « Commandes » sur `/purchases` (`?tab=orders`) : filtre statut (défaut : en cours),
  fournisseur, recherche.
- `/purchase-orders/new` : fournisseur, date prévue, lignes coût × quantité (réutilise la
  saisie de lignes de `NewPurchasePage`), total estimatif.
- `/purchase-orders/:id` : lignes commandé / reçu / reste, réceptions liées (liens achats),
  actions « Réceptionner » (formulaire prérempli du reliquat, quantités et coûts
  modifiables, paiements / vides comme l'achat, `useCashOut`), « Solder » (motif, deux
  temps), « Annuler » (si rien reçu, motif). Badge de statut.
- Fiche achat : lien vers la commande d'origine.
- Montants en chaînes (`lib/money.ts`), clé d'idempotence renouvelée à chaque modification.

### Tests
Backend `tests/crud.rs` : création, réception partielle puis totale (statuts, reliquats,
stock/dette identiques à un achat direct), dépassement de reliquat refusé, ligne d'une autre
commande refusée, réception sur commande soldée/annulée refusée, annulation refusée après
réception, rejeu idempotent sans double reçu. Frontend : payloads (`purchase.ts`) et calcul
du reste.

## Laissé au développeur
Découpage interne de `purchase_service` pour `create_inner`, noms exacts des DTO,
pagination « Charger plus » vs page.
