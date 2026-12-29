param(
    [string]$SourceDir = $PSScriptRoot,
    [string]$TargetUser = $env:USERNAME
)
$ErrorActionPreference = "Stop"

$installDir = "C:\ProgramData\AeroSnap11"
$targetExe  = Join-Path $installDir "AeroSnap11.exe"
$taskName   = "AeroSnap11"

# 1. Cleanly retire older SnapZones0 / Win10DisplayMemory tasks & processes (now unified into AeroSnap11!)
Stop-Process -Name "AeroSnap11", "SnapZones0", "Win10DisplayMemory" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
foreach ($oldTask in @("Win10DisplayMemory", "SnapZones0-Win11Engine", "AeroSnap11")) {
    if (Get-Command Unregister-ScheduledTask -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskName $oldTask -Confirm:$false -ErrorAction SilentlyContinue
    } else {
        cmd /c "schtasks /Delete /TN $oldTask /F >nul 2>&1"
    }
}
$ErrorActionPreference = $prevEap
foreach ($oldRun in @("SnapZones0", "AeroSnap11")) {
    Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name $oldRun -ErrorAction SilentlyContinue
}

# 2. Copy AeroSnap11.exe + bilingual guides into C:\ProgramData\AeroSnap11
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
$srcExe = Join-Path $SourceDir "AeroSnap11.exe"
if (-not (Test-Path $srcExe)) {
    $srcExe = Join-Path $SourceDir "target\release\AeroSnap11.exe"
}
if ((Resolve-Path $srcExe).Path -ne $targetExe) {
    Copy-Item -Force $srcExe $targetExe
}
foreach ($doc in @("HUONG-DAN-SU-DUNG.md", "USER-GUIDE.md")) {
    $srcDoc = Join-Path $SourceDir $doc
    if ((Test-Path $srcDoc) -and ((Resolve-Path $srcDoc).Path -ne (Join-Path $installDir $doc))) {
        Copy-Item -Force $srcDoc $installDir
    }
}

# 3. Register native Windows background Logon task (works on Win10/11 AND Windows 7 SP1!)
if (Get-Command Register-ScheduledTask -ErrorAction SilentlyContinue) {
    $action    = New-ScheduledTaskAction -Execute $targetExe
    $trigger   = New-ScheduledTaskTrigger -AtLogOn -User $TargetUser
    $principal = New-ScheduledTaskPrincipal -UserId $TargetUser -LogonType Interactive -RunLevel Highest
    $settings  = New-ScheduledTaskSettingsSet `
        -AllowStartIfOnBatteries `
        -DontStopIfGoingOnBatteries `
        -ExecutionTimeLimit (New-TimeSpan -Seconds 0) `
        -MultipleInstances IgnoreNew `
        -RestartCount 3 `
        -RestartInterval (New-TimeSpan -Minutes 1)
    Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Description "AeroSnap11 — Unified Windows 11 Multi-Window & Multi-Monitor Engine for Windows 7 SP1 / 10 / 11" -Force | Out-Null
    Start-ScheduledTask -TaskName $taskName
} else {
    # Windows 7 SP1 fallback (schtasks CLI)
    schtasks /Create /TN $taskName /TR "`"$targetExe`"" /SC ONLOGON /RL HIGHEST /F | Out-Null
    schtasks /Run /TN $taskName | Out-Null
}

Start-Sleep -Milliseconds 1200
$p = Get-Process -Name "AeroSnap11" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($p) {
    Write-Output ("AEROSNAP11_SYSTEM_OK=True PID=" + $p.Id + " SESSION=" + $p.SessionId + " PRIV_MB=" + [math]::Round($p.PrivateMemorySize64/1MB,2) + " WS_MB=" + [math]::Round($p.WorkingSet64/1MB,2))
} else {
    Write-Output "AEROSNAP11_SYSTEM_OK=False"
}
