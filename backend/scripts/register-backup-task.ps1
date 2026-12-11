<#
.SYNOPSIS
    Planifie la sauvegarde quotidienne de GStock27 (Planificateur de tâches Windows).

.DESCRIPTION
    Crée ou remplace la tâche « GStock27 - Sauvegarde » qui lance backup.ps1 chaque jour à
    -At, que l'utilisateur soit connecté ou non (S4U : aucun mot de passe stocké, accès réseau
    non garanti → -CopyTo vers un disque local/externe ou un dossier synchronisé de préférence).
    Une exécution manquée (machine éteinte) est rattrapée au démarrage suivant.
    À lancer dans un PowerShell « Exécuter en tant qu'administrateur ».

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File backend\scripts\register-backup-task.ps1 -At 02:00 -OutDir D:\Sauvegardes -CopyTo E:\GStock27
#>
[CmdletBinding()]
param(
    [string]$At = '02:00',
    [string]$OutDir,
    [string]$CopyTo,
    [int]$RetentionDays = 30
)

$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$script = (Resolve-Path (Join-Path $here 'backup.ps1')).Path
$arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$script`" -RetentionDays $RetentionDays"
if ($OutDir) { $arguments += " -OutDir `"$OutDir`"" }
if ($CopyTo) { $arguments += " -CopyTo `"$CopyTo`"" }

$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument $arguments -WorkingDirectory $here
$trigger = New-ScheduledTaskTrigger -Daily -At $At
$principal = New-ScheduledTaskPrincipal -UserId "$env:USERDOMAIN\$env:USERNAME" -LogonType S4U -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Hours 2) -RestartCount 2 -RestartInterval (New-TimeSpan -Minutes 15)

Register-ScheduledTask -TaskName 'GStock27 - Sauvegarde' -Action $action -Trigger $trigger `
    -Principal $principal -Settings $settings -Force | Out-Null
Write-Host "Tâche planifiée : sauvegarde quotidienne à $At ($script)."
Write-Host "Tester maintenant : Start-ScheduledTask -TaskName 'GStock27 - Sauvegarde'"
