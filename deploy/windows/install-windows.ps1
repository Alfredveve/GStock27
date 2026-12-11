<#
.SYNOPSIS
    Installe GStock27 comme service de démarrage sur un PC Windows du dépôt.

.DESCRIPTION
    À lancer depuis le dossier du paquet décompressé (ex. C:\GStock27), dans un PowerShell
    « Exécuter en tant qu'administrateur ». Étapes :
      1. `.env` : créé depuis env.production.example s'il manque (puis arrêt pour le compléter) ;
         JWT_SECRET vide → généré (aléatoire cryptographique) ; valeurs d'exemple refusées.
      2. Dossier logs\ accessible en écriture au compte de service LOCAL SERVICE (moindre
         privilège : pas d'accès administrateur ni aux fichiers des utilisateurs).
      3. Tâche « GStock27 - Serveur » : au démarrage de Windows, sans session ouverte ;
         run-server.ps1 relance le serveur après tout arrêt, journal dans logs\server.log.
      4. -OpenFirewall : port ouvert en entrée sur les réseaux privés/domaine uniquement
         (caisses du réseau local), jamais sur les réseaux publics.
      5. Démarrage et contrôle de /api/v1/health.
    Relancer le script après une mise à jour du paquet : il remplace la tâche existante.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File .\install-windows.ps1 -OpenFirewall
#>
[CmdletBinding()]
param(
    [switch]$OpenFirewall,
    [string]$TaskName = 'GStock27 - Serveur'
)

$ErrorActionPreference = 'Stop'
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $dir 'gstock27-backend.exe'
$envFile = Join-Path $dir '.env'

$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) { throw "lancer ce script dans un PowerShell « Exécuter en tant qu'administrateur »" }
if (-not (Test-Path $exe)) { throw "gstock27-backend.exe introuvable dans $dir" }
if (-not (Test-Path (Join-Path $dir 'web\index.html'))) { throw "dossier web\ incomplet dans $dir" }

# 1. Configuration
if (-not (Test-Path $envFile)) {
    Copy-Item (Join-Path $dir 'env.production.example') $envFile
    Write-Host "Fichier .env créé : compléter DATABASE_URL (et BOOTSTRAP_ADMIN_* au premier lancement), puis relancer ce script." -ForegroundColor Yellow
    notepad $envFile
    exit 1
}
$lines = Get-Content $envFile -Encoding utf8
function Get-EnvValue([string]$Key) {
    $l = $lines | Where-Object { $_ -match "^\s*$Key\s*=" } | Select-Object -Last 1
    if ($l) { return ($l -replace "^\s*$Key\s*=\s*", '').Trim().Trim('"', "'") }
    return ''
}
if ((Get-EnvValue 'DATABASE_URL') -match 'MOT_DE_PASSE_FORT|^$') { throw 'DATABASE_URL non renseignée dans .env' }
if ((Get-EnvValue 'JWT_SECRET') -eq '') {
    $bytes = New-Object byte[] 32
    $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
    $rng.GetBytes($bytes)
    $rng.Dispose()
    $secret = -join ($bytes | ForEach-Object { '{0:x2}' -f $_ })
    $lines = $lines | ForEach-Object { if ($_ -match '^\s*JWT_SECRET\s*=') { "JWT_SECRET=$secret" } else { $_ } }
    if (-not ($lines -match '^\s*JWT_SECRET\s*=')) { $lines += "JWT_SECRET=$secret" }
    [IO.File]::WriteAllLines($envFile, [string[]]$lines, (New-Object Text.UTF8Encoding $false))
    Write-Host 'JWT_SECRET généré.'
}
$port = Get-EnvValue 'PORT'
if (-not $port) { $port = '8081' }

# Secrets : lecture réservée aux administrateurs, à SYSTEM et au compte de service.
icacls $envFile /inheritance:r /grant:r 'BUILTIN\Administrators:F' 'NT AUTHORITY\SYSTEM:F' 'NT AUTHORITY\LOCAL SERVICE:R' | Out-Null

# 2. Droits : lecture/exécution du paquet, écriture des journaux seulement
icacls $dir /grant 'NT AUTHORITY\LOCAL SERVICE:(OI)(CI)RX' | Out-Null
$logs = Join-Path $dir 'logs'
New-Item -ItemType Directory -Force -Path $logs | Out-Null
icacls $logs /grant 'NT AUTHORITY\LOCAL SERVICE:(OI)(CI)M' | Out-Null

# 3. Tâche de démarrage (run-server.ps1 relance le serveur après tout arrêt)
$runner = Join-Path $dir 'run-server.ps1'
if (-not (Test-Path $runner)) { throw "run-server.ps1 introuvable dans $dir" }
$action = New-ScheduledTaskAction -Execute 'powershell.exe' `
    -Argument "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File `"$runner`"" -WorkingDirectory $dir
$trigger = New-ScheduledTaskTrigger -AtStartup
$principal = New-ScheduledTaskPrincipal -UserId 'NT AUTHORITY\LOCAL SERVICE' -LogonType ServiceAccount
$settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
    -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1) -MultipleInstances IgnoreNew
if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
    # Arrêter le superviseur d'abord, sinon il relance le serveur.
    Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
    Get-Process gstock27-backend -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
}
Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Out-Null
Write-Host "Tâche « $TaskName » enregistrée (démarrage de Windows, relance automatique)."

# 4. Pare-feu
if ($OpenFirewall) {
    $rule = "GStock27 (TCP $port)"
    Get-NetFirewallRule -DisplayName $rule -ErrorAction SilentlyContinue | Remove-NetFirewallRule
    New-NetFirewallRule -DisplayName $rule -Direction Inbound -Protocol TCP -LocalPort $port -Action Allow -Profile Private, Domain | Out-Null
    Write-Host "Pare-feu : port $port ouvert sur les réseaux privés et de domaine."
}

# 5. Démarrage et contrôle
Start-ScheduledTask -TaskName $TaskName
$ok = $false
for ($i = 0; $i -lt 30 -and -not $ok; $i++) {
    Start-Sleep -Seconds 1
    try { $ok = (Invoke-WebRequest -UseBasicParsing -Uri "http://127.0.0.1:$port/api/v1/health" -TimeoutSec 2).StatusCode -eq 200 } catch { $ok = $false }
}
if (-not $ok) { throw "le serveur ne répond pas : consulter $logs\server.log" }
$ips = Get-NetIPAddress -AddressFamily IPv4 -PrefixOrigin Dhcp, Manual -ErrorAction SilentlyContinue | Select-Object -ExpandProperty IPAddress
Write-Host "GStock27 démarré. Sur ce PC : http://localhost:$port" -ForegroundColor Green
foreach ($ip in $ips) { Write-Host "Depuis les caisses du réseau local : http://${ip}:$port" }
Write-Host 'Pensez à planifier les sauvegardes : scripts\register-backup-task.ps1 (voir docs\sauvegardes.md).'
