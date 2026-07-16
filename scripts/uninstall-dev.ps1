$ErrorActionPreference = "Stop"
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "Run this script from an elevated PowerShell window."
}
$service = Join-Path $env:ProgramFiles "LockedMode\locked-mode-service.exe"
if (Test-Path $service) { & $service uninstall }
if ($LASTEXITCODE -ne 0) { throw "Uninstall refused. An active strict session may still be running." }
Remove-Item -Recurse -Force "HKLM:\Software\Google\Chrome\NativeMessagingHosts\dev.lockedmode.native" -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "HKLM:\Software\Microsoft\Edge\NativeMessagingHosts\dev.lockedmode.native" -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "HKLM:\Software\Mozilla\NativeMessagingHosts\dev.lockedmode.native" -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force (Join-Path $env:ProgramFiles "LockedMode") -ErrorAction SilentlyContinue
Write-Host "Locked Mode development installation removed. Local activity data was preserved." -ForegroundColor Green
