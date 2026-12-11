<#
.SYNOPSIS
    Superviseur du serveur GStock27 (lancé par la tâche « GStock27 - Serveur »).

.DESCRIPTION
    Lance gstock27-backend.exe depuis son dossier (lecture du .env), ajoute sa sortie à
    logs\server.log et le relance 5 s après tout arrêt (plantage, base indisponible au
    démarrage...). Journal archivé en server.log.1 au-delà de 20 Mo.
#>
$ErrorActionPreference = 'Continue'
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $dir 'gstock27-backend.exe'
$logs = Join-Path $dir 'logs'
$log = Join-Path $logs 'server.log'
New-Item -ItemType Directory -Force -Path $logs | Out-Null
Set-Location $dir

function Write-Supervisor([string]$msg) {
    Add-Content -Path $log -Value ('{0:yyyy-MM-ddTHH:mm:ss} [superviseur] {1}' -f (Get-Date), $msg) -Encoding utf8
}

while ($true) {
    if ((Test-Path $log) -and (Get-Item $log).Length -gt 20MB) {
        Move-Item -Path $log -Destination "$log.1" -Force
    }
    Write-Supervisor 'démarrage du serveur'
    # cmd : redirection fiable de stdout/stderr d'un exécutable natif sous Windows PowerShell 5.1.
    cmd.exe /c "`"$exe`" >> `"$log`" 2>&1"
    Write-Supervisor "serveur arrêté (code $LASTEXITCODE), relance dans 5 s"
    Start-Sleep -Seconds 5
}
