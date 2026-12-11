<#
.SYNOPSIS
    Restaure une sauvegarde GStock27 (.dump) dans une base PostgreSQL, sans risque pour l'existant.

.DESCRIPTION
    1. Vérifie l'empreinte .sha256 (si présente) et la lisibilité du fichier.
    2. Restaure dans une base temporaire <TargetDb>_rst, en une seule transaction, arrêt à la
       première erreur : un échec ne laisse jamais une base à moitié restaurée.
    3. Contrôle le résultat (dernière migration appliquée, nombre de ventes, produits, utilisateurs).
    4. Renomme la base temporaire en <TargetDb>. Si <TargetDb> existe déjà, -Replace est
       obligatoire et l'ancienne base est CONSERVÉE sous <TargetDb>_old_AAAAMMJJHHMMSS
       (à supprimer à la main une fois la restauration validée).

    Pour remplacer la base de production : arrêter le serveur GStock27 avant (un renommage
    échoue tant que des connexions sont ouvertes), puis le relancer.
    Le serveur et les identifiants sont ceux de DATABASE_URL (variable ou -EnvFile).

.EXAMPLE
    # Exercice de restauration (recommandé chaque mois) dans une base à part :
    powershell -ExecutionPolicy Bypass -File backend\scripts\restore.ps1 -File backups\gstock27_20261211_020000.dump -TargetDb gstock27_verif

.EXAMPLE
    # Remplacement de la base de production (serveur arrêté) :
    powershell -ExecutionPolicy Bypass -File backend\scripts\restore.ps1 -File D:\Sauvegardes\gstock27_20261211_020000.dump -TargetDb gstock27 -Replace
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$File,
    [Parameter(Mandatory)][string]$TargetDb,
    [switch]$Replace,
    [string]$EnvFile
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
. (Join-Path $here 'pg-common.ps1')
if (-not $EnvFile) { $EnvFile = Join-Path $here '..\.env' }

function Invoke-Sql([string]$Url, [string]$Sql) {
    $out = & $script:psql --no-psqlrc --quiet --tuples-only --no-align --set=ON_ERROR_STOP=1 --dbname=$Url --command=$Sql
    if ($LASTEXITCODE -ne 0) { throw "échec SQL : $Sql" }
    return ($out | Out-String).Trim()
}

try {
    $File = (Resolve-Path $File).Path
    $url = Get-DatabaseUrl -EnvFile $EnvFile
    $script:psql = Find-PgTool 'psql'
    $pgRestore = Find-PgTool 'pg_restore'

    $tmpDb = "${TargetDb}_rst"
    $adminUrl = Set-UrlDatabase $url 'postgres'
    $tmpUrl = Set-UrlDatabase $url $tmpDb
    $null = Set-UrlDatabase $url $TargetDb  # valide le nom cible

    $sumFile = "$File.sha256"
    if (Test-Path $sumFile) {
        $expected = ((Get-Content $sumFile -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
        $actual = (Get-FileHash -Algorithm SHA256 -Path $File).Hash.ToLowerInvariant()
        if ($expected -ne $actual) { throw "empreinte SHA-256 différente : fichier altéré ($File)" }
        Write-Host 'Empreinte SHA-256 vérifiée.'
    } else {
        Write-Warning "Pas de fichier $sumFile : intégrité non vérifiée par empreinte."
    }
    & $pgRestore --list $File | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'fichier illisible par pg_restore' }

    $targetExists = (Invoke-Sql $adminUrl "SELECT 1 FROM pg_database WHERE datname = '$TargetDb'") -eq '1'
    if ($targetExists -and -not $Replace) {
        throw "la base $TargetDb existe : relancer avec -Replace pour la remplacer (l'ancienne sera conservée)"
    }
    if ((Invoke-Sql $adminUrl "SELECT 1 FROM pg_database WHERE datname = '$tmpDb'") -eq '1') {
        throw "base temporaire $tmpDb déjà présente (restauration précédente interrompue ?) : la supprimer d'abord"
    }

    Write-Host "Restauration dans la base temporaire $tmpDb..."
    $null = Invoke-Sql $adminUrl "CREATE DATABASE $tmpDb"
    & $pgRestore --no-owner --no-privileges --exit-on-error --single-transaction --dbname=$tmpUrl $File
    if ($LASTEXITCODE -ne 0) {
        $null = Invoke-Sql $adminUrl "DROP DATABASE IF EXISTS $tmpDb"
        throw "pg_restore a échoué (code $LASTEXITCODE) : rien n'a été modifié"
    }

    $check = Invoke-Sql $tmpUrl 'SELECT ''migration '' || (SELECT max(version) FROM _sqlx_migrations) || '', '' || (SELECT count(*) FROM sales) || '' ventes, '' || (SELECT count(*) FROM products) || '' produits, '' || (SELECT count(*) FROM users) || '' utilisateurs'''
    Write-Host "Contrôle : $check"

    if ($targetExists) {
        $oldDb = '{0}_old_{1:yyyyMMddHHmmss}' -f $TargetDb, (Get-Date)
        $null = Set-UrlDatabase $url $oldDb
        $null = Invoke-Sql $adminUrl "ALTER DATABASE $TargetDb RENAME TO $oldDb"
        Write-Host "Ancienne base conservée sous $oldDb"
    }
    $null = Invoke-Sql $adminUrl "ALTER DATABASE $tmpDb RENAME TO $TargetDb"
    Write-Host "Restauration terminée : base $TargetDb prête."
    exit 0
}
catch {
    Write-Host "ÉCHEC : $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
