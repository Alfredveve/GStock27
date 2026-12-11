<#
.SYNOPSIS
    Sauvegarde complète de la base GStock27 (pg_dump, format custom), vérifiée et avec rotation.

.DESCRIPTION
    - Connexion : DATABASE_URL (variable d'environnement, sinon fichier -EnvFile, défaut backend/.env).
    - Fichier : <OutDir>\gstock27_AAAAMMJJ_HHMMSS.dump + empreinte .sha256.
      Écrit d'abord en .partial, contrôlé par `pg_restore --list`, puis renommé : un .dump
      présent est toujours complet et lisible.
    - Rotation : supprime les .dump de plus de -RetentionDays jours, sans jamais toucher aux
      -KeepMin plus récents (une panne prolongée ne vide pas le dossier).
    - -CopyTo : copie hors de la machine (disque externe, NAS, dossier synchronisé). Une
      sauvegarde restée sur le même disque que la base ne protège pas d'une panne de disque.
    - Journal : <OutDir>\backup.log. Code de sortie 1 en cas d'échec (visible dans le
      Planificateur de tâches).

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File backend\scripts\backup.ps1
    powershell -ExecutionPolicy Bypass -File backend\scripts\backup.ps1 -OutDir D:\Sauvegardes -CopyTo E:\GStock27
#>
[CmdletBinding()]
param(
    [string]$EnvFile,
    [string]$OutDir = $env:GSTOCK_BACKUP_DIR,
    [string]$CopyTo = $env:GSTOCK_BACKUP_COPY_TO,
    [ValidateRange(1, 3650)][int]$RetentionDays = 30,
    [ValidateRange(1, 1000)][int]$KeepMin = 7
)

$ErrorActionPreference = 'Stop'
# $PSScriptRoot n'est pas défini dans le bloc param sous Windows PowerShell 5.1.
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
. (Join-Path $here 'pg-common.ps1')
if (-not $EnvFile) { $EnvFile = Join-Path $here '..\.env' }
if (-not $OutDir) { $OutDir = Join-Path $here '..\..\backups' }

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
$log = Join-Path $OutDir 'backup.log'

function Write-Log([string]$msg) {
    $line = '{0:yyyy-MM-dd HH:mm:ss} {1}' -f (Get-Date), $msg
    Write-Host $line
    Add-Content -Path $log -Value $line -Encoding utf8
}

$partial = $null
try {
    $url = Get-DatabaseUrl -EnvFile $EnvFile
    $pgDump = Find-PgTool 'pg_dump'
    $pgRestore = Find-PgTool 'pg_restore'

    $name = 'gstock27_{0:yyyyMMdd_HHmmss}.dump' -f (Get-Date)
    $final = Join-Path $OutDir $name
    $partial = "$final.partial"

    Write-Log "Début de la sauvegarde -> $final"
    & $pgDump --format=custom --compress=6 --no-owner --no-privileges --file=$partial --dbname=$url
    if ($LASTEXITCODE -ne 0) { throw "pg_dump a échoué (code $LASTEXITCODE)" }

    # Lecture complète de la table des matières : détecte un fichier tronqué ou corrompu.
    & $pgRestore --list $partial | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "fichier illisible par pg_restore (code $LASTEXITCODE)" }

    Move-Item -Path $partial -Destination $final
    $partial = $null
    $hash = (Get-FileHash -Algorithm SHA256 -Path $final).Hash.ToLowerInvariant()
    Set-Content -Path "$final.sha256" -Value "$hash  $name" -Encoding ascii
    $sizeMb = (Get-Item $final).Length / 1MB
    Write-Log ('Sauvegarde vérifiée : {0} ({1:N1} Mo, sha256 {2})' -f $name, $sizeMb, $hash)

    if ($CopyTo) {
        New-Item -ItemType Directory -Force -Path $CopyTo | Out-Null
        Copy-Item -Path $final, "$final.sha256" -Destination $CopyTo -Force
        $copied = Join-Path $CopyTo $name
        if ((Get-FileHash -Algorithm SHA256 -Path $copied).Hash.ToLowerInvariant() -ne $hash) {
            throw "copie hors machine corrompue : $copied"
        }
        Write-Log "Copie vérifiée vers $CopyTo"
    }

    $all = Get-ChildItem -Path $OutDir -Filter 'gstock27_*.dump' | Sort-Object LastWriteTime -Descending
    $limit = (Get-Date).AddDays(-$RetentionDays)
    foreach ($old in ($all | Select-Object -Skip $KeepMin | Where-Object { $_.LastWriteTime -lt $limit })) {
        Remove-Item -Path $old.FullName, "$($old.FullName).sha256" -Force -ErrorAction SilentlyContinue
        Write-Log "Rotation : $($old.Name) supprimé"
    }
    Write-Log 'Terminé.'
    exit 0
}
catch {
    if ($partial -and (Test-Path $partial)) { Remove-Item $partial -Force -ErrorAction SilentlyContinue }
    Write-Log "ÉCHEC : $($_.Exception.Message)"
    exit 1
}
