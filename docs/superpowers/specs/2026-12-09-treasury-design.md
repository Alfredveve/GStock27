# Trésorerie — conception

## Intention
Suivre l'argent après la caisse. Circuit réel du client : le matin, le fond de caisse sort du
**coffre du dépôt** ; le soir, la caisse clôturée retourne au coffre ; chaque semaine, une partie
du coffre est versée à la **banque** ; les **dépenses** (loyer, carburant, salaires, électricité…)
sont payées depuis le coffre. Objectif : savoir à tout moment combien il y a dans chaque coffre et
à la banque, où est partie chaque somme, et combien a été dépensé par catégorie.

## Objectifs
- Soldes exacts et justifiés : coffre par dépôt, comptes bancaires de l'entreprise.
- Caisse ↔ coffre automatique : ouverture (fond) et clôture (espèces comptées), apports/retraits.
- Versements coffre → banque (et retraits banque → coffre) avec référence de bordereau.
- Dépenses catégorisées, numérotées, annulables par contre-passation.
- Ajustements motivés (solde initial, écarts de comptage, frais/virements bancaires).

## Hors périmètre (v1)
- Lien automatique des ventes/achats payés par virement, carte ou mobile money vers la banque.
- Rapprochement bancaire ligne à ligne, budgets, prévisionnel, exports Excel/PDF de trésorerie.
- Comptes mobile money (le modèle les accepte plus tard sans nouvelle structure).

## Anti-objectifs
- Un coffre affiché au-dessus de la réalité (fond de caisse non retiré, double comptage).
- Un solde modifiable sans trace : aucune écriture ne se modifie ni ne se supprime.
- Bloquer la vente : la caisse reste utilisable pendant toute la journée.

## Approches
- **A (retenue) : registre commun.** `treasury_accounts` (type `safe` un par dépôt, `bank`
  global) + `treasury_movements` en ajout seul, signés ; solde = Σ mouvements, stocké dans
  `treasury_accounts.balance` (CHECK ≥ 0) et modifié uniquement par `treasury_repo::post_entry`
  sous verrou, comme `customers.balance`. Vue d'ensemble triviale, extensible (mobile money).
- B : tables séparées coffre / versements / dépenses — soldes et historique à recomposer.
- C : coffre = caisse permanente — ne colle pas (caisse liée à un vendeur, clôture).

## Règles métier
**Comptes.** Migration : un coffre `safe` par dépôt existant (solde 0) ; tout nouveau dépôt
reçoit le sien à la création (même transaction). Comptes `bank` créés par l'Admin (nom, banque,
numéro facultatif), désactivables (solde nul requis pour désactiver). Aucun solde négatif.

**Mouvements** (`treasury_movements` : compte, montant signé ≠ 0, type, référence, utilisateur,
motif, `transfer_id` pour lier les deux jambes d'un transfert, date) — types :
| Type | Effet | Déclencheur |
|---|---|---|
| `session_open` | coffre − fond | ouverture de caisse (fond > 0) |
| `session_close` | coffre + espèces **comptées** | clôture de caisse (> 0) |
| `cash_in` / `cash_out` | coffre − / + | apport / retrait de caisse existants |
| `transfer_out` / `transfer_in` | compte A − / compte B + | versement coffre → banque, retrait banque → coffre |
| `expense` / `expense_reversal` | compte − / + | dépense / annulation de dépense |
| `bank_in` / `bank_out` | banque + / − | virement reçu, frais, etc. (Admin, motif) |
| `adjustment` | ± | solde initial, écart de comptage (Admin, motif) |

**Caisse.** Ouverture avec fond > 0 : le coffre du dépôt doit le couvrir, sinon 400
`SAFE_INSUFFICIENT` (« coffre insuffisant : … »). Clôture : `counted_cash` déposé au coffre
(l'écart reste porté par la caisse). Apport : sort du coffre (couverture requise) ; retrait :
entre au coffre. Mêmes transactions que les écritures de caisse existantes. **Ordre des
verrous : … → caisse → trésorerie** (comptes par id croissant pour un transfert).

**Transferts** (Admin/Superuser) : coffre d'un dépôt accessible ↔ compte bancaire actif,
montant, date de valeur facultative, référence (bordereau), notes ; deux mouvements liés ;
idempotent ; audité `treasury.transfer`.

**Dépenses** (Admin/Superuser, accès dépôt) : catégorie active, montant > 0, bénéficiaire,
motif, n° de reçu facultatif, compte payeur = coffre du dépôt (défaut) ou compte bancaire ;
numéro `{code_dépôt}-DE{année}-{seq:06}` (`document_counters`) ; idempotente ; auditée
`expense.create`. Annulation (Admin/Superuser, motif) = mouvement inverse sur le même compte,
dépense marquée annulée (`cancelled_at/by`, motif), auditée `expense.cancel` ; une seule fois.
Catégories `expense_categories` (nom unique, actif) gérées par l'Admin ; jeu initial :
Loyer, Salaires, Carburant, Électricité / eau, Transport, Entretien, Fournitures, Taxes, Divers.

**Ajustements et banque manuelle** : Admin seulement, motif obligatoire, audités
(`treasury.adjust`, `treasury.bank_entry`), idempotents.

**Droits de lecture** : Admin = tout ; Superuser = coffres de ses dépôts + comptes bancaires
(soldes et journaux) ; Staff = rien (le message d'erreur d'ouverture de caisse suffit).

## API (sous `/api/v1`)
- `GET /treasury/accounts` — comptes visibles avec solde (+ `depot_code` pour les coffres).
- `POST /treasury/accounts` · `PATCH /treasury/accounts/{id}` — comptes bancaires (Admin).
- `GET /treasury/accounts/{id}/movements?from&to&type&limit&offset` — journal avec
  `user_name`, document lié (n° de caisse/dépense/transfert), solde après mouvement.
- `POST /treasury/transfers` — `{idempotency_key, from_account_id, to_account_id, amount, reference?, notes?}`.
- `POST /treasury/accounts/{id}/entries` — banque manuelle ou ajustement `{idempotency_key, kind: bank_in|bank_out|adjustment, amount (signé pour adjustment), reason}` (Admin).
- `GET|POST /expense-categories`, `PATCH /expense-categories/{id}` (écriture Admin).
- `POST /depots/{id}/expenses` · `GET /depots/{id}/expenses?category_id&q&from&to&status` ·
  `GET /expenses/{id}` · `POST /expenses/{id}/cancel`.
- `GET /depots/{id}/expenses/summary?from&to` — total par catégorie (défaut : mois courant,
  fuseau `BUSINESS_TIMEZONE`).

## Écrans
`/treasury` (ManagerOnly, navigation Pilotage « Trésorerie ») : onglets **Soldes** (cartes coffre
par dépôt + comptes bancaires, total ; « Verser à la banque », « Retirer de la banque »),
**Dépenses** (liste filtrée, total du mois par catégorie, « Nouvelle dépense », fiche avec
annulation), **Journal** (par compte). Réglages Admin : comptes bancaires, catégories,
ajustement / solde initial. Caisse : à l'ouverture, solde du coffre affiché pour les managers et
erreur claire si insuffisant ; retraits/apports annoncés « vers/depuis le coffre ».

## Mise en service
Après migration, tous les coffres valent 0 : l'Admin saisit le solde réel de chaque coffre
(hors espèces encore en caisse) et de chaque compte bancaire par un ajustement « Solde
initial ». Tant que ce n'est pas fait, une ouverture de caisse avec fond > 0 est refusée
(message invitant à saisir le solde du coffre) ; une ouverture avec fond 0 reste possible.

## Laissé au constructeur
Index, pagination, libellés, mise en page, découpage des composants.
