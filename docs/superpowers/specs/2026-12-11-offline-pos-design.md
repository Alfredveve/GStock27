# Caisse hors ligne — conception

Date : 2026-12-11 · Statut : à valider

## Intention

Au dépôt, une coupure (Internet, Wi-Fi, serveur) ne doit pas arrêter le comptoir : la caisse
continue de vendre, garde les ventes sur l'appareil et les envoie au serveur dès le retour du
réseau, sans doublon ni perte silencieuse. Les chiffres doivent rester fidèles à ce qui s'est
réellement passé (marchandise partie, argent encaissé), quitte à signaler au gérant ce qui est
à régulariser.

Hypothèses données : coupures de **moins d'une journée**, **3 caisses** au plus en même temps,
client **web** uniquement aujourd'hui (Desktop/Mobile plus tard, même protocole).

## Objectifs

- Vente au comptoir hors ligne : paiements espèces, Mobile Money, carte, virement ; client
  anonyme ou connu (vides rendus) ; remises Admin/Superuser comme aujourd'hui.
- Consultation hors ligne du catalogue, des prix, des emballages, du stock connu et des clients.
- Envoi groupé des ventes à la reconnexion avec un résultat **par vente** (appliquée, appliquée
  avec stock manquant, rejetée) affiché à l'utilisateur.
- Stock insuffisant à la synchronisation : vente **acceptée**, stock **négatif**, produit et
  vente signalés **à régulariser** (décision : option A).
- Indicateur d'état permanent : « En ligne », « Hors ligne — N ventes en attente »,
  « Synchronisation… ».

## Hors périmètre

- Toute autre opération hors ligne : vente à **crédit**, règlements clients, achats, réceptions,
  ajustements, transferts, inventaires, ouverture/clôture de caisse, devis, factures, retours,
  annulations (connexion obligatoire).
- Applications Desktop/Mobile (SQLite) : même protocole, plus tard.
- Synchronisation incrémentale par curseur (`/sync/pull?since_cursor`) : l'instantané complet
  suffit à cette échelle ; le curseur pourra être ajouté sans changer l'envoi.
- Résolution automatique des écarts : le gérant régularise avec les outils existants.

## Anti-objectifs (échec même si « ça marche »)

- Une vente encaissée qui disparaît ou est comptée deux fois.
- Une caisse qui ne colle plus aux espèces (prix recalculé côté serveur après coup).
- Un appareil qui peut imposer un prix arbitraire via l'envoi hors ligne.
- Un utilisateur qui fait passer des ventes au nom d'un autre vendeur.

## Approches considérées

| | Principe | Pour | Contre |
|---|---|---|---|
| A | `push` par lots + `pull` incrémental par curseur serveur (séquence + déclencheurs sur chaque table, suppressions tracées) | Prêt pour gros catalogues et clients natifs | Le plus lourd ; piège des transactions validées en retard |
| **B (retenue)** | Même `push` ; récupération par **instantané complet** du dépôt (empreinte, 304 si inchangé) | Toujours cohérent, simple, suffisant pour quelques centaines de produits et 3 caisses ; évolutif vers A | Ne tiendrait pas des dizaines de milliers de produits |
| C | Rejeu des requêtes HTTP par le Service Worker | Peu de code | Pas de statut par vente ; l'API refuse le stock négatif ; écartée |

## Conception

### 1. Serveur — instantané

`GET /api/v1/depots/{depot_id}/sync/snapshot` (tout utilisateur ayant accès au dépôt) :

- Contenu : dépôt (code, nom) ; produits actifs avec conditionnements actifs (facteur, `is_base`,
  `price_retail`, `price_wholesale`), composition en emballages et prix de consigne ; soldes de
  stock par conditionnement et total en unité de base ; clients actifs (id, code, nom,
  téléphone, emballages détenus) ; session de caisse ouverte de l'utilisateur (id) ; rôle de
  l'utilisateur ; `generated_at` (heure serveur).
- Pas de coût, de CUMP, de plafond ni de solde client (inutiles à la caisse, et l'instantané est
  conservé sur l'appareil).
- `ETag` = empreinte du contenu ; `If-None-Match` → `304`. `Cache-Control: no-store`.

### 2. Serveur — envoi

`POST /api/v1/depots/{depot_id}/sync/push` :

```json
{ "operations": [ {
    "operation_id": "<UUIDv7 généré par l'appareil>",
    "kind": "sale",
    "client_created_at": "2026-12-11T10:42:05Z",
    "offline_ref": "HL-CAISSE2-0007",
    "sale": { "price_type": "retail", "customer_id": null,
              "lines": [ { "packaging_id": "…", "quantity": 2, "discount": null,
                           "unit_price": "1500" } ],
              "payments": [ { "method": "cash", "amount": "3500", "reference": null } ],
              "containers_returned": [], "notes": null } } ] }
```

- 1 à 50 opérations par appel, traitées **dans l'ordre**, chacune dans **sa propre transaction**
  (une vente rejetée ne bloque pas les suivantes).
- Réponse `200` avec un résultat par opération :
  `{ operation_id, status: "applied" | "applied_with_shortage" | "rejected", sale_id?, number?,
  shortages?: [{ product_id, packaging_id, missing_base }], price_mismatches?: [...],
  error?: { code, message, retryable } }`.
- **Idempotence** : `operation_id` = clé d'idempotence de la vente, même portée que
  `POST /sales` (`sale.create`). Une vente tentée en ligne (réponse perdue) puis mise en file
  avec la même clé renvoie la vente déjà créée. `idempotency_repo::claim` compare aussi la
  requête stockée : stocker la forme canonique de la vente (champs de `CreateSale`, sans
  métadonnées hors ligne) dans les deux chemins pour que les deux correspondent.
- Le vendeur est **toujours l'utilisateur authentifié** de l'appel ; seul lui peut envoyer ses
  ventes (pas de champ vendeur dans l'opération).
- Rejets (vente conservée sur l'appareil, affichée au gérant) :
  - paiement `credit` → `rejected` (`CREDIT_OFFLINE_FORBIDDEN`, non relançable) ;
  - aucune session de caisse ouverte pour le vendeur → `rejected`
    (`CASH_SESSION_REQUIRED`, **relançable** après ouverture d'une session) ;
  - remise sans rôle Admin/Superuser au moment de l'envoi → `rejected` ;
  - prix non reconnu (voir §4) → `rejected` (`PRICE_UNKNOWN`) ;
  - produit/conditionnement/client supprimé ou inactif → `rejected`.
- Erreur d'authentification (401) : l'appareil garde la file et la renvoie après reconnexion du
  même utilisateur.

Implémentation : `sale_service::create_inner` reçoit un mode « hors ligne » (prix fournis
vérifiés, stock négatif autorisé, `offline_ref`, `client_created_at`) ; le reste du chemin
(numéro `document_counters`, lignes au coût, paiements, emballages, caisse) est inchangé.

### 3. Stock négatif (option A)

- Seules les ventes du mode hors ligne peuvent rendre le stock négatif. Une vente en ligne garde
  la règle actuelle (`400 InsufficientStock`).
- `remove_stock` en mode « autoriser le manque » : déconditionnement automatique d'abord
  (`unpack::plan` sur ce qui existe), puis le reliquat manquant rend négatif le solde **du
  conditionnement vendu**.
- **Coût du manque** (proposition) : partie couverte au CUMP comme aujourd'hui ; partie manquante
  au **dernier CUMP connu** du produit (nouvelle colonne `stock_items.last_avg_cost`, mise à jour à
  chaque mouvement tant que la quantité est positive ; 0 si jamais connu). La valeur du stock
  devient négative de façon cohérente ; la prochaine entrée la ramène et le CUMP se recalcule
  (`stock_value / quantity_base` quand la quantité redevient positive).
- **Entrées sur un stock négatif** (`add_stock`, et donc achats, réceptions, transferts entrants,
  ajustements, annulations, retours remis en stock) : si un conditionnement est négatif après
  l'entrée, déconditionner automatiquement le plus petit conditionnement supérieur disponible
  pour le ramener à ≥ 0 (même mécanique que la sortie). `Valuation::CurrentAverage` sur stock
  négatif utilise `last_avg_cost`.
- **À régulariser** = calculé, sans indicateur à maintenir : produit dont `quantity_base < 0` dans
  un dépôt. Levé automatiquement dès que le stock redevient ≥ 0.
- Migration : assouplir `stock_items.quantity_base >= 0`, `stock_value >= 0`,
  `stock_items_empty_has_no_value` (autoriser `quantity_base < 0` avec `stock_value <= 0`) et le
  `CHECK quantity >= 0` des soldes par conditionnement ; vérifier les autres contraintes et
  lectures qui supposent un stock positif (`inventory_lines.expected_quantity >= 0`, vues,
  exports, `is_low`, tableau de bord) et les adapter.
- Lignes de vente : `sale_lines.shortage_base BIGINT NOT NULL DEFAULT 0` (unités de base vendues
  sans stock).

### 4. Prix hors ligne

- L'appareil envoie le prix unitaire affiché (`unit_price`). Le serveur l'accepte s'il est égal
  au prix catalogue actuel du conditionnement pour le type de prix, **ou** à un prix que ce
  conditionnement a eu dans les **36 dernières heures** (coupure < 1 jour + marge).
- Historique : table `packaging_price_history (packaging_id, price_type, price, valid_from,
  valid_to)` alimentée par déclencheur sur la modification de `price_retail` / `price_wholesale`.
- Prix accepté mais différent du prix actuel → vente appliquée avec le **prix réellement payé**,
  ligne marquée `sale_lines.price_mismatch = true`, listée au gérant.
- Prix inconnu (ni actuel ni dans la fenêtre) → `rejected` (`PRICE_UNKNOWN`) : protège contre un
  prix arbitraire envoyé par un appareil.
- Ventes en ligne : inchangées (prix toujours lus au catalogue côté serveur).

### 5. Ventes : traçabilité

- `sales.offline_ref TEXT` (unique par dépôt quand présent), `sales.client_created_at
  TIMESTAMPTZ`, `sales.is_offline BOOLEAN NOT NULL DEFAULT false`. L'ordre officiel et la date
  comptable restent ceux du serveur (`created_at` à l'application) ; `client_created_at` est
  informatif (audit, ticket).
- Le numéro définitif `{code_dépôt}-V{année}-{seq:06}` est attribué à l'application ; le ticket
  imprimé hors ligne porte `offline_ref`. La fiche vente et l'historique affichent les deux et
  permettent de chercher par `offline_ref`.
- Audit : `sale.offline_sync` par vente appliquée (manques et écarts de prix dans les détails).

### 6. Interface web

- **Application installable** : Service Worker (précache de l'application, mise à jour au
  prochain chargement) via `vite-plugin-pwa` ; manifeste (nom, icônes). Le Service Worker ne met
  **pas** en cache les réponses `/api` (les données passent par l'instantané).
- **Stockage local** : IndexedDB (bibliothèque `idb`), par utilisateur et par dépôt :
  instantané (+ ETag), file d'envoi (`outbox`), compteur `offline_ref` de l'appareil.
  Identifiant et libellé d'appareil : voir « Session sur le poste de caisse » ci-dessous.
- **Données de la caisse** : la grille, les prix, le stock affiché et la recherche client lisent
  l'instantané (une seule source, en ligne comme hors ligne) ; rafraîchi au démarrage, à la
  reconnexion, après chaque vente envoyée et toutes les 2 minutes en ligne.
- **Encaissement** : en ligne → `POST /sales` comme aujourd'hui (règles serveur strictes). Hors
  ligne, ou échec réseau / 502 / 503 / 504 / délai dépassé → la vente part dans la file avec la
  **même clé**, ticket provisoire imprimé (`offline_ref`, mention « vente hors ligne »). Crédit
  désactivé hors ligne (bouton grisé, explication).
- **Envoi** : à la reconnexion et périodiquement ; lots de 50 ; nouvel essai à délai croissant
  (2 s, 4 s, 8 s… plafond 5 min) sur erreur réseau/5xx ; un seul onglet envoie à la fois
  (`navigator.locks`). Résultats : `applied` → retiré de la file ; `applied_with_shortage` →
  retiré + notification ; `rejected` relançable → reste en file avec le motif ; `rejected`
  définitif → déplacé dans « Ventes à traiter » (visible du vendeur et du gérant, avec le
  détail pour régularisation manuelle).
- **401 pendant l'envoi** : ne vide jamais la file ; reconnexion du même utilisateur puis envoi.
  `lib/api.ts` : la déconnexion forcée sur 401 conserve IndexedDB.
- **Garde-fous** : déconnexion et clôture de caisse bloquées tant que la file n'est pas vide
  (message « N ventes en attente d'envoi ») ; changement de dépôt bloqué de même.
- **Indicateur** dans l'en-tête : En ligne / Hors ligne — N en attente / Synchronisation… ;
  ventes à traiter mises en évidence.
- **Gérant** : écran Stock, filtre « À régulariser » (stock négatif) ; tableau de bord : compteur
  à régulariser ; fiche vente : « Vendue hors ligne (HL-…) », manques et écarts de prix.
- **Données locales** : effacées à la déconnexion (après envoi complet) ; pas de coûts ni de
  soldes clients en local.
- **Session sur le poste de caisse** (décision : option B) : un appareil déclaré « poste de
  caisse » (réglage local de l'appareil, activé par un Admin/Superuser connecté sur ce poste ;
  identifiant et libellé d'appareil, ex. `CAISSE2`, servant aussi à `offline_ref`) conserve la
  session en `localStorage` : elle survit à la fermeture du navigateur et au redémarrage, jusqu'à
  son expiration (`JWT_TTL_MINUTES`, 8 h) ou à une déconnexion explicite (bouton « Fin de
  service » mis en avant). Les autres appareils gardent `sessionStorage` (comportement actuel).
  Jeton expiré pendant une coupure : la caisse **continue de vendre hors ligne** (rien à
  vérifier côté serveur) ; la file est envoyée après reconnexion du même utilisateur.

### 7. Prérequis d'exploitation

Le Service Worker exige un contexte sécurisé : HTTPS sur le réseau local (Caddy `tls internal`,
`docs/deploiement.md`) ou `localhost`. Sans HTTPS, l'application fonctionne en ligne et affiche
que le mode hors ligne est indisponible. Mettre à jour `docs/deploiement.md` en conséquence.

## Tests attendus

- Serveur (intégration) : push appliqué ; rejeu idempotent (même `operation_id`, et vente tentée
  en ligne puis rejouée) ; stock insuffisant → négatif + `shortage_base` + coût au dernier CUMP ;
  entrée suivante qui ramène à ≥ 0 avec déconditionnement ; crédit rejeté ; session fermée →
  rejet relançable ; prix ancien dans la fenêtre → appliqué + `price_mismatch` ; prix arbitraire
  → rejet ; vente en ligne toujours refusée sur stock insuffisant ; annulation et retour d'une
  vente hors ligne ; ordre de traitement et isolation des transactions dans un lot ; snapshot
  (contenu, 304, droits).
- Unitaires : `unpack` avec manque autorisé et recouvrement à l'entrée.
- Interface : file d'envoi (statuts, délais, verrou), bascule en ligne/hors ligne à
  l'encaissement, blocage déconnexion/clôture, indicateur, session persistante seulement sur un
  poste de caisse.

## Décidé avec l'utilisateur

- Vente au comptoir seule hors ligne ; jamais de crédit hors ligne.
- Stock insuffisant à la synchronisation : accepter, stock négatif, signaler à régulariser.
- Approche B (instantané complet + envoi par lots avec statut par vente).
- Coupures < 1 jour, 3 caisses maximum.
- Session conservée sur le poste de caisse (`localStorage`, 8 h, « Fin de service »), pas sur
  les autres appareils.

## Choix proposés par Claude (à vérifier)

- Prix hors ligne accepté s'il est actuel ou en vigueur dans les 36 dernières heures
  (historique des prix), sinon rejet.
- Coût de la partie vendue sans stock = dernier CUMP connu ; déconditionnement automatique à
  l'entrée sur stock négatif.
- Session de caisse fermée entre-temps → rejet relançable, vente conservée.
- La caisse lit toujours l'instantané (rafraîchi toutes les 2 min en ligne) ; vente en ligne
  toujours stricte sur le stock.
- Déconnexion, clôture et changement de dépôt bloqués tant que la file n'est pas vide.
- HTTPS requis pour le hors ligne ; sinon fonctionnement en ligne seulement.

## Laissé au développeur

Découpage en modules et noms internes, structure exacte du JSON de l'instantané, empreinte de
l'ETag, détails de l'interface (emplacements, libellés), stratégie de mise à jour du Service
Worker, ordre des tâches.
