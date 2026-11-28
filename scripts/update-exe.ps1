Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

Write-Host "1. Stopping running app and dummy-runner instances..." -ForegroundColor Cyan
Get-Process -Name "discord-quest-completer" -ErrorAction SilentlyContinue | Stop-Process -Force
Get-Process -Name "dummy-runner" -ErrorAction SilentlyContinue | Stop-Process -Force

Write-Host "2. Building dummy-runner in release mode..." -ForegroundColor Cyan
cargo build --release --manifest-path "dummy-runner\Cargo.toml"

$runnerBuilt = "dummy-runner\target\release\dummy-runner.exe"
$runnerResource = "src-tauri\resources\dummy-runner.exe"

New-Item -ItemType Directory -Force -Path "src-tauri\resources" | Out-Null
Copy-Item -Path $runnerBuilt -Destination $runnerResource -Force

Write-Host "3. Building release Tauri executable..." -ForegroundColor Cyan
pnpm tauri build --config '{\"bundle\":{\"active\":false}}'

$appBuilt = "src-tauri\target\release\discord-quest-completer.exe"
$standaloneDir = "dist-standalone"
$standaloneResources = Join-Path $standaloneDir "resources"

New-Item -ItemType Directory -Force -Path $standaloneResources | Out-Null
Copy-Item -Path $appBuilt -Destination (Join-Path $standaloneDir "discord-quest-completer.exe") -Force
Copy-Item -Path $runnerResource -Destination (Join-Path $standaloneResources "dummy-runner.exe") -Force

Write-Host "Done! Updated standalone build in '$standaloneDir'." -ForegroundColor Green