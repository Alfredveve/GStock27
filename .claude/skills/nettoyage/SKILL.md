---
name: nettoyage
description: Utiliser quand le disque se remplit, que le projet GStock27 devient lourd (plusieurs Go) après des compilations ou des tests Rust, ou que l'utilisateur demande de vider les caches de compilation (target, target-offline, node_modules, dist).
---

# Nettoyage des caches de compilation

Les dossiers ci-dessous ne contiennent que des fichiers produits par les outils : on peut les supprimer sans perte, ils sont recréés à la compilation suivante (plus lente la première fois).

| Dossier | Grossit avec | Recréé par | Par défaut |
|---|---|---|---|
| `backend\target`, `backend\target-offline` | `cargo build/run/test/clippy` (un exécutable par fichier de `tests/`) — 10 à 20 Go | `cargo …` | oui |
| `frontend\node_modules` | `npm install` (~0,3 Go) | `npm install` | `-NodeModules` |
| `frontend\dist` | `npm run build` | `npm run build` (requis par le paquet de production) | `-Dist` |

Un dossier `target` temporaire (`CARGO_TARGET_DIR` hors du projet, utilisé quand `backend\target` est verrouillé par le serveur de dev) grossit de la même façon : le supprimer en fin de session si on l'a créé.

Ne jamais supprimer autre chose : `backend\.env*`, `migrations/`, sauvegardes, bases PostgreSQL (les données sont dans PostgreSQL, pas dans le projet).

## Procédure

1. Mesurer : `powershell -ExecutionPolicy Bypass -File .claude/skills/nettoyage/nettoyer.ps1 -Simulation` (ajouter `-NodeModules`/`-Dist` si demandés).
2. Supprimer : même commande sans `-Simulation`. Le script refuse si `cargo`, `rustc` ou le serveur `gstock27` tournent (ne les arrêter que si l'utilisateur les a lancés et l'accepte).
3. Rapporter le gain et l'espace libre affichés. Des « Mo verrouillés » = DLL de macros tenues par rust-analyzer : demander de fermer l'éditeur puis relancer le script.

Pour limiter la croissance : `cargo test --test <fichier>` plutôt que toute la suite quand un seul module est concerné.
