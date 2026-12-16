---
name: token-efficient-routing
description: Route les tâches et sous-agents vers le modèle le plus léger capable de les réussir (Haiku 5.5 par défaut, Sonnet 5.5 pour le développement standard, Opus 5.5 pour l'architecture et les problèmes profonds). Utiliser quand une tâche implique de lancer des sous-agents, d'explorer une codebase, de lire beaucoup de fichiers ou de choisir un modèle pour une sous-tâche ou un fichier d'agent.
---

# Routage économe en tokens

## Objectif
Réduire le coût et la taille du contexte principal en attribuant à chaque sous-tâche le plus petit modèle qui la réalise correctement. Un modèle trop léger qui se trompe coûte plus cher qu'un modèle adapté : on descend en gamme seulement quand l'erreur est peu coûteuse et facile à vérifier.

## Quand s'applique cette règle
- Un sous-agent doit être lancé **parce que l'utilisateur l'a demandé** ou qu'il a nommé un type d'agent. Sans demande explicite, ne pas lancer de sous-agent : travailler directement avec les outils de recherche (Glob, Grep, Read).
- Le modèle d'un sous-agent déjà demandé doit être choisi selon la matrice ci-dessous.
- Un fichier `.claude/agents/*.md` est créé ou modifié.

## Matrice d'attribution

1. **Haiku 5.5 (`haiku` / `claude-haiku-5-5`) — défaut pour l'exploration et l'exécution simple**
   - Recherche dans la codebase, lecture et résumé de fichiers, exploration de dépendances, lecture de logs, collecte de contexte.
   - Tâches mécaniques et vérifiables : formatage, docstrings, commentaires, tests unitaires simples, renommage local, typos, corrections de lint.
   - Synthèse intermédiaire d'un fichier volumineux avant transmission à l'agent principal.

2. **Sonnet 5.5 (`sonnet` / `claude-sonnet-5-5`) — développement standard**
   - Implémentation d'une fonctionnalité métier de complexité moyenne.
   - Débogage qui demande de relier plusieurs fichiers.
   - Revue de code courante.

3. **Opus 5.5 (`opus` / `claude-opus-5-5`) — complexité élevée uniquement**
   - Planification d'architecture et décisions de conception.
   - Refactoring à fort impact ou bug profond dont la cause n'est pas évidente après une première tentative avec Sonnet.

## Règles d'escalade et de garde-fous
- **Monter de gamme** si : la sortie de Haiku est incohérente, incomplète ou ne cite pas de preuve ; la tâche touche la sécurité, l'authentification, les montants (`NUMERIC`), le stock, la caisse ou les migrations ; une première tentative a échoué.
- **Ne jamais confier à Haiku** l'écriture de code métier ou de SQL qui modifie stock, caisse, factures ou migrations, même si la tâche paraît simple. Haiku peut explorer et résumer ces zones, pas les modifier.
- **Vérifier** toute sortie de sous-agent avant de s'appuyer dessus (relire les `file:line` cités, relancer les tests).

## Directives d'exécution
- **Lecture ciblée :** avant de charger plusieurs gros fichiers dans le contexte principal, obtenir les signatures ou lignes pertinentes (par un sous-agent Haiku demandé, ou par Grep avec un motif précis).
- **Sorties concises :** demander aux sous-agents une réponse factuelle au format voulu (liste de `fichier:ligne` + une phrase par élément), sans introduction ni formules de politesse.
- **Un objectif par sous-agent :** une question précise, un périmètre borné, une réponse attendue dans un format fixé.
- **Fichiers d'agent :** dans `.claude/agents/*.md`, définir `model: haiku` dans le frontmatter YAML, sauf justification architecturale explicite (à écrire en commentaire dans le fichier ou dans la description de l'agent).

## Exemple de frontmatter
```yaml
---
name: explorateur-code
description: Recherche et résume le code existant (lecture seule). À utiliser pour localiser des symboles, des routes ou des dépendances.
model: haiku
---
```
