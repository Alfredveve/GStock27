# GStock27

Gestion commerciale pour dépôt de boissons : stock multi-conditionnements et consignes, caisse
(POS), ventes, devis, factures et avoirs, achats et commandes fournisseurs, clients et crédit,
trésorerie et dépenses, commissions vendeurs, inventaires, transferts, rapports et exports
PDF/Excel. Multi-dépôts, rôles Admin / Superuser / Staff, journal d'audit.

| Dossier | Contenu |
|---|---|
| `backend/` | API REST `/api/v1` en Rust (axum, sqlx, PostgreSQL) — montants exacts (`NUMERIC`) |
| `frontend/` | Application web React 19 + TypeScript (Vite, Tailwind, TanStack Query) |
| `docs/` | Conceptions, plans, [sauvegardes](docs/sauvegardes.md) |

## Prérequis

- PostgreSQL 18 (rôle autorisé à créer des bases pour les tests)
- Rust stable (`rustup`)
- Node.js 22+ et npm

## Démarrage (développement)

```powershell
# 1. Base et configuration
createdb gstock27
copy backend\.env.example backend\.env   # puis ajuster DATABASE_URL, JWT_SECRET...

# 2. API (applique les migrations au démarrage) — http://127.0.0.1:8081
cd backend
cargo run

# 3. Interface — http://localhost:5173 (proxy /api vers l'API)
cd frontend
npm install
npm run dev
```

Premier compte : renseigner `BOOTSTRAP_ADMIN_USERNAME` / `BOOTSTRAP_ADMIN_PASSWORD` dans
`backend/.env` avant le premier lancement (Admin créé s'il n'en existe aucun), puis retirer ces
lignes. Les autres comptes s'inscrivent (`/register`) et sont activés par l'Admin.

## Configuration (`backend/.env`)

| Variable | Défaut | Rôle |
|---|---|---|
| `DATABASE_URL` | — (obligatoire) | `postgres://utilisateur:motdepasse@hôte:5432/gstock27` |
| `JWT_SECRET` | — (obligatoire) | Secret de signature, 32 caractères min. (`openssl rand -hex 32`) |
| `HOST` / `PORT` | `127.0.0.1` / `8081` | Adresse d'écoute de l'API |
| `JWT_TTL_MINUTES` | `480` | Durée de session |
| `DB_MAX_CONNECTIONS` | `10` | Taille du pool PostgreSQL |
| `BUSINESS_TIMEZONE` | `UTC` | Fuseau métier IANA (journées, mois de commissions) |
| `BOOTSTRAP_ADMIN_USERNAME` / `_PASSWORD` | — | Premier Admin (voir ci-dessus) |
| `STATIC_DIR` | — | Interface compilée servie par l'API (production : `web`) |
| `RUST_LOG` | — | Niveau de journalisation |

## Contrôles qualité

```powershell
cd backend;  cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test
cd frontend; npm run lint; npm test; npm run build
```

Les mêmes contrôles tournent en CI (`.github/workflows/ci.yml`). Spécification OpenAPI :
`backend/openapi.json` (régénérer : `cargo run --bin openapi > openapi.json`).

## Exploitation

- **Mise en production :** [docs/deploiement.md](docs/deploiement.md) — PC Windows au dépôt
  (paquet `deploy\package.ps1`, `install-windows.ps1`) ou serveur Linux (systemd + Caddy HTTPS).
- **Sauvegardes et restauration :** [docs/sauvegardes.md](docs/sauvegardes.md)
  (quotidiennes, vérifiées, copie hors machine, exercice de restauration mensuel).

## Licence

MIT — voir [LICENSE](LICENSE).
