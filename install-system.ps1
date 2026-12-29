param(
    [string]$SourceDir = "",
    [string]$TargetUser = ""
)
$ErrorActionPreference = "Stop"

# 0. Require Administrator privileges
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "install-system.ps1 must be run as Administrator."
}

# Win7 PowerShell 2.0 compatible script directory resolution
if (-not $SourceDir) {
    $SourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path
}
if (-not $TargetUser) {
    $TargetUser = "$env:USERDOMAIN\$env:USERNAME"
}

function Get-FileSha256Hex([string]$Path) {
    $sha = [System.Security.Cryptography.SHA256]::Create()
    $fs = [System.IO.File]::OpenRead($Path)
    try {
        $hash = $sha.ComputeHash($fs)
        return ([System.BitConverter]::ToString($hash) -replace '-', '').ToUpperInvariant()
    } finally {
        $fs.Dispose()
        $sha.Dispose()
    }
}

function Assert-NotReparsePoint([string]$Path) {
    if (Test-Path -LiteralPath $Path) {
        $item = Get-Item -LiteralPath $Path -Force
        if (($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw "Security abort: '$Path' is a symlink/junction (ReparsePoint)."
        }
    }
}

# Well-known locale-independent SIDs (works on English, Vietnamese, Japanese, German Windows!)
$sidSystem = New-Object System.Security.Principal.SecurityIdentifier("S-1-5-18")
$sidAdmins = New-Object System.Security.Principal.SecurityIdentifier("S-1-5-32-544")
$sidUsers  = New-Object System.Security.Principal.SecurityIdentifier("S-1-5-32-545")

function Assert-StrictAcl([string]$Path, [bool]$IsDirectory) {
    Assert-NotReparsePoint $Path
    $acl = Get-Acl -LiteralPath $Path
    $ownerSid = $acl.GetOwner([System.Security.Principal.SecurityIdentifier]).Value
    if ($ownerSid -ne "S-1-5-18" -and $ownerSid -ne "S-1-5-32-544" -and ($ownerSid -notlike "S-1-5-80-*")) {
        throw "Security abort: unexpected owner SID '$ownerSid' on '$Path'."
    }
    $writeMask = [int](
        [System.Security.AccessControl.FileSystemRights]::WriteData -bor
        [System.Security.AccessControl.FileSystemRights]::AppendData -bor
        [System.Security.AccessControl.FileSystemRights]::WriteExtendedAttributes -bor
        [System.Security.AccessControl.FileSystemRights]::WriteAttributes -bor
        [System.Security.AccessControl.FileSystemRights]::Delete -bor
        [System.Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles -bor
        [System.Security.AccessControl.FileSystemRights]::ChangePermissions -bor
        [System.Security.AccessControl.FileSystemRights]::TakeOwnership
    )
    foreach ($rule in $acl.Access) {
        $ruleSid = $rule.IdentityReference.Translate([System.Security.Principal.SecurityIdentifier]).Value
        $isAllowedSid = ($ruleSid -eq "S-1-5-18") -or ($ruleSid -eq "S-1-5-32-544") -or ($ruleSid -eq "S-1-5-32-545")
        if (-not $isAllowedSid) {
            throw "Security abort: unexpected ACL principal SID '$ruleSid' on '$Path'."
        }
        $hasWrite = (([int]$rule.FileSystemRights) -band $writeMask) -ne 0
        if ($ruleSid -eq "S-1-5-32-545" -and $hasWrite -and $rule.AccessControlType -eq [System.Security.AccessControl.AccessControlType]::Allow) {
            throw "Security abort: Users SID has write/delete permission on '$Path'."
        }
    }
}

function Set-HardenedDirAcl([string]$Dir) {
    $acl = New-Object System.Security.AccessControl.DirectorySecurity
    $acl.SetOwner($sidAdmins)
    # Strip all inherited AND pre-existing explicit ACEs cleanly
    $acl.SetAccessRuleProtection($true, $false)
    $inh = [System.Security.AccessControl.InheritanceFlags]::ContainerInherit -bor [System.Security.AccessControl.InheritanceFlags]::ObjectInherit
    $prop = [System.Security.AccessControl.PropagationFlags]::None
    $allow = [System.Security.AccessControl.AccessControlType]::Allow
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule($sidSystem, [System.Security.AccessControl.FileSystemRights]::FullControl, $inh, $prop, $allow)))
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule($sidAdmins, [System.Security.AccessControl.FileSystemRights]::FullControl, $inh, $prop, $allow)))
    $acl.AddAccessRule((New-Object System.Security.AccessControl.FileSystemAccessRule($sidUsers,  [System.Security.AccessControl.FileSystemRights]::ReadAndExecute, $inh, $prop, $allow)))
    Set-Acl -LiteralPath $Dir -AclObject $acl
}

# 1. PREFLIGHT: Verify source binary, PE x64 signature, SHA-256, and TargetUser SID BEFORE touching existing install
$srcExe = Join-Path $SourceDir "AeroSnap11.exe"
if (-not (Test-Path -LiteralPath $srcExe)) {
    $srcExe = Join-Path $SourceDir "target\release\AeroSnap11.exe"
}
if (-not (Test-Path -LiteralPath $srcExe)) {
    throw "Preflight failed: AeroSnap11.exe not found under '$SourceDir'."
}
$bytes = [System.IO.File]::ReadAllBytes($srcExe)
if ($bytes.Length -lt 16384 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
    throw "Preflight failed: '$srcExe' is not a valid PE executable."
}
$peOff = [System.BitConverter]::ToInt32($bytes, 0x3C)
if ($peOff -lt 64 -or ($peOff + 6) -ge $bytes.Length -or $bytes[$peOff] -ne 0x50 -or $bytes[$peOff + 1] -ne 0x45) {
    throw "Preflight failed: invalid PE header in '$srcExe'."
}
$machine = [System.BitConverter]::ToUInt16($bytes, $peOff + 4)
if ($machine -ne 0x8664) {
    throw "Preflight failed: expected x64 PE (0x8664), got 0x$($machine.ToString('X4'))."
}
$srcSha = Get-FileSha256Hex $srcExe

try {
    $nt = New-Object System.Security.Principal.NTAccount($TargetUser)
    $sid = $nt.Translate([System.Security.Principal.SecurityIdentifier])
    $resolvedUser = $sid.Translate([System.Security.Principal.NTAccount]).Value
    $resolvedSid = $sid.Value
} catch {
    throw "Preflight failed: TargetUser '$TargetUser' could not be resolved to a valid Windows account."
}

$installDir   = Join-Path $env:ProgramFiles "AeroSnap11"
$targetExe    = Join-Path $installDir "AeroSnap11.exe"
$backupExe    = Join-Path $installDir "AeroSnap11.exe.rollback"
$manifestPath = Join-Path $installDir "install-manifest.txt"
$backupMan    = Join-Path $installDir "install-manifest.txt.rollback"
$taskName     = "AeroSnap11"

Assert-NotReparsePoint $installDir
Assert-NotReparsePoint $targetExe
if (Test-Path -LiteralPath $installDir) {
    $existingOwner = (Get-Acl -LiteralPath $installDir).GetOwner([System.Security.Principal.SecurityIdentifier]).Value
    if ($existingOwner -ne "S-1-5-18" -and $existingOwner -ne "S-1-5-32-544" -and ($existingOwner -notlike "S-1-5-80-*")) {
        throw "Security abort: unexpected owner SID '$existingOwner' on existing '$installDir'."
    }
}

# 2. CREATE & HARDEN DIRECTORY ACL (removes all stray explicit ACEs + verifies strictly)
if (-not (Test-Path -LiteralPath $installDir)) {
    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
}
Set-HardenedDirAcl $installDir
Assert-StrictAcl $installDir $true

# 3. STAGED DEPLOY + PROCESS VERIFICATION BEFORE REMOVING ROLLBACK OR LEGACY INSTALLS (P1-NEW-02)
$hadExisting = Test-Path -LiteralPath $targetExe
$hadManifest = Test-Path -LiteralPath $manifestPath
$verifiedProc = $null
$dstSha = ""

try {
    $running = Get-WmiObject Win32_Process -Filter "Name='AeroSnap11.exe'" -ErrorAction SilentlyContinue
    foreach ($rp in $running) {
        if ($rp.ExecutablePath -and ($rp.ExecutablePath -like "$installDir\*" -or $rp.ExecutablePath -like "C:\ProgramData\AeroSnap11\*")) {
            Stop-Process -Id $rp.ProcessId -Force -ErrorAction SilentlyContinue
        }
    }
    Start-Sleep -Milliseconds 350

    if ($hadExisting -and ((Resolve-Path -LiteralPath $srcExe).Path -ne (Resolve-Path -LiteralPath $targetExe).Path)) {
        Copy-Item -LiteralPath $targetExe -Destination $backupExe -Force
    }
    if ($hadManifest) {
        Copy-Item -LiteralPath $manifestPath -Destination $backupMan -Force
    }
    if (-not $hadExisting -or ((Resolve-Path -LiteralPath $srcExe).Path -ne (Resolve-Path -LiteralPath $targetExe).Path)) {
        Copy-Item -LiteralPath $srcExe -Destination $targetExe -Force
    }

    $dstSha = Get-FileSha256Hex $targetExe
    if ($dstSha -ne $srcSha) {
        throw "Integrity check failed: destination SHA-256 ($dstSha) != source SHA-256 ($srcSha)."
    }

    $manifestLines = New-Object System.Collections.Generic.List[string]
    $manifestLines.Add("AeroSnap11.exe|$dstSha")
    $installedFiles = New-Object System.Collections.Generic.List[string]
    $installedFiles.Add($targetExe)

    foreach ($doc in @("HUONG-DAN-SU-DUNG.md", "USER-GUIDE.md", "LICENSE")) {
        $srcDoc = Join-Path $SourceDir $doc
        $dstDoc = Join-Path $installDir $doc
        if (Test-Path -LiteralPath $srcDoc) {
            if (-not (Test-Path -LiteralPath $dstDoc) -or ((Resolve-Path -LiteralPath $srcDoc).Path -ne (Resolve-Path -LiteralPath $dstDoc).Path)) {
                Copy-Item -LiteralPath $srcDoc -Destination $dstDoc -Force
            }
            $manifestLines.Add("$doc|$(Get-FileSha256Hex $dstDoc)")
            $installedFiles.Add($dstDoc)
        }
    }
    $manifestLines.Add("install-manifest.txt|MANIFEST")
    [System.IO.File]::WriteAllLines($manifestPath, $manifestLines.ToArray(), (New-Object System.Text.UTF8Encoding($false)))
    $installedFiles.Add($manifestPath)

    # Re-apply & verify strict DACL on directory AND EVERY installed file (P1-NEW-03)
    Set-HardenedDirAcl $installDir
    Assert-StrictAcl $installDir $true
    foreach ($f in $installedFiles) {
        Assert-StrictAcl $f $false
    }

    # 4. REGISTER & LAUNCH SCHEDULED TASK (Win8+/10/11 OR Win7 SP1 schtasks XML fallback)
    if (Get-Command Register-ScheduledTask -ErrorAction SilentlyContinue) {
        $action    = New-ScheduledTaskAction -Execute $targetExe
        $trigger   = New-ScheduledTaskTrigger -AtLogOn -User $resolvedUser
        $principalTask = New-ScheduledTaskPrincipal -UserId $resolvedUser -LogonType Interactive -RunLevel Highest
        $settings  = New-ScheduledTaskSettingsSet `
            -AllowStartIfOnBatteries `
            -DontStopIfGoingOnBatteries `
            -ExecutionTimeLimit (New-TimeSpan -Seconds 0) `
            -MultipleInstances IgnoreNew `
            -RestartCount 3 `
            -RestartInterval (New-TimeSpan -Minutes 1)
        Register-ScheduledTask -TaskName $taskName -Action $action -Trigger $trigger -Principal $principalTask -Settings $settings -Description "AeroSnap11 - Windows 11-inspired Multi-Window & Multi-Monitor Engine" -Force | Out-Null
        Start-ScheduledTask -TaskName $taskName
    } else {
        $xmlPath = Join-Path $env:TEMP "aerosnap11_task.xml"
        $taskXml = @"
<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>AeroSnap11 Window Engine</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>$resolvedUser</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>$resolvedUser</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit></Settings>
  <Actions Context="Author"><Exec><Command>$targetExe</Command></Exec></Actions>
</Task>
"@
        [System.IO.File]::WriteAllText($xmlPath, $taskXml, [System.Text.Encoding]::Unicode)
        try {
            & schtasks.exe /Create /TN $taskName /XML $xmlPath /F | Out-Null
            if ($LASTEXITCODE -ne 0) { throw "schtasks /Create failed with exit $LASTEXITCODE" }
            & schtasks.exe /Run /TN $taskName | Out-Null
        } finally {
            Remove-Item -LiteralPath $xmlPath -Force -ErrorAction SilentlyContinue
        }
    }

    # 5. VERIFY NEW PROCESS PATH & OWNER SID BEFORE COMMITTING (ROLLBACK STILL INTACT!)
    Start-Sleep -Milliseconds 1200
    $wmiProcs = Get-WmiObject Win32_Process -Filter "Name='AeroSnap11.exe'" -ErrorAction SilentlyContinue
    foreach ($wp in $wmiProcs) {
        if ($wp.ExecutablePath -and ($wp.ExecutablePath.Equals($targetExe, [System.StringComparison]::OrdinalIgnoreCase))) {
            $ownerSidOut = ""
            try { $ownerSidOut = $wp.GetOwnerSid().Sid } catch {}
            if (-not $ownerSidOut -or $ownerSidOut -eq $resolvedSid) {
                $verifiedProc = Get-Process -Id $wp.ProcessId -ErrorAction SilentlyContinue
                break
            }
        }
    }
    if (-not $verifiedProc) {
        throw "Verification failed: '$targetExe' did not stay running for '$resolvedUser' (active desktop logon required)."
    }
} catch {
    # Atomic rollback of binary & manifest before propagating error!
    if ($hadExisting -and (Test-Path -LiteralPath $backupExe)) {
        Copy-Item -LiteralPath $backupExe -Destination $targetExe -Force -ErrorAction SilentlyContinue
    }
    if ($hadManifest -and (Test-Path -LiteralPath $backupMan)) {
        Copy-Item -LiteralPath $backupMan -Destination $manifestPath -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $backupExe, $backupMan -Force -ErrorAction SilentlyContinue
    throw
}

# 6. COMMITTED: Remove rollback artifacts & retire legacy installs ONLY AFTER verified success!
Remove-Item -LiteralPath $backupExe, $backupMan -Force -ErrorAction SilentlyContinue
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
foreach ($oldTask in @("Win10DisplayMemory", "SnapZones0-Win11Engine")) {
    if (Get-Command Unregister-ScheduledTask -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskName $oldTask -Confirm:$false -ErrorAction SilentlyContinue
    } else {
        cmd /c "schtasks /Delete /TN $oldTask /F >nul 2>&1"
    }
}
foreach ($oldRun in @("SnapZones0", "AeroSnap11")) {
    Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name $oldRun -ErrorAction SilentlyContinue
}
$legacyDir = "C:\ProgramData\AeroSnap11"
if (Test-Path -LiteralPath $legacyDir) {
    $lItem = Get-Item -LiteralPath $legacyDir -Force
    if (($lItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -eq 0) {
        foreach ($lf in @("AeroSnap11.exe", "HUONG-DAN-SU-DUNG.md", "USER-GUIDE.md", "LICENSE", "install-system.ps1", "uninstall-system.ps1")) {
            $lp = Join-Path $legacyDir $lf
            if (Test-Path -LiteralPath $lp) { Remove-Item -LiteralPath $lp -Force -ErrorAction SilentlyContinue }
        }
        if ((Get-ChildItem -LiteralPath $legacyDir -Force -ErrorAction SilentlyContinue | Measure-Object).Count -eq 0) {
            Remove-Item -LiteralPath $legacyDir -Force -ErrorAction SilentlyContinue
        }
    }
}
$ErrorActionPreference = $prevEap

Write-Output ("AEROSNAP11_SYSTEM_OK=True PID=" + $verifiedProc.Id + " SESSION=" + $verifiedProc.SessionId + " USER=" + $resolvedUser + " PATH=" + $targetExe + " SHA256=" + $dstSha.Substring(0,12) + " PRIV_MB=" + [math]::Round($verifiedProc.PrivateMemorySize64/1MB,2))
