[CmdletBinding()]
param([ValidateRange(2,30)][int]$Years=5)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $out=Join-Path $root ('target/beta/'+(Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    New-Item -ItemType Directory -Path $out | Out-Null
    Write-Host "Beta evidence $out"
    function Invoke-FundedTrial([string]$example,[string[]]$options) {
        $log=Join-Path $out "$example.log"
        & cargo run --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example $example -- @options > $log
        if ($LASTEXITCODE) {throw "$example failed. See $log"}
        Get-Content -LiteralPath $log | ForEach-Object {($_ -replace '^seed \d+ ','') | ConvertFrom-Json}
    }
    $growth=@(Invoke-FundedTrial growth @())
    if ($growth.Count -ne 4) {throw 'Missing growth run'}
    foreach ($g in $growth) {
        if ($g.unlimited -ne $false -or !$g.replay -or $g.missed_during_growth -ne 0 -or $g.lowest_projected_cash -le 0) {throw 'Growth regression'}
    }
    $scale=@(Invoke-FundedTrial scale66 @('30','25'))
    if ($scale.Count -ne 2) {throw 'Missing scale run'}
    foreach ($s in $scale) {
        if ($s.live.unlimited -ne $false -or $s.continued.unlimited -ne $false -or !$s.replay -or $s.missed_portions -ne 0 -or $s.low_live_cash -le 0) {throw 'Scale regression'}
    }
    $runs=@(Invoke-FundedTrial endurance @("$Years"))
    $end=@($runs | Where-Object year -eq $Years)
    if ($end.Count -ne 4 -or $runs.Count -ne (4*$Years)) {throw 'Incomplete live campaign'}
    foreach ($r in $runs) {
        if ($r.unlimited -ne $false -or $r.low -le 0 -or $r.arrears -ne 0 -or $r.missed -ne 0 -or $r.quarterly_replays -ne (4*$r.year)) {throw "Live regression at seed $($r.seed), year $($r.year)"}
    }
    foreach ($seed in 46,91) {
        $pair=@($end|Where-Object seed -eq $seed)
        $assisted=@($pair|Where-Object managed -eq $true)
        $local=@($pair|Where-Object managed -eq $false)
        if ($assisted.Count -ne 1 -or $local.Count -ne 1) {throw 'Missing policy comparison'}
        $prevented=($local[0].hazards.hazards | Measure-Object losses -Sum).Sum - ($assisted[0].hazards.hazards | Measure-Object losses -Sum).Sum
        if ($prevented -le 0) {throw "Emergency response ineffective at seed $seed"}
    }
    cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --test independent --test market_routes --test supply > (Join-Path $out 'interruptions.log')
    if ($LASTEXITCODE) {throw 'Interruption checks failed'}
    [ordered]@{status='passed';years=$Years;growth=$growth.Count;scale=$scale.Count;campaigns=$end;replays=($end|Measure-Object quarterly_replays -Sum).Sum} |
        ConvertTo-Json -Depth 9 | Set-Content -LiteralPath (Join-Path $out 'report.json') -Encoding UTF8
    Write-Host "Passed funded beta in $out"
} finally {Pop-Location}
