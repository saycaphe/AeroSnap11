$ErrorActionPreference = "Stop"

# Require Administrator privileges for clean system uninstall
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "uninstall-system.ps1 must be run as Administrator."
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

$installDir = Join-Path $env:ProgramFiles "AeroSnap11"
$legacyDir  = "C:\ProgramData\AeroSnap11"
$taskName   = "AeroSnap11"
$errors     = New-Object System.Collections.Generic.List[string]

# 1. Stop ONLY AeroSnap11 processes launched from installed directories
$wmiProcs = Get-WmiObject Win32_Process -Filter "Name='AeroSnap11.exe'" -ErrorAction SilentlyContinue
foreach ($wp in $wmiProcs) {
    if ($wp.ExecutablePath -and ($wp.ExecutablePath -like "$installDir\*" -or $wp.ExecutablePath -like "$legacyDir\*")) {
        try {
            Stop-Process -Id $wp.ProcessId -Force -ErrorAction Stop
        } catch {
            $errors.Add("Failed to stop PID $($wp.ProcessId): $($_.Exception.Message)")
        }
    }
}
Start-Sleep -Milliseconds 350

# 2. Remove Scheduled Task and HKCU Run entry
$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
if (Get-Command Unregister-ScheduledTask -ErrorAction SilentlyContinue) {
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue
        if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) {
            $errors.Add("Scheduled Task '$taskName' could not be removed.")
        }
    }
} else {
    cmd /c "schtasks /Query /TN $taskName >nul 2>&1"
    if ($LASTEXITCODE -eq 0) {
        cmd /c "schtasks /Delete /TN $taskName /F >nul 2>&1"
        if ($LASTEXITCODE -ne 0) { $errors.Add("schtasks /Delete failed for '$taskName'.") }
    }
}
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "AeroSnap11" -ErrorAction SilentlyContinue
$ErrorActionPreference = $prevEap

# 3. Allowlist + SHA-256 manifest verified removal ONLY (never deletes user-modified or unknown files!)
$productAllowList = New-Object System.Collections.Generic.HashSet[string]([System.StringComparer]::OrdinalIgnoreCase)
foreach ($af in @("AeroSnap11.exe", "HUONG-DAN-SU-DUNG.md", "USER-GUIDE.md", "LICENSE", "install-manifest.txt")) {
    [void]$productAllowList.Add($af)
}

function Remove-InstalledDirSafely([string]$Dir, [bool]$RequireManifestHash) {
    if (-not (Test-Path -LiteralPath $Dir)) { return }
    $dItem = Get-Item -LiteralPath $Dir -Force
    if (($dItem.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
        $errors.Add("Refusing to remove reparse point directory: $Dir")
        return
    }
    $manifestHashes = @{}
    $manifestPath = Join-Path $Dir "install-manifest.txt"
    $hasManifest = Test-Path -LiteralPath $manifestPath
    if ($hasManifest) {
        foreach ($line in (Get-Content -LiteralPath $manifestPath -ErrorAction SilentlyContinue)) {
            $parts = $line -split '\|', 2
            if ($parts.Count -eq 2) {
                $name = $parts[0].Trim()
                $hash = $parts[1].Trim().ToUpperInvariant()
                if ($name -and ($name -notmatch '[\\/:]') -and $productAllowList.Contains($name)) {
                    $manifestHashes[$name] = $hash
                }
            }
        }
    }

    foreach ($fname in $productAllowList) {
        if ($fname -eq "install-manifest.txt") { continue }
        $full = Join-Path $Dir $fname
        if (-not (Test-Path -LiteralPath $full)) { continue }
        if ($hasManifest -and $manifestHashes.ContainsKey($fname)) {
            $expected = $manifestHashes[$fname]
            if ($expected -match '^[0-9A-F]{64}$') {
                $actual = Get-FileSha256Hex $full
                if ($actual -ne $expected) {
                    Write-Output ("NOTE: Preserved user-modified file '$full' (SHA-256 differs from install manifest).")
                    continue
                }
            }
        } elseif ($RequireManifestHash) {
            Write-Output ("NOTE: Preserved unlisted file '$full' (missing from install manifest).")
            continue
        }
        try {
            Remove-Item -LiteralPath $full -Force -ErrorAction Stop
        } catch {
            $errors.Add("Could not delete '$full': $($_.Exception.Message)")
        }
    }

    if ($hasManifest) {
        try { Remove-Item -LiteralPath $manifestPath -Force -ErrorAction Stop } catch { $errors.Add("Could not delete manifest '$manifestPath'") }
    }

    # Remove directory ONLY if completely empty
    $remaining = @(Get-ChildItem -LiteralPath $Dir -Force -ErrorAction SilentlyContinue)
    if ($remaining.Count -eq 0) {
        try {
            Remove-Item -LiteralPath $Dir -Force -ErrorAction Stop
        } catch {
            $errors.Add("Could not remove empty directory '$Dir': $($_.Exception.Message)")
        }
    } else {
        Write-Output ("NOTE: Kept non-empty directory '$Dir' containing " + $remaining.Count + " user/modified item(s).")
    }
}

Remove-InstalledDirSafely $installDir $true
Remove-InstalledDirSafely $legacyDir  $false

if ($errors.Count -eq 0 -and -not (Test-Path -LiteralPath (Join-Path $installDir "AeroSnap11.exe"))) {
    Write-Output "AEROSNAP11_UNINSTALLED=True"
    exit 0
} else {
    Write-Output "AEROSNAP11_UNINSTALLED=False"
    foreach ($e in $errors) { Write-Output ("ERROR: " + $e) }
    exit 1
}
