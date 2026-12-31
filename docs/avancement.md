# Avancement du projet GStock27 et feuille de route

État constaté le 2026-12-28, branche `feat/dashboard` (commit `90cdea2`).

## 0. Passe de stabilisation (2026-12-31)

Contrôles exécutés sur la base locale `gstock27` (PostgreSQL 18), sans toucher à la production :

| Contrôle | Commande | Résultat |
|---|---|---|
| Format backend | `cargo fmt --check` | OK |
| Lint backend | `cargo clippy --all-targets -- -D warnings` | OK |
| Tests backend | `cargo test` | 302 réussis, 0 échec, 59 suites |
| Lint frontend | `npm run lint` / `npx oxlint src` | OK |
| Tests frontend | `npm test` | 240 réussis (après correction du délai, voir ci-dessous) |
| Build frontend | `npm run build` | OK, PWA générée (18 entrées) |

### Défauts confirmés et corrigés
- `backend/src/main.rs` : préfixe parasite `http://localhost:5173/treasuryuse` sur la ligne `use gstock27_backend::{` ; le binaire ne compilait plus. Ligne ramenée à la version de HEAD.

### Défauts ouverts
- Aucun défaut bloquant ouvert dans les contrôles automatiques.

### Corrigé ensuite
- `frontend/src/pages/AccountingPage.test.tsx` : dépassement de délai de 5 s sous charge. Le test ne prend que 0,3 s seul ; délai explicite de 30 s ajouté (documenté dans le test). Suite frontend complète relancée : 240/240 réussis, lint OK.

### Non exécuté dans cette passe
- Test e2e Playwright (`npm run test:e2e`) : exige `E2E_DATABASE_URL` (base dédiée à créer) et `E2E_ADMIN_PASSWORD`, plus Chrome installé.
- Parcours fonctionnels listés dans la mission : la plupart sont couverts par les tests backend existants (concurrence stock, transferts, inventaires, consignes, factures PDF, devis, sync hors ligne, imports, comptabilité). Aucune nouvelle couverture n'a été ajoutée dans cette passe.
- Procédures d'installation Windows/Linux, sauvegarde et restauration sur base de test : non exécutées.
- Validation SYSCOHADA par un expert-comptable : à faire.
- Tests sur matériel réel (tablette, mobile, caisses simultanées, coupure réseau réelle) : à faire.

## 1. Rapport de contrôles

| Contrôle | Commande | Résultat |
|---|---|---|
| Format backend | `cargo fmt --check` | OK |
| Lint backend | `cargo clippy --all-targets -- -D warnings` | OK, 0 avertissement |
| Tests backend | `cargo test` | 301 réussis, 0 échec, 0 ignoré, 59 suites (tests d'intégration avec PostgreSQL local) |
| Lint frontend | `npm run lint` (oxlint) | OK, code de sortie 0 |
| Tests frontend | `npm test` (vitest) | 240 réussis sur 53 fichiers, 0 échec |
| Build frontend | `npm run build` (tsc + vite) | OK, PWA générée (18 entrées en cache) |

Constats dans le code :
- Aucun `#[ignore]` ni `TODO` dans `backend/src` et `frontend/src`.
- Aucun `unwrap()` hors tests dans le backend. Les `expect()` relevés sont dans des modules de test.

Non vérifié à ce jour :
- Scan DAST HawkScan.
- Parcours navigateur de bout en bout, et mode hors ligne sur de vrais postes ou téléphones.
- Paquet d'installation et restauration de sauvegarde (procédures documentées, non exécutées).
- Règles comptables SYSCOHADA, à valider par un expert-comptable.

**Niveau d'achèvement estimé : ~90 % du périmètre fonctionnel défini dans `CLAUDE.md`.** Le code et les tests sont en place. Restent la stabilisation, la validation en conditions réelles et le déploiement.

## 2. Feuille de route vers l'achèvement

### Phase 0 : stabiliser l'existant
1. Commiter et fusionner les modifications de `feat/dashboard` (fait pour les modifications en cours, à reprendre pour la PR).
2. Ouvrir la PR vers `main` avec les contrôles ci-dessus en CI.
3. Lancer le scan HawkScan sur la base de scan et corriger les vulnérabilités trouvées.

### Phase 1 : validation fonctionnelle
4. Parcours navigateur de bout en bout (Playwright) : vente, retour, avoir, devis → vente, facture PDF, inventaire, transfert, clôture de caisse.
5. Mode hors ligne : coupure réseau réelle, synchronisation, cas `rejected` et `price_mismatch`, sur un poste et un téléphone.
6. Imports (produits, clients, fournisseurs, stock, consignes) avec les modèles fournis, sur un fichier réel anonymisé.
7. Exports PDF et Excel contrôlés (en-têtes, devise, pagination).

### Phase 2 : finance et conformité
8. Revue comptable par un expert-comptable : plan de comptes, journaux, clôture de mois, compte 6588 pour les manquants, comptes 411/401 et codes tiers.
9. Test de clôture sur les données réelles d'un mois, avec contrôle de `/checks` (excédents, compte d'attente, écarts de tiers).
10. Revue de sécurité : RBAC par rôle et par dépôt, audit des actions sensibles, limites de taille des imports.

### Phase 3 : exploitation
11. Installation sur le PC du dépôt (`deploy\package.ps1`, `install-windows.ps1`) et, si besoin, serveur Linux (systemd + Caddy HTTPS).
12. Sauvegardes quotidiennes vérifiées, et exercice de restauration mensuel réalisé et documenté.
13. Supervision de base : journaux, espace disque, sauvegardes en échec.

### Phase 4 : pilote et livraison
14. Pilote en conditions réelles pendant au moins un mois (un vendeur, un gérant), avec un registre des anomalies.
15. Correction des anomalies du pilote, puis gel de version et release taguée.
16. Documentation utilisateur (caissier, gérant, administrateur) et formation.

### Critères de fin
- Les contrôles automatiques restent verts.
- HawkScan ne remonte aucune vulnérabilité ouverte.
- Le pilote tourne un mois sans anomalie bloquante.
- La clôture de mois est validée par le comptable.
- Une restauration de sauvegarde a été réalisée.
