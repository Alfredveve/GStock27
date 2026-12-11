<#
.SYNOPSIS
    Construit le paquet d'installation Windows de GStock27 (binaire + interface + scripts).

.DESCRIPTION
    Le paquet est construit à partir d'une copie propre du commit courant (`git archive HEAD`)
    dans %TEMP%\gstock27-build\<nom>\ : le dossier de travail n'est jamais touché (node_modules, fichiers
    non validés, serveurs de développement lancés) et le paquet correspond exactement au commit.
    Les dépendances Rust déjà compilées sont réutilisées (CARGO_TARGET_DIR = backend\target).

    Étapes : contrôles qualité (sauf -SkipChecks), cargo build --release, npm ci + build, puis
        release\gstock27-<AAAAMMJJ>-<commit>\
            gstock27-backend.exe   web\   scripts\   install-windows.ps1   run-server.ps1
            env.production.example   docs\   VERSION
    et l'archive .zip du même nom.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File deploy\package.ps1
#>
[CmdletBinding()]
param(
    [switch]$SkipChecks
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path (Join-Path $here '..')).Path

function Invoke-Step([string]$Title, [scriptblock]$Block) {
    Write-Host "==> $Title" -ForegroundColor Cyan
    & $Block
    if ($LASTEXITCODE -ne 0) { throw "échec : $Title (code $LASTEXITCODE)" }
}

Push-Location $root
try {
    if (git status --porcelain) {
        Write-Warning 'Modifications non validées : elles ne seront PAS dans le paquet (construit depuis HEAD).'
    }
    $commit = (git rev-parse --short HEAD).Trim()
    $name = 'gstock27-{0:yyyyMMdd}-{1}' -f (Get-Date), $commit
    $releaseDir = Join-Path $root 'release'
    # Copie propre HORS du dépôt : à l'intérieur, les outils qui suivent le .gitignore du dépôt
    # (oxlint...) la verraient comme ignorée (`/release/`) et ne trouveraient aucun fichier.
    $buildRoot = Join-Path ([IO.Path]::GetTempPath()) 'gstock27-build'
    $src = Join-Path $buildRoot $name

    # Copie propre du commit
    if (Test-Path $src) { Remove-Item -Recurse -Force $src }
    New-Item -ItemType Directory -Force -Path $src, $releaseDir | Out-Null
    $tar = Join-Path $buildRoot "$name.tar"
    Invoke-Step "export du commit $commit" { git archive --format=tar --output=$tar HEAD }
    Invoke-Step 'extraction' { tar -xf $tar -C $src }
    Remove-Item $tar

    $env:CARGO_TARGET_DIR = Join-Path $root 'backend\target'
    Push-Location (Join-Path $src 'backend')
    try {
        if (-not $SkipChecks) {
            Invoke-Step 'cargo fmt --check' { cargo fmt --check }
            Invoke-Step 'cargo clippy' { cargo clippy --all-targets -- -D warnings }
            # La copie propre n'a pas de .env (non versionné) : les tests avec base reprennent
            # uniquement DATABASE_URL du dossier de travail, le temps de cette étape.
            $hadUrl = [bool]$env:DATABASE_URL
            if (-not $hadUrl) {
                . (Join-Path $root 'backend\scripts\pg-common.ps1')
                $env:DATABASE_URL = Get-DatabaseUrl -EnvFile (Join-Path $root 'backend\.env')
            }
            try { Invoke-Step 'cargo test' { cargo test } }
            finally { if (-not $hadUrl) { Remove-Item Env:DATABASE_URL } }
        }
        Invoke-Step 'cargo build --release' { cargo build --release }
    }
    finally { Pop-Location }

    Push-Location (Join-Path $src 'frontend')
    try {
        Invoke-Step 'npm ci' { npm ci --no-audit --no-fund }
        if (-not $SkipChecks) {
            Invoke-Step 'npm run lint' { npm run lint }
            Invoke-Step 'npm test' { npm test }
        }
        Invoke-Step 'npm run build' { npm run build }
    }
    finally { Pop-Location }

    $out = Join-Path $releaseDir $name
    if (Test-Path $out) { Remove-Item -Recurse -Force $out }
    New-Item -ItemType Directory -Force -Path "$out\scripts", "$out\docs" | Out-Null
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\gstock27-backend.exe') $out
    Copy-Item (Join-Path $src 'frontend\dist') "$out\web" -Recurse
    foreach ($f in 'backup.ps1', 'restore.ps1', 'pg-common.ps1', 'register-backup-task.ps1') {
        Copy-Item (Join-Path $src "backend\scripts\$f") "$out\scripts"
    }
    foreach ($f in 'windows\install-windows.ps1', 'windows\run-server.ps1', 'env.production.example') {
        Copy-Item (Join-Path $src "deploy\$f") $out
    }
    Copy-Item (Join-Path $src 'docs\deploiement.md'), (Join-Path $src 'docs\sauvegardes.md') "$out\docs"
    Set-Content -Path "$out\VERSION" -Value $name -Encoding ascii

    $zip = "$out.zip"
    if (Test-Path $zip) { Remove-Item -Force $zip }
    Compress-Archive -Path "$out\*" -DestinationPath $zip
    Remove-Item -Recurse -Force $src
    Write-Host "Paquet prêt : $zip" -ForegroundColor Green
}
finally {
    Pop-Location
}
