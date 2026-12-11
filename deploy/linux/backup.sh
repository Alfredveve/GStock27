#!/usr/bin/env bash
# Sauvegarde GStock27 (Linux) — même logique que backend/scripts/backup.ps1 :
# pg_dump custom → .partial vérifié par pg_restore --list → renommé, .sha256, copie
# hors machine vérifiée (COPY_TO), rotation (RETENTION_DAYS, jamais les KEEP_MIN plus récents).
#
# Variables : ENV_FILE (défaut /opt/gstock27/.env), OUT_DIR (défaut /var/backups/gstock27),
#             COPY_TO (facultatif), RETENTION_DAYS (30), KEEP_MIN (7).
# Cron (root ou gstock27), tous les jours à 2 h :
#   0 2 * * * /opt/gstock27/scripts/backup.sh >> /var/backups/gstock27/backup.log 2>&1
set -euo pipefail
umask 077

ENV_FILE="${ENV_FILE:-/opt/gstock27/.env}"
OUT_DIR="${OUT_DIR:-/var/backups/gstock27}"
COPY_TO="${COPY_TO:-}"
RETENTION_DAYS="${RETENTION_DAYS:-30}"
KEEP_MIN="${KEEP_MIN:-7}"

log() { printf '%s %s\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$*"; }
fail() { log "ÉCHEC : $*"; exit 1; }

if [[ -z "${DATABASE_URL:-}" ]]; then
  [[ -r "$ENV_FILE" ]] || fail "DATABASE_URL absente et $ENV_FILE illisible"
  DATABASE_URL="$(sed -n 's/^[[:space:]]*DATABASE_URL[[:space:]]*=[[:space:]]*//p' "$ENV_FILE" | tail -n1 | tr -d "\"'\r")"
fi
[[ -n "$DATABASE_URL" ]] || fail "DATABASE_URL vide"
command -v pg_dump >/dev/null || fail "pg_dump introuvable (paquet postgresql-client)"

mkdir -p "$OUT_DIR"
name="gstock27_$(date '+%Y%m%d_%H%M%S').dump"
final="$OUT_DIR/$name"
partial="$final.partial"
trap 'rm -f "$partial"' EXIT

log "Début de la sauvegarde -> $final"
pg_dump --format=custom --compress=6 --no-owner --no-privileges --file="$partial" --dbname="$DATABASE_URL" \
  || fail "pg_dump a échoué"
pg_restore --list "$partial" >/dev/null || fail "fichier illisible par pg_restore"
mv "$partial" "$final"
(cd "$OUT_DIR" && sha256sum "$name" > "$name.sha256")
hash="$(cut -d' ' -f1 "$final.sha256")"
log "Sauvegarde vérifiée : $name ($(du -h "$final" | cut -f1), sha256 $hash)"

if [[ -n "$COPY_TO" ]]; then
  mkdir -p "$COPY_TO"
  cp "$final" "$final.sha256" "$COPY_TO/"
  (cd "$COPY_TO" && sha256sum --check --status "$name.sha256") || fail "copie hors machine corrompue : $COPY_TO/$name"
  log "Copie vérifiée vers $COPY_TO"
fi

# Rotation : au-delà des KEEP_MIN plus récents, supprimer ceux de plus de RETENTION_DAYS jours.
ls -1t "$OUT_DIR"/gstock27_*.dump 2>/dev/null | tail -n +"$((KEEP_MIN + 1))" | while read -r old; do
  if [[ -n "$(find "$old" -mtime +"$RETENTION_DAYS" -print)" ]]; then
    rm -f "$old" "$old.sha256"
    log "Rotation : $(basename "$old") supprimé"
  fi
done
log "Terminé."
