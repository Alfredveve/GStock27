#!/usr/bin/env bash
# Restauration GStock27 (Linux) — même logique que backend/scripts/restore.ps1 :
# empreinte → restauration en une transaction dans <cible>_rst → contrôle → l'ancienne base est
# conservée sous <cible>_old_AAAAMMJJHHMMSS, la nouvelle prend son nom.
#
# Usage : restore.sh FICHIER.dump BASE_CIBLE [--replace]
#   Exercice : restore.sh /var/backups/gstock27/gstock27_20261211_020000.dump gstock27_verif
#   Production (service arrêté : systemctl stop gstock27) :
#              restore.sh /var/backups/gstock27/gstock27_20261211_020000.dump gstock27 --replace
set -euo pipefail

file="${1:?usage : restore.sh FICHIER.dump BASE_CIBLE [--replace]}"
target="${2:?usage : restore.sh FICHIER.dump BASE_CIBLE [--replace]}"
replace="${3:-}"
ENV_FILE="${ENV_FILE:-/opt/gstock27/.env}"

fail() { echo "ÉCHEC : $*" >&2; exit 1; }
[[ "$target" =~ ^[a-z_][a-z0-9_]{0,50}$ ]] || fail "nom de base invalide : $target"
[[ -r "$file" ]] || fail "fichier illisible : $file"

if [[ -z "${DATABASE_URL:-}" ]]; then
  DATABASE_URL="$(sed -n 's/^[[:space:]]*DATABASE_URL[[:space:]]*=[[:space:]]*//p' "$ENV_FILE" | tail -n1 | tr -d "\"'\r")"
fi
[[ "$DATABASE_URL" =~ ^(postgres(ql)?://[^/]+)/([^?]*)(\?.*)?$ ]] || fail "DATABASE_URL non reconnue"
server="${BASH_REMATCH[1]}"; query="${BASH_REMATCH[4]}"
url_for() { printf '%s/%s%s' "$server" "$1" "$query"; }
sql() { psql --no-psqlrc --quiet --tuples-only --no-align --set=ON_ERROR_STOP=1 --dbname="$1" --command="$2"; }

if [[ -r "$file.sha256" ]]; then
  (cd "$(dirname "$file")" && sha256sum --check --status "$(basename "$file").sha256") \
    || fail "empreinte SHA-256 différente : fichier altéré"
  echo "Empreinte SHA-256 vérifiée."
else
  echo "Attention : pas de $file.sha256, intégrité non vérifiée par empreinte." >&2
fi
pg_restore --list "$file" >/dev/null || fail "fichier illisible par pg_restore"

admin="$(url_for postgres)"
tmp="${target}_rst"
exists="$(sql "$admin" "SELECT 1 FROM pg_database WHERE datname = '$target'")"
if [[ "$exists" == "1" && "$replace" != "--replace" ]]; then
  fail "la base $target existe : relancer avec --replace (l'ancienne sera conservée)"
fi
[[ "$(sql "$admin" "SELECT 1 FROM pg_database WHERE datname = '$tmp'")" != "1" ]] \
  || fail "base temporaire $tmp déjà présente (restauration interrompue ?) : la supprimer d'abord"

echo "Restauration dans la base temporaire $tmp..."
sql "$admin" "CREATE DATABASE $tmp"
if ! pg_restore --no-owner --no-privileges --exit-on-error --single-transaction --dbname="$(url_for "$tmp")" "$file"; then
  sql "$admin" "DROP DATABASE IF EXISTS $tmp"
  fail "pg_restore a échoué : rien n'a été modifié"
fi
echo "Contrôle : $(sql "$(url_for "$tmp")" "SELECT 'migration ' || (SELECT max(version) FROM _sqlx_migrations) || ', ' || (SELECT count(*) FROM sales) || ' ventes, ' || (SELECT count(*) FROM products) || ' produits, ' || (SELECT count(*) FROM users) || ' utilisateurs'")"

if [[ "$exists" == "1" ]]; then
  old="${target}_old_$(date '+%Y%m%d%H%M%S')"
  sql "$admin" "ALTER DATABASE $target RENAME TO $old"
  echo "Ancienne base conservée sous $old"
fi
sql "$admin" "ALTER DATABASE $tmp RENAME TO $target"
echo "Restauration terminée : base $target prête."
