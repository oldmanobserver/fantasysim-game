[CmdletBinding()]
param([Parameter(Mandatory)][string]$OutDir, [int]$GameProcessId,
      [ValidateRange(1,365)][int]$Days=3,[ValidateRange(1,86400)][int]$Seconds=3600)
$ErrorActionPreference='Stop'
$dir=New-Item -ItemType Directory -Path $OutDir
$ownProcess = !$GameProcessId
if ($ownProcess) {
    $old = $env:OBSERVER_SOAK_DAYS
    try {
        $env:OBSERVER_SOAK_DAYS = "$Days"
        $game=Start-Process -FilePath "$PSScriptRoot/../target/release/fantasy-observer.exe" -ArgumentList '--metro-check' -WindowStyle Hidden -PassThru -RedirectStandardOutput "$dir/result.json" -RedirectStandardError "$dir/error.log"
    } finally { $env:OBSERVER_SOAK_DAYS=$old }
} else {
    $game=Get-Process -Id $GameProcessId
    if ($game.ProcessName -ne 'fantasy-observer') {throw 'Select the running game'}
}
$csvOptions=@{}
if ($PSVersionTable.PSVersion.Major -lt 6) { $csvOptions.NoTypeInformation=$true }
$timer=[Diagnostics.Stopwatch]::StartNew()
while (!$game.HasExited -and ($ownProcess -or $timer.Elapsed.TotalSeconds -lt $Seconds)) {
    $game.Refresh()
    if ($game.HasExited) { break }
    [pscustomobject]@{elapsed_ms=$timer.ElapsedMilliseconds; private_bytes=$game.PrivateMemorySize64; working_bytes=$game.WorkingSet64; peak_bytes=$game.PeakWorkingSet64} |
        Export-Csv -Path "$dir/memory.csv" @csvOptions -Append
    Start-Sleep -Milliseconds 500
}
if ($ownProcess) {
    $game.WaitForExit()
    if ($game.ExitCode) {throw "Game failed. See $dir/error.log"}
    $run=Get-Content "$dir/result.json" -Tail 1|ConvertFrom-Json
    if (!$run.matched -or $run.soak.Count -ne $Days) {throw 'Incomplete simulation'}
}
$series=Import-Csv "$dir/memory.csv"
if ($series.Count -lt 2) {throw 'Insufficient memory samples'}
$series|ForEach-Object {[long]$_.private_bytes}|Measure-Object -Minimum -Maximum
