# Run from the game repository root.
$ErrorActionPreference = 'Stop'
$plan = Get-Content -Raw docs/observer/Buildings.md
function Test-LivingCatalog([string]$File, [string]$Start, [string]$End, [int]$Count) {
    $source = Get-Content -Raw "../observer-sim/sim/src/meadow/$File.rs"
    $first = $source.IndexOf($Start)
    $last = $source.IndexOf($End, $first)
    $labels = [regex]::Matches($source.Substring($first, $last - $first), '"([^"\r\n]+)"') |
        ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique
    if ($labels.Count -ne $Count) { throw "$File catalog changed. Review $($labels.Count) entries." }
    foreach ($label in $labels) {
        if (!$plan.Contains($label)) { throw "Missing from Buildings.md - $label" }
    }
    Write-Output "$File - $Count labels covered"
}
Test-LivingCatalog services 'impl Kind {' 'pub fn benefit' 36
Test-LivingCatalog venues 'const TYPES' 'fn style' 9
Test-LivingCatalog finance/residential/estate 'const NAMES' 'impl HousingMarket' 8
Test-LivingCatalog enterprises/development/report 'Commerce => [' 'names[usize' 21
