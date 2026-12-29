$ErrorActionPreference = "Continue"
Stop-Process -Name "AeroSnap11" -Force -ErrorAction SilentlyContinue
schtasks /Delete /TN "AeroSnap11" /F 2>$null | Out-Null
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "AeroSnap11" -ErrorAction SilentlyContinue
Remove-Item "C:\ProgramData\AeroSnap11" -Recurse -Force -ErrorAction SilentlyContinue
Write-Output "AEROSNAP11_UNINSTALLED=True"
