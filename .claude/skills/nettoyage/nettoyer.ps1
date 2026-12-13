# Vide les dossiers produits par la compilation (regénérables) de GStock27.
# Usage : powershell -ExecutionPolicy Bypass -File nettoyer.ps1 [-Simulation] [-NodeModules] [-Dist]
param(
    [switch]$Simulation,   # mesure seulement, ne supprime rien
    [switch]$NodeModules,  # ajoute frontend\node_modules (npm install pour le recréer)
    [switch]$Dist          # ajoute frontend\dist (npm run build pour le recréer)
)

$racine = (Resolve-Path (Join-Path (Split-Path -Parent $MyInvocation.MyCommand.Path) '..\..\..')).Path
if (-not (Test-Path (Join-Path $racine 'backend\Cargo.toml'))) {
    Write-Error "Racine GStock27 introuvable ($racine)."; exit 1
}

$cibles = @('backend\target', 'backend\target-offline')
if ($NodeModules) { $cibles += 'frontend\node_modules' }
if ($Dist) { $cibles += 'frontend\dist' }

function Get-Taille([string]$chemin) {
    $s = (Get-ChildItem -LiteralPath $chemin -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    if ($null -eq $s) { 0 } else { $s }
}

if (-not $Simulation) {
    $actifs = Get-Process cargo, rustc, gstock27 -ErrorAction SilentlyContinue
    if ($actifs) {
        Write-Error ("Compilation ou serveur en cours (" + (($actifs.Name | Sort-Object -Unique) -join ', ') + ") : arrêtez-les d'abord.")
        exit 1
    }
}

$libereTotal = 0
foreach ($rel in $cibles) {
    $p = Join-Path $racine $rel
    if (-not (Test-Path -LiteralPath $p)) { "{0,-24} absent" -f $rel; continue }
    $avant = Get-Taille $p
    if ($Simulation) { "{0,-24} {1,8:N2} Go (simulation)" -f $rel, ($avant / 1GB); $libereTotal += $avant; continue }
    Remove-Item -LiteralPath $p -Recurse -Force -Confirm:$false -ErrorAction SilentlyContinue
    $reste = if (Test-Path -LiteralPath $p) { Get-Taille $p } else { 0 }
    $libereTotal += ($avant - $reste)
    if ($reste -gt 0) {
        "{0,-24} {1,8:N2} Go libérés, {2:N1} Mo verrouillés (fermer l'éditeur / rust-analyzer puis relancer)" -f $rel, (($avant - $reste) / 1GB), ($reste / 1MB)
    } else {
        "{0,-24} {1,8:N2} Go libérés" -f $rel, ($avant / 1GB)
    }
}
$lecteur = (Get-Item $racine).PSDrive
"Total : {0:N2} Go{1} ; espace libre sur {2}: {3:N1} Go" -f ($libereTotal / 1GB), $(if ($Simulation) { ' récupérables' } else { ' libérés' }), $lecteur.Name, ((Get-PSDrive $lecteur.Name).Free / 1GB)
