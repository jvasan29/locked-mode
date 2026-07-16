[CmdletBinding()]
param(
    [string]$ChromeExtensionId = "",
    [string]$EdgeExtensionId = ""
)

$ErrorActionPreference = "Stop"
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw "Run this script from an elevated PowerShell window."
}

$root = Split-Path -Parent $PSScriptRoot
$installDir = Join-Path $env:ProgramFiles "LockedMode"
$dataDir = Join-Path $env:ProgramData "LockedMode"
$releaseDir = Join-Path $root "target\release"

Push-Location $root
try {
    cargo build --release -p locked-mode-service -p locked-mode-bridge
    if ($LASTEXITCODE -ne 0) { throw "Rust release build failed." }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $installDir, $dataDir | Out-Null
Copy-Item -Force (Join-Path $releaseDir "locked-mode-service.exe") $installDir
Copy-Item -Force (Join-Path $releaseDir "locked-mode-bridge.exe") $installDir
& icacls.exe $dataDir /inheritance:r /grant:r "SYSTEM:(OI)(CI)F" "Administrators:(OI)(CI)F" "Users:(OI)(CI)M" | Out-Null

$service = Join-Path $installDir "locked-mode-service.exe"
& $service install

$hostName = "dev.lockedmode.native"
$bridgePath = (Join-Path $installDir "locked-mode-bridge.exe").Replace("\", "\\")
$manifestDir = Join-Path $dataDir "native-hosts"
New-Item -ItemType Directory -Force -Path $manifestDir | Out-Null

$chromiumOrigins = @()
if ($ChromeExtensionId) { $chromiumOrigins += "chrome-extension://$ChromeExtensionId/" }
if ($EdgeExtensionId) { $chromiumOrigins += "chrome-extension://$EdgeExtensionId/" }
if ($chromiumOrigins.Count -gt 0) {
    $chromiumManifest = @{
        name = $hostName
        description = "Locked Mode native messaging bridge"
        path = $bridgePath
        type = "stdio"
        allowed_origins = $chromiumOrigins
    } | ConvertTo-Json -Depth 4
    $chromiumPath = Join-Path $manifestDir "chromium.json"
    Set-Content -Encoding UTF8 $chromiumPath $chromiumManifest
    New-Item -Force "HKLM:\Software\Google\Chrome\NativeMessagingHosts\$hostName" | Out-Null
    Set-Item "HKLM:\Software\Google\Chrome\NativeMessagingHosts\$hostName" $chromiumPath
    New-Item -Force "HKLM:\Software\Microsoft\Edge\NativeMessagingHosts\$hostName" | Out-Null
    Set-Item "HKLM:\Software\Microsoft\Edge\NativeMessagingHosts\$hostName" $chromiumPath
}

$firefoxManifest = @{
    name = $hostName
    description = "Locked Mode native messaging bridge"
    path = $bridgePath
    type = "stdio"
    allowed_extensions = @("extension@lockedmode.dev")
} | ConvertTo-Json -Depth 4
$firefoxPath = Join-Path $manifestDir "firefox.json"
Set-Content -Encoding UTF8 $firefoxPath $firefoxManifest
New-Item -Force "HKLM:\Software\Mozilla\NativeMessagingHosts\$hostName" | Out-Null
Set-Item "HKLM:\Software\Mozilla\NativeMessagingHosts\$hostName" $firefoxPath

Write-Host "Locked Mode service and native host installed." -ForegroundColor Green
if ($chromiumOrigins.Count -eq 0) {
    Write-Warning "Chrome/Edge native messaging was not registered. Reload the unpacked extension, copy its ID, and rerun this script with -ChromeExtensionId or -EdgeExtensionId."
}
