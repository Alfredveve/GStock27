# Sauvegardes et restauration

Scripts PowerShell (Windows PowerShell 5.1 ou PowerShell 7) dans `backend/scripts/`.
Prérequis : outils clients PostgreSQL (`pg_dump`, `pg_restore`, `psql`), trouvés via `PG_BIN`,
le `PATH` ou `C:\Program Files\PostgreSQL\<version>\bin`. Connexion : `DATABASE_URL`
(variable d'environnement, sinon `backend/.env`).

## Règle 3-2-1

Au moins 3 copies, sur 2 supports différents, dont 1 hors du site. Une sauvegarde restée sur
le disque de la base ne protège ni d'une panne de disque, ni d'un vol, ni d'un rançongiciel :
utiliser `-CopyTo` (disque externe, NAS, dossier synchronisé) et sortir régulièrement une copie
du dépôt.

## Sauvegarder

```powershell
powershell -ExecutionPolicy Bypass -File backend\scripts\backup.ps1 -OutDir D:\Sauvegardes -CopyTo E:\GStock27
```

- Fichier `gstock27_AAAAMMJJ_HHMMSS.dump` (format custom compressé, sans propriétaires ni
  droits) + `.sha256`. Écrit en `.partial`, contrôlé par `pg_restore --list`, puis renommé :
  un `.dump` présent est complet.
- Copie `-CopyTo` vérifiée par empreinte.
- Rotation : `-RetentionDays 30` (défaut), les `-KeepMin 7` plus récents jamais supprimés.
- Journal `backup.log` dans le dossier de sortie ; code de sortie 1 en cas d'échec.
- Défauts : dossier `backups/` à la racine du dépôt (ignoré par git), ou `GSTOCK_BACKUP_DIR`
  et `GSTOCK_BACKUP_COPY_TO`.

## Planifier (quotidien)

PowerShell **en administrateur** :

```powershell
powershell -ExecutionPolicy Bypass -File backend\scripts\register-backup-task.ps1 -At 02:00 -OutDir D:\Sauvegardes -CopyTo E:\GStock27
Start-ScheduledTask -TaskName 'GStock27 - Sauvegarde'   # test immédiat, puis lire backup.log
```

La tâche tourne même sans session ouverte et rattrape une exécution manquée au démarrage.

## Restaurer

```powershell
# Exercice mensuel : restaurer dans une base à part et vérifier les chiffres affichés.
powershell -ExecutionPolicy Bypass -File backend\scripts\restore.ps1 -File D:\Sauvegardes\gstock27_20261211_020000.dump -TargetDb gstock27_verif

# Remplacement de la production : ARRÊTER le serveur GStock27, puis :
powershell -ExecutionPolicy Bypass -File backend\scripts\restore.ps1 -File D:\Sauvegardes\gstock27_20261211_020000.dump -TargetDb gstock27 -Replace
```

Déroulé : empreinte vérifiée → restauration en une transaction dans `<cible>_rst` (un échec
ne touche à rien) → contrôle (migration, ventes, produits, utilisateurs) → l'ancienne base est
**conservée** sous `<cible>_old_AAAAMMJJHHMMSS`, la nouvelle prend son nom. Relancer le serveur,
vérifier, puis supprimer l'ancienne base (`DROP DATABASE …`) quand tout est validé.

Une sauvegarde d'une version antérieure se restaure telle quelle : le serveur applique les
migrations manquantes au démarrage. Une sauvegarde **plus récente** que le binaire installé
(migration inconnue) exige de déployer d'abord la version correspondante.

## Ce que la sauvegarde ne couvre pas

`backend/.env` (dont `JWT_SECRET`) et la configuration du serveur : les conserver à part,
en lieu sûr (ils contiennent des secrets).
