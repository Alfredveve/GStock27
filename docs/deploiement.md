# Mise en production

Un seul binaire sert l'API (`/api/v1`) **et** l'interface web (`STATIC_DIR`) : pas de serveur
web séparé ni de CORS. Les migrations de base s'appliquent au démarrage.

Deux variantes :

| | A. PC Windows au dépôt | B. Serveur Linux en ligne |
|---|---|---|
| Accès | Caisses du réseau local | Plusieurs dépôts via Internet |
| Démarrage | Tâche planifiée + superviseur | systemd |
| HTTPS | Facultatif (voir plus bas) | Obligatoire : Caddy (Let's Encrypt) |
| Sauvegardes | `scripts\backup.ps1` | `backup.sh` + cron |

Dans les deux cas : PostgreSQL 18 avec un **utilisateur dédié** (pas `postgres`), mot de passe
fort, PostgreSQL n'écoutant que localement.

```sql
CREATE ROLE gstock27 LOGIN PASSWORD 'mot-de-passe-fort';
CREATE DATABASE gstock27 OWNER gstock27;
```

## A. PC Windows au dépôt

### 1. Construire le paquet (poste de développement)

```powershell
powershell -ExecutionPolicy Bypass -File deploy\package.ps1
```

Contrôles qualité complets, puis `release\gstock27-<date>-<commit>.zip` : `gstock27-backend.exe`,
`web\`, `scripts\` (sauvegardes), `install-windows.ps1`, `run-server.ps1`,
`env.production.example`, `docs\`. Le paquet correspond à un commit précis (arbre git propre exigé).

### 2. Installer (PC serveur, PowerShell administrateur)

1. Installer PostgreSQL 18, créer l'utilisateur et la base (ci-dessus).
2. Décompresser le paquet dans `C:\GStock27` (pas dans un dossier personnel).
3. Premier lancement du script : il crée `.env` et l'ouvre. Renseigner `DATABASE_URL`,
   `BUSINESS_TIMEZONE`, et `BOOTSTRAP_ADMIN_USERNAME` / `BOOTSTRAP_ADMIN_PASSWORD`.
   `JWT_SECRET` vide est généré automatiquement.
   ```powershell
   cd C:\GStock27
   powershell -ExecutionPolicy Bypass -File .\install-windows.ps1 -OpenFirewall
   ```
4. Relancer la même commande : droits restreints sur `.env`, tâche « GStock27 - Serveur »
   (démarrage de Windows, compte LOCAL SERVICE, relance automatique), pare-feu sur les réseaux
   privés uniquement, contrôle de santé. Les adresses à ouvrir sur les caisses s'affichent.
5. Se connecter avec l'Admin, puis **retirer les lignes `BOOTSTRAP_ADMIN_*`** de `.env`.
6. Sauvegardes quotidiennes avec copie hors machine :
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\scripts\register-backup-task.ps1 -At 02:00 -OutDir D:\Sauvegardes -CopyTo E:\GStock27
   ```

Réglages conseillés du PC : adresse IP fixe (ou réservation DHCP sur la box), mise en veille
désactivée, onduleur, mises à jour Windows hors des heures d'ouverture.

Journal : `C:\GStock27\logs\server.log`. Arrêt / démarrage :
`Stop-ScheduledTask` / `Start-ScheduledTask -TaskName 'GStock27 - Serveur'`.

### Mise à jour

1. Sauvegarde manuelle : `.\scripts\backup.ps1 -OutDir D:\Sauvegardes`.
2. Décompresser le nouveau paquet **par-dessus** `C:\GStock27` en gardant `.env` et `logs\`
   (le serveur doit être arrêté pour remplacer le `.exe` : `Stop-ScheduledTask …`).
3. Relancer `install-windows.ps1` (redémarre et contrôle la santé).

Retour arrière : réinstaller le paquet précédent et, si une migration a été appliquée,
restaurer la sauvegarde faite à l'étape 1 (`docs\sauvegardes.md`).

### HTTPS sur le réseau local (facultatif, requis plus tard pour le mode hors ligne)

En HTTP, le trafic du réseau local n'est pas chiffré (Wi-Fi partagé : à éviter). Pour du HTTPS
local : installer [Caddy](https://caddyserver.com) sur le PC serveur avec
```
gstock.lan {
	tls internal
	reverse_proxy 127.0.0.1:8081
}
```
(`HOST=127.0.0.1` dans `.env`), déclarer `gstock.lan` dans la box ou le fichier `hosts` des
caisses, et installer le certificat racine de Caddy sur chaque caisse. Le mode hors ligne
(application installable) exigera HTTPS.

## B. Serveur Linux en ligne (Debian/Ubuntu)

```bash
# Paquets : PostgreSQL 18, Caddy, outils de compilation
sudo apt install postgresql-18 caddy build-essential pkg-config
curl https://sh.rustup.rs -sSf | sh            # Rust (compte de déploiement)
# Node.js 22+ (paquet officiel nodesource ou nvm)

# Compiler depuis le dépôt (commit étiqueté)
git clone <dépôt> gstock27 && cd gstock27
(cd backend && cargo build --release)
(cd frontend && npm ci && npm run build)

# Installer
sudo useradd --system --home /opt/gstock27 --shell /usr/sbin/nologin gstock27
sudo install -d -o root -g gstock27 -m 750 /opt/gstock27 /opt/gstock27/scripts
sudo install -m 755 backend/target/release/gstock27-backend /opt/gstock27/
sudo cp -r frontend/dist /opt/gstock27/web
sudo install -m 750 deploy/linux/backup.sh deploy/linux/restore.sh /opt/gstock27/scripts/
sudo install -o root -g gstock27 -m 640 deploy/env.production.example /opt/gstock27/.env
sudo editor /opt/gstock27/.env     # DATABASE_URL, JWT_SECRET (openssl rand -hex 32),
                                   # HOST=127.0.0.1, BUSINESS_TIMEZONE, BOOTSTRAP_ADMIN_*

# Service et HTTPS
sudo cp deploy/linux/gstock27.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now gstock27
sudo cp deploy/linux/Caddyfile /etc/caddy/Caddyfile   # remplacer gstock.example.com
sudo systemctl reload caddy
```

Puis : se connecter, retirer `BOOTSTRAP_ADMIN_*` de `.env`, `sudo systemctl restart gstock27`.
Pare-feu : n'ouvrir que 22, 80 et 443 (`ufw allow OpenSSH; ufw allow 80,443/tcp; ufw enable`).

Sauvegardes (cron de root) avec copie hors serveur (disque monté, rclone vers un stockage
objet…) : voir l'en-tête de `deploy/linux/backup.sh`. Restauration : `restore.sh`.

Journal : `journalctl -u gstock27 -f`. Mise à jour : `git pull` du commit voulu, recompiler,
sauvegarde manuelle, `systemctl stop gstock27`, copier binaire et `web/`, `systemctl start gstock27`.

## Contrôles après installation

- `GET /api/v1/health` → 200.
- Page de connexion affichée, connexion Admin, ouverture d'une caisse, vente test annulée.
- Une sauvegarde produite **et** restaurée dans une base de vérification.
