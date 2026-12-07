# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 0. Commandes
- **Base dev :** PostgreSQL 18 installé localement (pas de Docker). Copier `backend/.env.example` en `backend/.env` et ajuster `DATABASE_URL`.
- **Backend (`cd backend`) :** `cargo run` (port par défaut 8081 ; 8080 est occupé sur ce poste) (applique les migrations `migrations/` au démarrage via `sqlx::migrate!`) · `cargo test` · test unique : `cargo test <nom_du_test>` · `cargo clippy --all-targets -- -D warnings` · `cargo fmt`. Les tests d'intégration (`tests/`) passent le routeur via `tower::ServiceExt::oneshot` avec `routes::router(AppState)`.
- **Migrations :** `backend/migrations/NNNN_description.sql`, embarquées à la compilation (`build.rs` force la recompilation). Ne jamais modifier une migration appliquée (checksum sqlx) → nouvelle migration. Fins de ligne LF imposées par `.gitattributes` (sinon checksum différent sous Windows).
- **Auth (backend) :** handlers protégés = extracteur `AuthUser` (`middleware/auth.rs`) puis `auth.require_role(&[..])` / `auth.ensure_depot_access(&state, depot_id)`. Le JWT ne porte que `sub` : rôle/statut relus en base à chaque requête. Corps JSON entrants via `extract::AppJson` (pas `axum::Json`) pour l'erreur uniforme. Écritures sensibles : `audit_repo::insert` dans la même transaction. sqlx 0.9 : SQL en littéraux `&'static str` uniquement (pas de `format!`).
- **Montants :** colonnes `NUMERIC` sans précision (pas d'arrondi silencieux) ; en JSON, chaînes uniquement via `dto::common::money` (`opt`/`patch` refusent les nombres JSON) et `money::validate` (≥ 0, 4 décimales max, rejet sinon). Conditionnements : facteur `units_per_package` vers l'unité de base (`is_base`, facteur 1), immuable après création.
- **Stock :** toute écriture passe par `stock_service::add_stock` / `remove_stock` dans une transaction (verrou `FOR UPDATE` sur `stock_items`, mouvements journalisés, déconditionnement auto via `services/unpack.rs`). Stock physique par conditionnement (`stock_balances`), total en unité de base et `stock_value` exacte dans `stock_items` ; CUMP = `stock_value / quantity_base` calculé à la lecture. Opérations offline : `idempotency_repo::claim` dans la même transaction.
- **Ventes :** `sale_service::create` = une transaction (idempotence → numéro `document_counters` → `remove_stock` par produit trié → lignes avec `cost_amount` au CUMP → paiements). Prix toujours issus du catalogue (pas de prix libre) ; remises Admin/Superuser ; monnaie rendue uniquement sur espèces. Numéro : `{code_dépôt}-V{année}-{seq:06}`. Annulation (`sale_service::cancel`, Admin/Superuser, auditée) : `add_stock(.., Valuation::Total(cost_amount))` = retour au coût d'origine exact, dans le conditionnement vendu.
- **Caisse :** une session ouverte max par utilisateur (`cash_sessions`), mouvements d'espèces append-only (`cash_movements`, signés), espèces attendues = Σ mouvements. Ventes : espèces nettes (espèces − monnaie) → `cash_service::record_sale` sur la session du vendeur (sinon 400 `CASH_SESSION_REQUIRED`). Annulation : `record_refund` depuis la session de l'annulateur. Apports/retraits/clôture audités.
- **Clients / crédit :** `customers.balance` = Σ `customer_ledger` (append-only, + dette / − règlement ou annulation ; négatif = avoir), modifié uniquement via `customer_repo::post_entry` sous verrou client. Paiement `credit` → `customer_id` requis, `balance + crédit ≤ credit_limit` (sinon 400 `CREDIT_LIMIT_EXCEEDED`). Plafond/activation Admin/Superuser, audités. Règlement ≤ solde dû, idempotent, espèces → caisse. Ordre des verrous : stock → client → caisse.
- **Fournisseurs / achats :** `purchase_service::create` (Admin/Superuser) = une transaction (idempotence → numéro `{code_dépôt}-A{année}-{seq:06}` → `add_stock(.., Valuation::PerPackage(coût))` par produit trié → grand livre `supplier_ledger` (+ total, − paiements) → espèces via `cash_service::record_supplier_payment`). Σ paiements ≤ total, pas de `credit` ; reste dû = dette (`suppliers.balance`, modifié uniquement via `purchase_repo::post_entry` sous verrou). Règlements ultérieurs ≤ solde dû, idempotents, audités. Ordre des verrous : stock → fournisseur → caisse.
- **Transferts :** `transfer_service::create` (Admin/Superuser, accès aux deux dépôts) = transfert immédiat en une transaction : `remove_stock` à la source (déconditionnement, valeur au CUMP) puis `add_stock(.., Valuation::Total(valeur sortie))` à destination dans le même conditionnement → valeur globale conservée. Verrous par produit trié, puis les deux dépôts par id croissant (pas d'interblocage A→B / B→A). Numéro `{code_source}-T{année}-{seq:06}`, idempotent, audité. Visible depuis source ou destination.
- **Inventaires :** un seul ouvert par dépôt (index unique partiel). Ouverture/validation/annulation Admin/Superuser (validation et annulation auditées) ; comptage `PUT /inventories/{id}/counts` par tout utilisateur du dépôt, qui fige `expected_quantity` = solde courant du conditionnement à la saisie. Validation = écart compté − figé appliqué au stock courant (mouvements `inventory`), par produit trié : surplus d'abord (`unit_cost` saisi sinon CUMP) puis manquants au CUMP. Conditionnements non comptés inchangés.
- **Tests DB :** `tests/crud.rs` utilise `#[sqlx::test]` (base jetable par test, migrations auto, `DATABASE_URL` lu depuis `.env`, rôle autorisé à créer des bases). `tests/api.rs` tourne sans base.
- **Frontend (`cd frontend`, non encore créé) :** `npm run dev` · `npm run build` · `npm run lint` · test unique : `npx vitest run <fichier>`.

## 1. Contexte & Architecture
**GStock27** : logiciel de gestion commerciale multi-clients (Web, Mobile, Desktop) pour dépôt de boissons (alcoolisées et non alcoolisées).
- **Monorepo :**
  - `/backend` : API REST/JSON versionnée (`/api/v1`) en Rust (`axum`, `tokio`, `sqlx`, `jsonwebtoken`, `rust_decimal`, `serde`, `thiserror`). Base : `PostgreSQL` uniquement (dev en local et prod) — pas de SQLite (pas de `NUMERIC` exact, et les macros `sqlx::query!` sont liées à un seul moteur).
  - `/frontend` : SPA responsive (`React 19`, `TypeScript`, `Tailwind CSS 4`, `Radix UI`, `Zustand`, `TanStack Query v5`, `Recharts`, `Lucide React`).
- **Couches Backend strictes :** `routes/` -> `handlers/` -> `services/` -> `repositories/` -> `models/` + `dto/`, `middleware/`, `errors/`, `config/`.

## 2. Règles Métier Critiques
- **Conditionnements & Unités :** hiérarchie paramétrable par produit (`1 carton = 12 bouteilles`, `1 casier = 24 bouteilles`, `1 pack = 6 canettes`, etc.). Stock consolidé en unité de base + affichage multi-conditionnements.
- **Décomposition atomique :** si le stock détail est insuffisant lors d'une vente mais qu'un conditionnement supérieur est disponible, déconditionner automatiquement dans la même transaction SQL, avec verrouillage des lignes de stock (`SELECT … FOR UPDATE`) pour éviter la survente entre POS concurrents ; rejeter (HTTP 400) si stock global insuffisant.
- **Consignes / Emballages :** suivi séparé des casiers et bouteilles consignés (entrées, sorties, soldes clients/fournisseurs).
- **Précision financière stricte :** `rust_decimal` / `NUMERIC` partout (prix gros/détail, CUMP, marges, remises, commissions vendeurs, caisse, trésorerie, créances/dettes). **Aucun `float`, aucun arrondi intermédiaire.**
- **Multi-POS & Offline-ready :** isolation/filtrage par magasin/dépôt, endpoints idempotents (`idempotency_key`), pagination et horodatage (`updated_at`) pour synchronisation Web/Mobile/Desktop.
- **Sécurité RBAC :** authentification JWT, rôles `Admin`, `Superuser`, `Staff` avec contrôle d'accès par dépôt et journal d'audit sur actions sensibles (annulations, retours, ajustements de stock/caisse).

## 3. Périmètre Fonctionnel
- **Stock & Achats :** produits/services, conditionnements, dépôts/magasins, seuils d'alerte, transferts, inventaires, fournisseurs, commandes, réceptions.
- **Ventes & Commercial :** POS ventes rapides, devis, facturation, livraisons, retours/remboursements, clients, promotions & fidélité, vendeurs & commissions.
- **Finance & Pilotage :** caisse, trésorerie, créances & dettes, comptabilité (CUMP/marges), tableau de bord, rapports & statistiques, exports (PDF/Excel), sauvegardes.

## 4. Conventions Code & Économie de Tokens
- **Rust :** zéro `.unwrap()`/`.expect()` en code métier ; erreurs typées (`AppError` -> réponse HTTP JSON uniforme) ; transactions SQL (`sqlx::Transaction`) obligatoires sur toute écriture stock/caisse/facture.
- **Frontend :** composants modulaires, appels API centralisés via TanStack Query, états UI/panier POS dans Zustand, mobile-first pour caisse rapide.
- **Comportement Claude Code :**
  1. Toujours inspecter les fichiers existants avant création/modification.
  2. Travailler par étapes courtes (un module ou endpoint à la fois).
  3. Réponses ultra-concises : lister uniquement les fichiers modifiés/créés, les commandes de test exécutées et la prochaine étape. Ne jamais répéter ce fichier.