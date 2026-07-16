$ErrorActionPreference = "Stop"
$repositoryRoot = Split-Path -Parent $PSScriptRoot
$resourceDirectory = Join-Path $repositoryRoot "apps\desktop\src-tauri\resources"
$releaseDirectory = Join-Path $repositoryRoot "target\release"

Push-Location $repositoryRoot
try {
    cargo build --release -p locked-mode-service -p locked-mode-bridge
    if ($LASTEXITCODE -ne 0) {
        throw "The service and native bridge release build failed."
    }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $resourceDirectory | Out-Null
Copy-Item -Force (Join-Path $releaseDirectory "locked-mode-service.exe") $resourceDirectory
Copy-Item -Force (Join-Path $releaseDirectory "locked-mode-bridge.exe") $resourceDirectory
