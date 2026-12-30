---
name: ui-layout
description: Refonte de la disposition de l'interface web GStock27 (barre latérale, en-tête, cartes, grilles KPI, tableaux, formulaires, onglets, modales) sans toucher à la palette. Utiliser pour réorganiser, aérer ou harmoniser un écran sous frontend/src (pages/, features/, components/Layout.tsx, components/ui.tsx), ou quand on demande de « refaire la mise en page », « structurer en cartes », « aligner les montants ».
---

# Disposition UI/UX — GStock27

Conventions générales du frontend : `frontend/CLAUDE.md`. Cette compétence ne traite que la **disposition**.

## 1. Règle d'or : palette inchangée
- Ne jamais modifier les couleurs : `@theme` de `frontend/src/index.css` (`brand-50`…`brand-950`, `canvas`, police Manrope) ni les classes de couleur existantes (fonds, barre latérale `brand-950`, action `brand-600`, textes, accents, contrastes).
- Seuls changent : organisation spatiale, conteneurs (cartes), espacements (padding / margin / gap), alignements, hiérarchie typographique, disposition des composants.
- Réutiliser `Card`, `Button`, `Spinner`, `ErrorBox` de `components/ui.tsx` et `Sheet.tsx` plutôt que recréer des conteneurs ; faire évoluer ces composants partagés si la règle doit s'appliquer partout.

## 2. Structure globale & navigation (`components/Layout.tsx`)
- **Barre latérale :** navigation fonctionnelle seule (Tableau de bord, Caisse, Ventes, Devis, Clients, Stock, Achats, Catalogue, Trésorerie, Commissions, Journal d'audit, Comptabilité, Administration, Reprise des données…), regroupée en sections logiques à libellés courts. **Pas de bloc utilisateur en bas.**
- **En-tête :** titre de la page active et dépôt courant (ex. `DEP01 — Dépôt principal`) à gauche ; compte connecté (nom, rôle, menu Mon compte / déconnexion) **en haut à droite**.
- Respecter l'existant : entrées filtrées par rôle (`ManagerOnly`, `AdminOnly`), pastille de l'Administration, navigation mobile à 5 entrées max + « Plus », `OfflineStatus`, blocage de déconnexion tant que des ventes attendent (`logoutBlockReason`).

## 3. Cartes & conteneurs
- Chaque bloc (indicateur, formulaire, graphique, liste) dans une carte : bordure fine, coins légèrement arrondis, ombre très légère au plus.
- Padding interne homogène 16–24 px (`p-4` à `p-6`) : le contenu ne touche jamais les bords.
- **Carte KPI**, dans cet ordre : libellé discret en haut → valeur principale grande et en gras → détail contextuel (transactions, marge, période).

## 4. Grilles & rythme (tableau de bord, synthèses)
- Niveau 1 : KPI sur grille régulière (3–4 colonnes sur grand écran, 1–2 sur mobile) — CA net, valeur du stock, espèces, créances clients, dettes fournisseurs.
- Niveau 2 : graphiques (CA par jour, encaissements par moyen, meilleures ventes) chacun dans sa carte, côte à côte, dimensions équilibrées, état vide centré.
- Niveau 3 : actions et exports (Excel / PDF) alignés dans l'en-tête de la carte concernée.
- Écart constant 16–24 px (`gap-4` à `gap-6`) entre cartes et sections.

## 5. Tableaux & listes
- Tableau dans sa propre carte ; ligne d'en-tête distincte (graisse renforcée, bordure inférieure nette).
- **Alignement :** textes, dates, références, statuts à gauche ; nombres, quantités, taux, montants à droite avec `tabular-nums`.
- Lignes aérées (padding vertical) et séparateur horizontal léger ; statuts (Vente, Annulation, Retour, Transformé en vente…) en badges compacts uniformes.
- Montants toujours via `formatMoney` (`lib/money.ts`, devise incluse) — la disposition ne change jamais le formatage ni les calculs.
- Toute liste de données passe par `DataTable` (tableau quadrillé ≥ 768 px, cartes empilées en dessous) ; plus de `<ul divide-y>` pour des données à plusieurs champs.
- Filtres au-dessus du tableau, sur une ligne : période/statut en `Chips`, catégorie en `<select>` compact, bascules (« Tous les dépôts ») en bouton à état ; détail d'une ligne dans une `Sheet` (clic sur la ligne), pas de ligne dépliable.

## 6. Formulaires, onglets & modales
- **Onglets** (Soldes / Dépenses / Journal / Réglages, Utilisateurs / Dépôts / Devise…) : barre de séparation continue, indicateur actif net ; garder l'état dans l'URL (`?tab=`).
- **Champs :** libellé au-dessus, grille 1 ou 2 colonnes alignée (pas de champ isolé pleine largeur sans raison), hauteur et bordure identiques pour `input`, `select`, `textarea`.
- **Modales / feuilles** en 3 zones séparées par une ligne fine : en-tête (titre à gauche, `×` à droite) → corps (grille de champs) → pied (boutons de validation alignés à droite).
- Ne pas casser les comportements : `Button` est `type="button"` par défaut (soumission explicite `type="submit"`), confirmations en deux temps, `print:hidden` des pages imprimables.

## 7. Vérification avant livraison d'un écran
1. Couleurs d'origine strictement inchangées (`git diff` sans modification de `@theme` ni de classe de couleur).
2. Compte connecté en haut à droite, absent du bas de la barre latérale.
3. Chaque groupe d'informations dans une carte au padding régulier.
4. Colonnes numériques à droite (`tabular-nums`), textes à gauche.
5. Formulaires et modales : libellés au-dessus, pied de page séparé pour les actions.
6. Rendu contrôlé à ≥ 1024 px et en mobile (390 px) sur la base de scan, avec des données réelles (créer puis annuler une opération de test si l'écran est vide) ; `npm run build`, `npm run lint` et `npm test` passent.
7. Aucune valeur tronquée (« … ») sur mobile, montants avec leur devise, libellés en français (jamais un code brut comme `purchase_order.cancel`).
