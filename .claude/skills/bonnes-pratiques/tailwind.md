# Tailwind CSS v4

Disposition détaillée des écrans (en-tête, cartes, grilles KPI, onglets, modales) : compétence `ui-layout`. Ici : comment écrire les classes.

## Thème

- Configuration CSS-first dans `src/index.css` (`@theme`) : `brand-50`…`brand-950` (600 = action, 950 = barre latérale), `canvas` (fond), police Manrope. Pas de `tailwind.config.js`.
- Couleurs autorisées : `brand-*`, `slate-*` (texte, bordures, fonds neutres) et les états `red-*` (erreur, dette, annulé), `amber-*` (alerte, à traiter), `emerald-*` (succès, payé). Pas de nouvelle teinte, pas de valeur arbitraire `bg-[#…]`.
- Ne jamais modifier `@theme` pour une mise en page.

## Écrire les classes

- Conditionnelles avec `clsx(...)`, jamais par concaténation de chaînes.
- Mobile-first : classes de base pour le téléphone, puis `sm:` / `md:` / `lg:` / `xl:`. Le point de rupture tableau ↔ cartes est 768 px (`md`).
- Cibles tactiles : `min-h-11` minimum, `min-h-12` pour l'action principale sur mobile (`min-h-12 sm:min-h-10`).
- Nombres : `tabular-nums` et `text-right` (déjà appliqué aux `td`/`th` par la couche de base).
- Libellés en casse de phrase : pas de `uppercase`.
- Pages imprimables : `print:hidden` sur la navigation et les actions.
- Classe répétée à l'identique dans plusieurs fichiers → composant (`components/ui.tsx`), ou en dernier recours `@layer components` dans `index.css` (ex. `.table-frame`).
- Couche `base` de `index.css` = styles par défaut (tableaux quadrillés, titres) : une classe utilitaire sur l'élément l'emporte toujours.

## Composants à réutiliser plutôt que recoder

| Besoin | Composant |
|---|---|
| bloc de contenu | `Card` (titre, `action`, padding `p-4 md:p-6`) |
| indicateur chiffré | `KpiCard` (libellé → valeur → détail, `alert`, `danger`, `to`) |
| onglets | `Tabs` (état dans l'URL `?tab=`) |
| bouton | `Button` (`variant`, `loading`, `type="button"` par défaut) |
| boutons de formulaire | `FormActions` (pied collant dans une `Sheet`) |
| modale / feuille | `Sheet` |
| liste de données | `DataTable` (quadrillé ≥ 768 px, cartes en dessous, `rowLink` / `onRowClick`, `bare` dans une carte) |
| filtres courts (période, statut) | `Chips` (`pages/SalesPage.tsx`) |
| champ de montant | `MoneyInput` (devise affichée dans le champ) |
| détail d'une ligne | `Sheet` ouverte par `onRowClick` |
| tableau HTML libre dans une carte | `<div className="table-frame"><table className="w-full text-sm">` |
| chargement / erreur | `Spinner`, `ErrorBox` |

## Rythme

- Espacement entre cartes et sections : `space-y-4` / `gap-4` à `gap-6`.
- Grilles KPI : `grid grid-cols-2 gap-3 sm:gap-4` puis `xl:grid-cols-4` ou `5`.
- Grande valeur dans une carte étroite (KPI sur mobile) : `text-lg sm:text-2xl [overflow-wrap:anywhere]`, jamais `truncate` sur un montant (« 342 000 F… » est illisible).
- Contenu jamais collé aux bords : padding de carte homogène, listes pleine largeur dans une carte avec marges négatives égales au padding (`-mx-4 md:-mx-6`).
