# React 19 · TypeScript · TanStack Query · Zustand · React Router 8

## Où va quoi

| Besoin | Emplacement |
|---|---|
| appel HTTP | `lib/api.ts` (`api.get/post/patch/put/delete/download/upload`, `ApiError`) |
| lecture / écriture serveur | hook dans `api/queries.ts` (jamais de `fetch` ni d'`api.*` dans un composant) |
| types de réponse | `api/types.ts` (miroir des DTO Rust) |
| règles pures (validation, charge utile, calculs) | `features/<module>/<module>.ts` + `<module>.test.ts` |
| composants d'un module | `features/<module>/` |
| écran routé | `pages/<Nom>Page.tsx`, déclaré dans `App.tsx` |
| état client partagé (session, panier, devise) | store Zustand dans `stores/` ou `features/pos/cart.ts` |
| composants communs | `components/ui.tsx`, `Sheet.tsx`, `DataTable.tsx` |

## Hooks de requête

```ts
export function useExpenses(depotId: string | null, f: ExpenseFilters) {
  return useInfiniteQuery({
    queryKey: ['expenses', depotId, 'list', f],
    queryFn: ({ pageParam }) => {
      const p = new URLSearchParams({ limit: '50', offset: String(pageParam) })
      if (f.status) p.set('status', f.status)
      return api.get<Page<Expense>>(`/depots/${depotId}/expenses?${p}`)
    },
    initialPageParam: 0,
    getNextPageParam: (last) => (last.items.length < last.limit ? undefined : last.offset + last.limit),
    enabled: !!depotId,
  })
}

export function useCreateExpense(depotId: string | null) {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (body: Record<string, string>) => api.post<Expense>(`/depots/${depotId}/expenses`, body),
    onSuccess: () => invalidateTreasury(qc),
  })
}
```

- Clé de requête = `[ressource, depotId, 'list' | id, filtres]` : tout ce qui change la réponse est dans la clé.
- `enabled: !!depotId` (ou `enabled` selon le rôle) au lieu de conditions autour du hook ; les hooks restent appelés sans condition.
- Mutation : invalider toutes les vues touchées (liste, détail, soldes, tableau de bord), pas seulement la liste.
- Listes longues : `useInfiniteQuery` + bouton « Charger plus ».

## Formulaire : recette

1. État local de saisie en **chaînes** (`useState<Form>`), y compris les montants.
2. Clé d'idempotence `useState(newKey)` **renouvelée à chaque modification** (`set` fait `setKey(newKey())`) et conservée pour un nouvel essai après erreur réseau : pas de doublon, pas de rejeu d'une autre saisie.
3. Validation et construction de la charge utile dans une fonction pure testée (`expensePayload(f, key)` → `{ value } | { error }`), jamais dans le JSX.
4. Soumission : `e.preventDefault()`, erreur locale affichée en texte, `mutation.mutate(value, { onSuccess })`.
5. Erreur serveur : `<ErrorBox message={errorMessage(m.error)} />`.
6. Boutons dans `<FormActions>` ; `<Button type="submit" loading={m.isPending}>`.
7. Modification : envoyer seulement les champs changés (correctif minimal, champ vidé → `null`).
8. Action irréversible (annuler, clôturer, verser, appliquer) : confirmation en deux temps et effets annoncés.

## Montants

- Chaînes de bout en bout ; `formatMoney` pour afficher, `parseAmountInput(v, décimales)` pour saisir, `addDecimal` / `subtractDecimal` / `compareDecimal` / `prorata4` (BigInt) pour calculer.
- `number` uniquement pour les quantités entières et `chartNumber` dans les graphiques.
- Le serveur reste l'autorité : un total affiché côté client est une estimation qui suit les mêmes règles.

## Composants et état

- Un composant = un rôle ; extraire dès qu'un bloc a son propre état ou se répète.
- Pas d'état dérivé stocké : calculer à partir des données de la requête.
- Filtre ou onglet qui doit survivre à un rechargement ou être partagé → paramètre d'URL (`?tab=`, `?filter=`).
- Affichage différent selon la largeur avec deux arbres : `useMediaQuery` et rendre **un seul** des deux (pas `hidden md:block` sur deux copies, qui double le texte dans les tests et l'accessibilité).
- Rôles : `ManagerOnly` / `AdminOnly` sur les routes, `isManager(user)` / `isAdmin(user)` dans l'écran ; le serveur refuse de toute façon.

## Accessibilité

- Bouton icône : `aria-label`. Icône décorative : `aria-hidden`.
- Champ : libellé visible (`Field` / `<label>`), `aria-invalid` sur erreur.
- Ligne cliquable : le lien ou le bouton est dans la cellule principale (clavier), le clic sur la ligne n'est qu'un raccourci.

## Tests (vitest)

- Toute fonction pure de `features/*/*.ts` a son `*.test.ts` : cas valide, chaque message d'erreur, limites (0, décimales en trop, champ vide).
- Écran à logique sensible (caisse, clôture, reprise) : test de rendu avec Testing Library, requêtes par rôle et texte accessible.
