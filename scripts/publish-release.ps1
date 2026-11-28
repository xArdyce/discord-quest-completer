param(
    [Parameter(Mandatory = $true)]
    [string]$Version,

    [string]$Notes = "Windows x64 standalone build including dummy-runner.exe.",

    [switch]$SkipCommit
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$projectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $projectRoot

if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    throw "GitHub CLI ('gh') is not installed or not in PATH. Install it and run 'gh auth login' first."
}

$tag = if ($Version.StartsWith("v")) { $Version } else { "v$Version" }
$zipName = "discord-quest-completer-windows-x64.zip"

Write-Host "1. Rebuilding dummy-runner and Tauri release binaries..." -ForegroundColor Cyan
.\scripts\update-exe.ps1

Write-Host "2. Creating release zip archive ($zipName)..." -ForegroundColor Cyan
if (Test-Path $zipName) {
    Remove-Item $zipName -Force
}
Compress-Archive -Path "dist-standalone\*" -DestinationPath $zipName -Force

if (-not $SkipCommit) {
    Write-Host "3. Committing and pushing repository changes..." -ForegroundColor Cyan
    git add .
    $status = git status --porcelain
    if ($status) {
        git commit -m "Release $tag"
    }
    git push origin main
}

Write-Host "4. Creating GitHub Release $tag and uploading $zipName..." -ForegroundColor Cyan
gh release create $tag $zipName --title $tag --notes $Notes

Write-Host "Published $tag with $zipName!" -ForegroundColor Green