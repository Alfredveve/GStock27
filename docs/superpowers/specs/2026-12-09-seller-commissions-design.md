# Commissions vendeurs — conception

## Intention
Rémunérer chaque vendeur d'un **pourcentage de la marge** qu'il réalise, **payé chaque mois en
espèces**. Le logiciel calcule la commission exacte du mois, tient le solde dû au vendeur et
enregistre le versement comme une sortie de caisse auditée.

## Objectifs
- Taux de commission par vendeur (utilisateur), avec historique (date d'effet).
- Relevé mensuel par dépôt et par vendeur : marge du mois × taux, détail des événements.
- Solde dû = Σ commissions des mois terminés − Σ versements (un mois négatif se déduit des suivants).
- Versement mensuel en espèces depuis la caisse de l'Admin/Superuser, idempotent, audité.
- Chaque vendeur consulte ses propres relevés.

## Non-objectifs (v1)
Taux par produit/catégorie ou par paliers, commission sur CA, versement autre qu'en espèces,
objectifs / primes, export PDF du relevé (impression navigateur suffit).

## Anti-objectifs
- Modifier les transactions de vente, d'annulation ou de retour.
- Un mois déjà payé dont le montant change après coup.
- Un versement en double (rejeu, double clic, deux opérateurs).

## Approches
- **A (retenue)** : taux historisés, commission calculée à la lecture à partir des ventes,
  annulations et retours (chacun à sa date), versements enregistrés. Aucune modification des
  flux de vente.
- B : écriture de commission à chaque vente/annulation/retour (grand livre) — écarté : touche
  trois transactions critiques pour le même résultat mensuel.
- C : simple rapport sans versements — écarté : ne suit pas ce qui est payé.

## Conception

### Règle de calcul (exacte, `Decimal`)
Pour un dépôt, un vendeur et un mois civil `[début, fin[` (fuseau `BUSINESS_TIMEZONE`) :
- **Vente** du vendeur créée dans le mois (statut `completed` **ou** `cancelled`) :
  marge = `total − cost_total`, commission = marge × taux en vigueur à la date de la vente.
- **Annulation** (`cancelled_at` dans le mois) d'une vente du vendeur : − marge de la vente ×
  taux appliqué à cette vente (taux à la date de la vente) → la vente annulée s'annule exactement.
- **Retour** (créé dans le mois) sur une vente du vendeur : marge du retour =
  `−refund_total + Σ cost_amount des lignes remises en stock` (même règle que le rapport
  `group_by=seller`), × taux à la date de la vente d'origine.
- Commission du mois = Σ des commissions ci-dessus (peut être négative). Pas d'arrondi.
- Taux en vigueur à une date = dernier `seller_commission_rates` du vendeur avec
  `effective_from ≤ date locale`. Aucun taux → 0.
- Consigne d'emballages : hors marge (comme les rapports).

### Données (migration `0020_seller_commissions.sql`)
- `seller_commission_rates` : `id`, `user_id`, `rate NUMERIC` (0 ≤ rate ≤ 100, %),
  `effective_from DATE`, `set_by`, `created_at` ; UNIQUE `(user_id, effective_from)`
  (redéfinir le même jour remplace : upsert). Append-only hors upsert du jour.
- `commission_payouts` : `id`, `depot_id`, `seller_id`, `period DATE` (1er du mois),
  `amount NUMERIC > 0` (entier FCFA), `due_before NUMERIC` (solde dû exact avant versement,
  figé), `user_id` (payeur), `cash_movement_id`, `notes`, `created_at` ;
  UNIQUE `(depot_id, seller_id, period)` ; table immuable (trigger).
- `cash_movements.movement_type` + `'commission_payout'` (montant < 0).

### Configuration
`BUSINESS_TIMEZONE` (nom IANA, défaut `UTC`), validé au démarrage contre `pg_timezone_names`.
Utilisé pour les bornes de mois et les dates d'effet.

### Taux (Admin)
- `PUT /users/{id}/commission-rate` `{ rate, effective_from? }` (défaut : aujourd'hui) — Admin,
  audité `commission.rate`. `effective_from ≥ 1er jour du mois courant` (les mois terminés,
  payables, ne changent jamais). Taux décimal, 4 décimales max (`money::validate`) et ≤ 100.
- `GET /users/{id}/commission-rates` — Admin, ou l'utilisateur lui-même.

### Relevés et versements
- `GET /depots/{id}/commissions?month=YYYY-MM` — Admin/Superuser + accès dépôt : une ligne par
  vendeur ayant de l'activité ou un solde : `seller_id`, `seller_name`, `margin`,
  `commission` (mois), `due` (solde dû à la fin du mois = Σ commissions des mois ≤ M − Σ
  versements), `payout` (versement du mois s'il existe), `payable` (mois terminé, pas de
  versement, `floor(due) > 0`).
- `GET /depots/{id}/commissions/{seller_id}?month=YYYY-MM` — même droits, ou le vendeur
  lui-même : détail du relevé (taux appliqués, événements : vente / annulation / retour avec
  numéro, date, marge, taux, commission) + totaux.
- `POST /depots/{id}/commissions/{seller_id}/payouts` `{ idempotency_key, month, expected_amount, notes? }`
  — Admin/Superuser + accès dépôt, une transaction : idempotence → verrou consultatif
  (`pg_advisory_xact_lock` sur dépôt+vendeur) → mois terminé, pas déjà payé → montant =
  `floor(due fin de mois)` > 0, égal à `expected_amount` (sinon 409 : les chiffres ont changé)
  → sortie de caisse `cash_service::record_commission_payout` (session de l'opérateur, espèces
  suffisantes) → ligne `commission_payouts` → audit `commission.payout`.
- Le reliquat d'arrondi (< 1 FCFA) et les mois négatifs restent dans le solde dû suivant.

### Frontend
- **Administration › utilisateur** : champ « Commission (% de la marge) » + date d'effet,
  historique des taux.
- **Commissions** (`/commissions`, `ManagerOnly`, accès depuis Rapports / navigation Pilotage) :
  sélecteur de mois (défaut : mois précédent), tableau par vendeur (marge, taux, commission,
  dû, état payé), « Verser » (montant affiché, `useCashOut`, confirmation en deux temps),
  fiche vendeur imprimable (détail des événements).
- **Mon compte** : « Mes commissions » (relevés du vendeur connecté, lecture seule).
- Montants en chaînes (`lib/money.ts`), clé d'idempotence par versement.

### Tests
Backend : calcul exact (vente, vente annulée le mois suivant, retour avec/sans remise en
stock, changement de taux en cours de mois), mois négatif reporté, versement (arrondi,
`expected_amount` différent → 409, double versement → 409, rejeu → même réponse, caisse
requise, mois en cours refusé), droits (Staff : seulement ses relevés). Frontend : calculs
d'affichage et payload.

## Laissé au développeur
Requêtes SQL exactes (CTE d'événements), noms des DTO, emplacement des sous-composants.
