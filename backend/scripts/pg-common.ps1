# Fonctions partagées par backup.ps1 / restore.ps1 (chargé par dot-sourcing).

# DATABASE_URL : variable d'environnement prioritaire, sinon ligne `DATABASE_URL=` du fichier .env.
function Get-DatabaseUrl([string]$EnvFile) {
    if ($env:DATABASE_URL) { return $env:DATABASE_URL }
    if (-not (Test-Path $EnvFile)) { throw "DATABASE_URL absente et fichier introuvable : $EnvFile" }
    foreach ($line in Get-Content -Path $EnvFile -Encoding utf8) {
        if ($line -match '^\s*DATABASE_URL\s*=\s*(.+?)\s*$') { return $Matches[1].Trim('"', "'") }
    }
    throw "DATABASE_URL absente de $EnvFile"
}

# Outil PostgreSQL : PG_BIN, puis PATH, puis la version la plus récente sous Program Files.
function Find-PgTool([string]$Tool) {
    if ($env:PG_BIN) {
        $p = Join-Path $env:PG_BIN "$Tool.exe"
        if (Test-Path $p) { return $p }
        throw "$Tool.exe introuvable dans PG_BIN ($env:PG_BIN)"
    }
    $cmd = Get-Command $Tool -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $found = Get-ChildItem -Path "$env:ProgramFiles\PostgreSQL\*\bin\$Tool.exe" -ErrorAction SilentlyContinue |
        Sort-Object { [int]($_.Directory.Parent.Name -replace '\D', '') } -Descending |
        Select-Object -First 1
    if ($found) { return $found.FullName }
    throw "$Tool introuvable : installer les outils clients PostgreSQL ou définir PG_BIN"
}

# Même serveur et mêmes identifiants, autre base (nom validé : lettres minuscules, chiffres, _).
function Set-UrlDatabase([string]$Url, [string]$Database) {
    if ($Database -notmatch '^[a-z_][a-z0-9_]{0,62}$') { throw "nom de base invalide : $Database" }
    if ($Url -notmatch '^(postgres(?:ql)?://[^/]+)/([^?]*)(\?.*)?$') { throw 'DATABASE_URL non reconnue (postgres://utilisateur:motdepasse@hôte:port/base)' }
    return "$($Matches[1])/$Database$($Matches[3])"
}

function Get-UrlDatabase([string]$Url) {
    if ($Url -notmatch '^postgres(?:ql)?://[^/]+/([^?]+)') { throw 'DATABASE_URL sans nom de base' }
    return [uri]::UnescapeDataString($Matches[1])
}
