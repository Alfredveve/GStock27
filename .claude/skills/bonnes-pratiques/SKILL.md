---
name: bonnes-pratiques
description: Utiliser pour écrire ou modifier du code GStock27 : endpoint ou service de l'API Rust (axum, sqlx, utoipa, rust_decimal), erreur d'emprunt ou de lifetime, sécurité du code, travail avec des sous-agents, correction et vérification des tests, migration PostgreSQL, hook TanStack Query, formulaire ou écran React, classes Tailwind. Aussi pour relire une modification avant de la rendre, ou quand on demande « les bonnes pratiques », « comment ajouter un endpoint / un écran », « le bon modèle à suivre ».
---

# Bonnes pratiques — API Rust, React, Tailwind (GStock27)

Les règles métier (stock, caisse, ventes, comptabilité…) sont dans `CLAUDE.md` (racine) et `frontend/CLAUDE.md`. Ici : **comment écrire le code**, avec un modèle réel à recopier pour chaque couche.

**Principe :** toujours partir d'un module existant du même genre et l'imiter. Le modèle de référence est la dépense (`expense`), du handler jusqu'au formulaire : il couvre droits, validation, transaction, idempotence, numérotation, audit, idempotence côté client et pied de formulaire.

## Où lire

| Je touche à… | Lire |
|---|---|
| handler, service, repository, DTO, migration, test d'intégration, ownership/emprunts/lifetimes, sécurité, sous-agents, vérification des tests | [rust-api.md](rust-api.md) |
| hook de requête, mutation, formulaire, écran, test vitest | [react.md](react.md) |
| classes, couleurs, cartes, tableaux, formulaires, mobile | [tailwind.md](tailwind.md) (disposition détaillée : compétence `ui-layout`) |

## Fichiers modèles

| Couche | Modèle |
|---|---|
| Route | `backend/src/routes/mod.rs` (seul endroit avec `.route(`) |
| Handler | `backend/src/handlers/expenses.rs` |
| Service (écriture complète) | `backend/src/services/expense_service.rs::create` |
| Repository | `backend/src/repositories/expense_repo.rs` |
| Test d'intégration | `backend/tests/expenses.rs` (`Ctx`, `#[sqlx::test]`) |
| Hooks | `frontend/src/api/queries.ts` (`useExpenses`, `useCreateExpense`) |
| Charge utile + validation | `frontend/src/features/treasury/treasury.ts::expensePayload` (+ `treasury.test.ts`) |
| Formulaire | `frontend/src/features/treasury/ExpenseForm.tsx` |
| Liste | `frontend/src/components/DataTable.tsx` (utilisé par `pages/SalesPage.tsx`) |
| Liste filtrée + détail en feuille | `frontend/src/pages/AuditPage.tsx` (`Chips`, `DataTable` + `onRowClick`, `Sheet`) |
| Lecture multi-dépôts | `GET /stock/activity` : `stock_service::activity` → `stock_repo::recent_activity` (Admin = tous les dépôts actifs, sinon `user_depots`) |

## Avant de rendre la main

1. Backend modifié : `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` ; route ajoutée ou changée → `cargo run --bin openapi > openapi.json` (sinon `tests/openapi.rs` échoue). Si `target/` est verrouillé par le serveur de dev de l'utilisateur (« Accès refusé », os error 5) : ne pas l'arrêter, compiler dans un dossier séparé (`CARGO_TARGET_DIR=<dossier temporaire>`).
2. Frontend modifié : `npm run build`, `npm run lint`, `npx vitest run` ; écran modifié → contrôle visuel à 1440 px et 390 px **sur la base de scan** (instance 8082 lancée avec `backend/.env.scan`, jamais la base de travail), données de test créées pour l'occasion puis annulées par l'opération inverse.
3. Fichiers en LF (`git ls-files --eol -m | grep crlf` vide) ; écrire depuis Python avec `newline=''`.
4. Arrêter les serveurs qu'on a lancés (par identifiant de tâche/processus), supprimer les fichiers de session temporaires, puis `graphify update .`
5. Pas de commit sans demande explicite ; « commiter si tout passe » = relancer les tests **juste avant** le commit (un fichier a pu changer depuis le dernier passage).
6. Route d'API ajoutée ou modifiée → scan HawkScan (`stackhawk.yml`, instance de scan, `python backend/scripts/seed_scan.py --har` pour inclure la nouvelle lecture) ; changement purement visuel : pas de scan, le dire.

## Erreurs fréquentes

| Erreur | Correct |
|---|---|
| `axum::Json` / `Query` en entrée | `AppJson` / `AppQuery` (`crate::extract`) |
| `format!` dans une requête SQL | littéral `&'static str` + `.bind()` (sqlx 0.9) |
| montant en `f64` ou `number` | `Decimal` côté Rust ; chaîne + `lib/money.ts` côté React |
| écriture sans transaction ou audit hors transaction | `state.db.begin()` … `audit_repo::insert(&mut tx, …)` … `tx.commit()` |
| modifier une migration appliquée | nouvelle migration `NNNN_…sql` |
| `fetch` direct dans un composant | hook dans `api/queries.ts` via `lib/api.ts` |
| clé d'idempotence fixe pour tout le formulaire | nouvelle clé à chaque modification de saisie |
| nouvelle couleur Tailwind (`bg-[#…]`, `blue-*`) | palette existante (`brand-*`, `slate-*`, états `red/amber/emerald`) |
| `<button>` sans `type` dans un formulaire | `Button` (défaut `type="button"`), soumission `type="submit"` |
| montant affiché sans devise, ou devise ajoutée à la main | `formatMoney` (ajoute le libellé du store) ; `formatAmount` si le libellé est déjà ailleurs |
| `<input inputMode="decimal">` brut pour un montant | `MoneyInput` (`components/MoneyInput.tsx`) ou `Field` du catalogue |
| colonne de montants d'un export sans devise | `Table { currency: Some(label), … }` (`export_service::column_header`) |
| nouveau code d'action d'audit ou type d'élément | libellé dans `features/audit/audit.ts` (`ACTION_LABEL`, `ENTITY_LABEL`, `CATEGORIES`) |
| effet de bord pendant le rendu (`localStorage`, `Date.now()`, mutation) | `useEffect` ; lint `react(purity)` le signale |
| dates ISO comparées comme du texte | `Date.parse(a) - Date.parse(b)` (`Z` ≠ `+00:00`, microsecondes) |
| clé d'idempotence de test trop courte | 8 à 100 caractères (`"activity-1"`, pas `"act-1"`) |
