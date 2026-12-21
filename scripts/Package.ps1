[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$items=Join-Path (Split-Path -Parent $root) 'fantasysim-items'
Push-Location $root
try {
    cargo build --locked --release -p observer-preview
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $run=Join-Path $root ('target/packages/'+(Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    $stage=Join-Path $run 'Alder Vale'
    $check=Join-Path $run 'Extracted copy'
    $zip="$stage.zip"
    New-Item -ItemType Directory -Path $stage | Out-Null
    Copy-Item -LiteralPath 'target/release/observer-preview.exe' -Destination $stage
    Copy-Item -LiteralPath (Join-Path $items 'fixtures/observer/v1/terrain.json') -Destination $stage
    foreach ($doc in 'Alder-Vale.md','Generations.md','Creator.md','Three-Neighborhoods.md','Lantern-Street.md','The-Breach.md') {
        Copy-Item -LiteralPath $doc -Destination $stage
    }
    @'
@echo off
setlocal
"%~dp0observer-preview.exe" "%~dp0terrain.json"
if errorlevel 1 (
  echo Alder Vale could not start. Keep the extracted files together.
  pause
  exit /b 1
)
'@ | Set-Content -LiteralPath (Join-Path $stage 'Play.cmd') -Encoding ASCII
    @'
Fantasy Observer   /   Alder Vale   /   Windows playtest

Extract the whole ZIP and run Play.cmd. The game starts empty and paused.
Press F1 for the guide, accessibility and a village start. Space runs time.
Your treasury starts with 20,000 crowns. L opens supply and O opens goals.
F5 saves and F9 reloads. H opens Generations. Pin before a large jump.
This build starts fresh in %LOCALAPPDATA%\FantasyObserver\Meadow-v13.
See Alder-Vale.md for the full guide. Use a graphics adapter supported by wgpu.
'@ | Set-Content -LiteralPath (Join-Path $stage 'Read me.txt') -Encoding ASCII
    Compress-Archive -LiteralPath $stage -DestinationPath $zip
    Expand-Archive -LiteralPath $zip -DestinationPath $check
    $copy=Join-Path $check 'Alder Vale'
    foreach ($file in Get-ChildItem -LiteralPath $stage -File) {
        $other=Join-Path $copy $file.Name
        if ((Get-FileHash -LiteralPath $other).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) { throw "Mismatch in $other" }
    }
    $proof=Join-Path $run 'capture'
    New-Item -ItemType Directory -Path $proof | Out-Null
    Push-Location $check
    try {
        & (Join-Path $copy 'observer-preview.exe') (Join-Path $copy 'terrain.json') --capture $proof
        if ($LASTEXITCODE) { throw 'Extracted runtime failed' }
        foreach ($name in 'meadow','lantern_food','history_family','creator_access','vale_seasons') {
            if (!(Test-Path -LiteralPath (Join-Path $proof "$name.png"))) { throw "Missing $name" }
        }
    } finally { Pop-Location }
    (Get-FileHash -LiteralPath $zip).Hash | Set-Content -LiteralPath "$zip.sha256" -Encoding ASCII
    Write-Host "Verified $zip"
} finally { Pop-Location }
