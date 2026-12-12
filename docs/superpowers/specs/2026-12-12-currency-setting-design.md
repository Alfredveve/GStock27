# Devise de l'installation — conception courte

## Intention
Chaque installation travaille dans **une seule devise**, choisie par l'Admin dans les paramètres
(GNF, FCFA, USD, EUR ou autre). Aujourd'hui « FCFA » est écrit en dur (ticket, PDF de facture et
d'avoir, billetage de clôture, arrondi des commissions) alors que le client est probablement en
Guinée (GNF). Pas de multi-devises : aucun taux de change, aucune conversion.

## Approches
- **A (retenue) : paramètre en base, modifiable par l'Admin** dans Administration → « Devise »,
  diffusé aux clients (y compris la caisse hors ligne via l'instantané).
- B : variable `.env` — demande un redémarrage et un accès serveur, pas « dans les paramètres ».

## Règles
- Paramètre unique `currency` : code (3 lettres majuscules, ex. `GNF`, `XOF`), libellé affiché
  (ex. « GNF », « FCFA », « $ »), décimales (0 à 4 ; 0 pour GNF/FCFA, 2 pour USD/EUR),
  coupures du billetage (liste de montants > 0, décroissante). Préréglages GNF, FCFA (XOF), USD,
  EUR proposés à l'écran ; saisie libre possible.
- Valeur initiale (migration) : FCFA / XOF, 0 décimale, coupures actuelles → comportement
  inchangé tant que l'Admin n'a rien modifié.
- **Aucune conversion** : changer de devise ne modifie aucun montant (avertissement à l'écran,
  confirmation en deux temps) ; modification auditée `settings.currency`.
- Lecture `GET /settings/currency` (tout utilisateur connecté), écriture `PUT` (Admin). Incluse
  dans l'instantané hors ligne (`sync/snapshot`).
- Affichage : libellé configuré sur le ticket, les PDF (facture, avoir, exports) et le rapport de
  clôture ; billetage de clôture = coupures configurées.
- Factures et avoirs immuables : la devise (code + libellé) est **figée à l'émission** (nouvelles
  colonnes ; documents existants = FCFA/XOF), le PDF réimprimé garde sa devise d'origine.
- Commissions : `amount_payable` = solde dû tronqué aux décimales de la devise (et non plus à
  l'entier) ; contrainte `commission_payouts.amount` adaptée par nouvelle migration.
- Saisies de montants à l'écran limitées aux décimales de la devise ; le serveur garde sa
  validation actuelle (≥ 0, 4 décimales max) et ses calculs internes exacts (CUMP, prorata).
- Comptabilité : tenue dans cette devise, code repris dans l'export.

## Hors périmètre
Multi-devises, taux de change, conversion des montants existants, devise par dépôt.

## Choix faits sans l'utilisateur (à vérifier)
- Valeur initiale FCFA pour ne rien changer aux installations existantes.
- Devise figée sur les factures/avoirs à l'émission ; les anciens restent en FCFA.
- Changement de devise toujours permis (avec avertissement), pas bloqué après la première vente.
