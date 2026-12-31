[CmdletBinding()]
param([ValidatePattern('^[0-9]{8}-[0-9]{6}-[0-9]{3}$')][string]$Review)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --locked --release -p observer-preview
    if ($LASTEXITCODE) { throw 'Release build failed' }
    $run=Join-Path $root ('target/packages/'+(Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    $stage=Join-Path $run 'Alder Vale'
    $check=Join-Path $run 'Extracted copy'
    $zip=Join-Path $run "Alder-Vale-0.2.0-rc.3.zip"
    New-Item -ItemType Directory -Path $stage | Out-Null
    Copy-Item -LiteralPath 'target/release/fantasy-observer.exe' -Destination $stage
    Copy-Item -LiteralPath 'preview/Font-License.txt' -Destination $stage
    foreach ($doc in 'Playtest.md','Alder-Vale.md','Generations.md','Creator.md','Three-Neighborhoods.md','Lantern-Street.md','The-Breach.md') {
        Copy-Item -LiteralPath $doc -Destination $stage
    }
    @'
@echo off
setlocal
"%~dp0fantasy-observer.exe"
if errorlevel 1 (
  echo Alder Vale could not start. Keep the extracted files together.
  pause
  exit /b 1
)
'@ | Set-Content -LiteralPath (Join-Path $stage 'Play.cmd') -Encoding ASCII
    @'
Fantasy Observer   /   Alder Vale   /   Windows playtest 0.2.0-rc.3

Extract the ZIP and double-click fantasy-observer.exe. Choose New Game, then First Settlement or Free Play.
In New Game, Terrain cycles the Free Play landscape.
Left-drag roads and zones. Click gold controls or skip with Esc. After the lesson,
press F1 for the guide, accessibility and a village start. Space runs time.
Your treasury starts with 20,000 crowns. L opens supply and O opens goals.
F5 saves and F9 reloads. H opens Generations. Pin before a large jump.
This build starts fresh in %LOCALAPPDATA%\FantasyObserver\Meadow-v16.
F1 controls optional bells and shows the caption log. F11 cycles sound levels.
This local candidate has not completed human or clean-machine acceptance.
See Playtest.md for independent evaluation and Alder-Vale.md for the full guide. Use a graphics adapter supported by wgpu.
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
        & (Join-Path $copy 'fantasy-observer.exe') --capture $proof | Out-Host
        if ($LASTEXITCODE) { throw 'Extracted runtime failed' }
        foreach ($name in 'meadow','lantern_food','history_family','creator_access','vale_seasons') {
            if (!(Test-Path -LiteralPath (Join-Path $proof "$name.png"))) { throw "Missing $name" }
        }
    } finally { Pop-Location }
    if ($Review) {
        $reference=Join-Path $root "target/reviews/$Review"
        $verified=Get-Content -LiteralPath (Join-Path $reference 'report.json') -Raw | ConvertFrom-Json
        if ($verified.status -ne 'passed' -or $verified.prebuilt) {throw 'Full source verification required'}
        $images=@(Get-ChildItem -LiteralPath $reference -Filter '*.png')
        if ($images.Count -lt 202 -or $images.Count -ne @(Get-ChildItem -LiteralPath $proof -Filter '*.png').Count) {throw 'Incomplete image set'}
        foreach ($image in $images) {
            if ((Get-FileHash -LiteralPath $image.FullName).Hash -ne (Get-FileHash -LiteralPath (Join-Path $proof $image.Name)).Hash) {throw "Image mismatch $($image.Name)"}
        }
        $metro=Join-Path $run 'metro.json'
        # Capture stdout explicitly for the Windows GUI subsystem on both PowerShell editions.
        $process=Start-Process -WindowStyle Hidden -FilePath (Join-Path $copy 'fantasy-observer.exe') -ArgumentList '--metro-check' -RedirectStandardOutput $metro -Wait -PassThru
        if ($process.ExitCode -ne 0) {throw 'Extracted metropolitan check failed'}
        $m=Get-Content -LiteralPath $metro -Raw | ConvertFrom-Json
        if (!$m.matched -or $m.people -lt 10000 -or $m.unlimited -ne $false -or $m.runs.Count -ne 3) {throw 'Invalid metropolitan results'}
        [ordered]@{version='0.2.0-rc.3';review=$Review;matching_images=$images.Count;people=$m.people;replay=$m.matched;public_release='hold';sha256=(Get-FileHash -LiteralPath $zip).Hash} |
            ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'candidate.json') -Encoding UTF8
    }
    (Get-FileHash -LiteralPath $zip).Hash | Set-Content -LiteralPath "$zip.sha256" -Encoding ASCII
    Write-Host "Verified $zip"
} finally { Pop-Location }
