# Reprise des données : import du catalogue et des soldes d'ouverture

Date : 2026-12-12 · Statut : validée (comptabilité : voie A)

## Intention

Démarrer un dépôt réel en quelques heures au lieu de jours de saisie, sans perdre ce qui existe
déjà chez le client : catalogue, stock et sa valeur, dettes des clients, dettes envers les
fournisseurs, emballages en circulation. Aujourd'hui rien ne s'importe (tout se saisit un par un)
et deux soldes sont même impossibles à reprendre à la main : `customer_ledger` n'accepte que
`sale_credit`/`payment`/`sale_cancel`/`sale_return`, `supplier_ledger` que `purchase`/`payment`.

## Objectifs

- Import par fichier **Excel (`.xlsx`) ou CSV** uniquement (décision utilisateur), un type de
  données par fichier, modèle téléchargeable dans les deux formats.
- Contrôle à blanc avant tout enregistrement : rapport ligne par ligne + totaux.
- Application tout-ou-rien, en une transaction, idempotente, auditée.
- Soldes d'ouverture tracés comme tels (type « reprise » / `opening`), jamais confondus avec une
  vente, un achat ou un inventaire.

## Non-objectifs

- Autres formats (ODS, JSON, XML…), import des historiques (ventes, achats, mouvements passés).
- Import d'utilisateurs, de dépôts, de prix d'achat prévisionnels, de commandes en cours.
- Synchronisation continue avec un autre logiciel : c'est une reprise de démarrage (le catalogue,
  lui, peut être réimporté pour mise à jour).

## Anti-objectifs (échec même si « ça marche »)

- Un fichier à moitié appliqué.
- Un solde d'ouverture créé deux fois (double clic, renvoi du même fichier, second fichier).
- Un montant arrondi ou altéré par la lecture Excel (flottants).
- Un facteur de conditionnement modifié sur un produit existant.
- Un stock ou une dette repris sur un produit/tiers qui a déjà de l'activité, ce qui fausserait
  CUMP et soldes.

## Contraintes du projet

- Montants exacts (`Decimal`, ≥ 0 sauf soldes tiers, 4 décimales max, `money::validate`), pas de
  `float` dans le métier. Les cellules numériques Excel sont des `f64` : conversion par la
  représentation décimale la plus courte (`f64` → texte → `Decimal`) puis validation (≤ 4
  décimales, sinon ligne rejetée) ; les cellules texte « 1 234,50 » / « 1234.50 » sont acceptées.
- Stock uniquement via `stock_service::add_stock` (verrous, `stock_value`, CUMP) ; dettes via
  `customer_repo::post_entry` / `purchase_repo::post_entry` sous verrou ; emballages via
  `container_service::apply_deltas`. Ordre des verrous inchangé (stock → tiers → emballages).
- `units_per_package` immuable ; une seule unité de base par produit (`is_base`, facteur 1).
- Admin uniquement, audit dans la même transaction, OpenAPI (`#[utoipa::path]`, `tests/openapi.rs`),
  SQL en littéraux, nouvelle migration (aucune modification des migrations appliquées).

## Approches considérées

1. **Import fichier côté serveur, contrôle puis application (retenue).** Le serveur lit le fichier
   (xlsx ou csv), valide tout, renvoie un rapport ; la même requête en mode « appliquer » rejoue la
   validation dans la transaction. Une seule source de vérité pour les règles, réutilisable par un
   futur client mobile/desktop.
2. Lecture du fichier dans le navigateur puis appels API existants un par un : pas de
   tout-ou-rien, pas d'endroit pour les soldes d'ouverture, règles dupliquées. Écartée.
3. Script d'administration hors application (SQL/CLI) : rapide à écrire mais réservé à un
   technicien, contourne services, verrous et audit. Écartée.

## Conception

### Types d'import (un fichier = un type)

| Type (`kind`) | Clé de rapprochement | Contenu | Solde d'ouverture |
|---|---|---|---|
| `products` | SKU + nom du conditionnement | une ligne par conditionnement : SKU, nom produit, catégorie (créée si absente), type produit/service, alcoolisé, conditionnement, unités par conditionnement, code-barres, prix détail, prix gros, vendable, achetable, composition emballages (facultative, `Casier:1;Bouteille:24`, emballages existants par nom) | — |
| `customers` | code client (obligatoire : auxiliaire 411) | nom, téléphone, adresse, plafond de crédit, **solde dû** (signé : négatif = avoir) | dette client |
| `suppliers` | code fournisseur (obligatoire : auxiliaire 401) | nom, téléphone, adresse, **solde dû** (signé) | dette fournisseur |
| `stock` | dépôt choisi à l'envoi + SKU + conditionnement | quantité (entier > 0), **coût unitaire** du conditionnement | stock valorisé |
| `containers` | dépôt choisi + type de détenteur (`depot`/`client`/`fournisseur`) + code + emballage | quantité (> 0) | vides au dépôt, détenus clients, dus fournisseurs |

- `products` est **réimportable** : produit/conditionnement existant mis à jour (nom, catégorie,
  prix, code-barres, indicateurs) ; facteur différent ou deuxième unité de base → ligne en erreur.
  Un produit nouveau doit avoir exactement une ligne de base (facteur 1) dans le fichier. Les
  changements de prix passent par le chemin existant (historique `packaging_price_history`).
- `customers`/`suppliers` : tiers existant (même code) → coordonnées et plafond mis à jour ; solde
  d'ouverture accepté seulement si le tiers n'a **aucune écriture** dans son grand livre (sinon
  erreur de ligne). `COMPTOIR` refusé. Code client/fournisseur soumis à la règle de clôture
  existante.
- `stock` : accepté pour un couple (dépôt, produit) **sans aucun mouvement de stock** ; plusieurs
  conditionnements d'un même produit autorisés dans le fichier. Services refusés.
- `containers` : accepté pour un couple (détenteur, emballage) sans mouvement antérieur.
- Dépôt du solde tiers (`depot_id` des grands livres) : le dépôt choisi à l'envoi.

### Fichiers

- `.xlsx` : première feuille lue ; ligne 1 = en-têtes (libellés français du modèle, insensibles à
  la casse et aux accents) ; lignes vides ignorées. `.csv` : UTF-8 (BOM toléré), séparateur `;`
  ou `,` détecté sur la ligne d'en-tête, guillemets standard.
- Taille max 5 Mio, 5 000 lignes de données ; caractère NUL refusé (cohérent avec `AppJson`).
- Oui/non : `oui`/`non`/`1`/`0`/`vrai`/`faux`.
- Modèles : `GET /imports/templates/{kind}?format=xlsx|csv` (générés avec `rust_xlsxwriter`
  pour xlsx, avec une ligne d'exemple et une feuille « Aide » décrivant chaque colonne).

### Déroulé (API)

`POST /imports/{kind}?mode=check|apply&depot_id=…&idempotency_key=…`, corps = fichier brut
(`Content-Type` xlsx ou `text/csv`), Admin.

- `check` : aucune écriture. Réponse : `{ rows, valid, errors: [{ line, column, code, message }],
  summary }` où `summary` = créations / mises à jour par type, valeur totale du stock, total des
  dettes clients et fournisseurs, quantités d'emballages, et `file_hash` (sha256).
- `apply` : rejoue exactement la validation dans la transaction ; s'il reste la moindre erreur →
  422 avec le même rapport, rien n'est écrit. Sinon application par lignes triées (produits par id
  pour les verrous de stock), `idempotency_repo::claim` (même clé + même fichier → même résultat,
  clé réutilisée avec un autre fichier → 409), audit `import.<kind>` (nombre de lignes, hash,
  totaux).

### Nouveaux types d'opérations (migration `0025_opening_balances.sql`)

- `stock_movements.movement_type` + `opening` (valeur = quantité × coût unitaire, via
  `add_stock(.., Valuation::PerPackage(coût))`).
- `customer_ledger.entry_type` + `opening` (montant ≠ 0, signé) ; idem `supplier_ledger`.
- `container_movements.movement_type` + `opening`.
- Référence commune : `reference_type = 'import'`, `reference_id` = id d'un en-tête
  `data_imports` (kind, dépôt, utilisateur, hash, totaux, date) pour retrouver une reprise.

### Comptabilité

**Décision utilisateur : voie A.** Sans traitement, la reprise fausserait le premier mois (stock
repris dans la variation D 31 / C 6031 = faux bénéfice ; dettes reprises absentes des auxiliaires
411/401 alors que `customers.balance` les porte → `party_mismatches` en alerte permanente). Ceci
étend la conception comptable (dont les à-nouveaux étaient hors périmètre) aux seuls soldes repris
par GStock27 ; les à-nouveaux d'exercice restent au comptable.

- Nouveau journal `AN`, généré par `accounting_service::draft` à la date (`created_at`, fuseau
  métier) de chaque reprise, une écriture par import (`data_imports`), code dépôt par ligne :
  D 31 (stock repris) ; 411 + auxiliaire code client (débit si dette, crédit si avoir) ;
  401 + auxiliaire code fournisseur (crédit si dette, débit si avance) ; trésorerie (voir
  ci-dessous) ; contrepartie unique sur le nouveau rôle `OpeningBalance` (compte par défaut 4719
  « Reprise des soldes d'ouverture », modifiable dans le plan comme les autres rôles), que le
  comptable solde dans son logiciel. Écriture équilibrée, un seul montant > 0 par ligne
  (`check_balanced`), numérotée à la clôture comme les autres journaux ; ordre du brouillard :
  `AN` avant VE, AC, CA, BQ, OD à horodatage égal.
- Mouvements de stock `opening` exclus de la variation de stock mensuelle (OD).
- Emballages : quantités seulement, aucune écriture (comme aujourd'hui).
- Trésorerie : nouveau type d'écriture Admin `opening` sur `POST /treasury/accounts/{id}/entries`
  (montant > 0, accepté seulement si le compte n'a aucun mouvement, motif facultatif, idempotent,
  audité) → D compte de trésorerie / C `OpeningBalance` dans le journal `AN`. L'ajustement
  existant reste inchangé (compte d'attente).
- Contrôles (`/accounting/checks`) : solde du compte `OpeningBalance` affiché comme point à
  vérifier tant qu'il n'est pas nul.

### Interface

Page Admin « Reprise des données » : choix du type (et du dépôt pour stock, emballages et soldes),
téléchargement du modèle (Excel ou CSV), dépôt du fichier → tableau des erreurs (ligne, colonne,
message) et récapitulatif → bouton « Appliquer » actif seulement sans erreur, avec confirmation
reprenant les totaux. Historique des reprises (`data_imports`).

## Décisions laissées au constructeur

- Crates de lecture (`calamine` pour xlsx, `csv`), structure interne des parseurs.
- Codes d'erreur précis, libellés exacts des colonnes du modèle (en français, stables).
- Découpage des modules (`import_service` par type ou un service par type).

## Tests attendus

Par type : fichier valide (check puis apply), erreurs de ligne (rapport exact, rien écrit),
réimport `products` (mise à jour sans doublon, facteur modifié refusé), solde refusé sur tiers ou
produit déjà actif, idempotence (même clé), montants Excel décimaux exacts, CSV `;` et `,`,
fichier trop gros, rôle non Admin refusé ; comptabilité : écriture `AN` équilibrée par import,
stock repris absent de la variation OD, `party_mismatches` vide après reprise, reprise de
trésorerie `opening` dans `AN`, clôture du premier mois avec `AN`.
