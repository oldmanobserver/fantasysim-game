[CmdletBinding()]
param([string]$ItemsRoot, [switch]$HeadlessOnly, [switch]$Prebuilt, [switch]$Release, [switch]$FunctionalOnly)
$ErrorActionPreference='Stop'
$scriptFolder = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $scriptFolder
if ([string]::IsNullOrWhiteSpace($ItemsRoot)) {
    $ItemsRoot = Join-Path (Split-Path -Parent $root) 'fantasysim-items'
}
if ($env:OS -eq 'Windows_NT') {
    foreach ($homeDir in @($env:CARGO_HOME, "$env:USERPROFILE/.cargo")) {
        if ($homeDir -and (Test-Path -LiteralPath "$homeDir/bin/cargo.exe")) {
            $env:Path = "$env:Path;$homeDir/bin"
        }
    }
}
$portable = $Prebuilt -or !(Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue)
$bin = Join-Path $root 'target/release'
$items = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($ItemsRoot)
$fixture = Join-Path $items 'fixtures/observer/v1/terrain.json'
$out = Join-Path $root ("target/reviews/" + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
New-Item -Path $out -ItemType Directory -Force | Out-Null
$report = [ordered]@{status='failed'; headless=[bool]$HeadlessOnly; checks=@(); graphics=$null; seed=$null}
function Get-TreeState([string]$folder) {
    if (!(Test-Path (Join-Path $folder '.git'))) {return @{state='overlay without Git metadata'}}
    if (!(Get-Command git -ErrorAction SilentlyContinue)) {return @{state='Git unavailable'}}
    $changes = & git -C $folder status --porcelain
    if ($LASTEXITCODE) {throw "git status failed in $folder"}
    $revision = & git -C $folder rev-parse --verify -q HEAD
    if ($LASTEXITCODE) {$revision='unborn'}
    return @{revision=$revision;dirty=[bool]$changes}
}
function Invoke-Check([string]$name,[string[]]$arguments, [string]$program='cargo') {
    $check = [ordered]@{name=$name;command=($program+' '+($arguments -join ' '));status='failed'}
    $report.checks += $check
    Write-Host "Checking $name"
    $log = Join-Path $out "$name.log"
    # Cargo writes progress on stderr, including on success in Windows PowerShell.
    $ErrorActionPreference='Continue'
    $global:LASTEXITCODE = -1
    if ($name -eq 'capture' -and $portable -and $env:OS -eq 'Windows_NT') {
        # The Windows GUI executable can outlive a PowerShell invocation.
        # Wait for the final image and read the actual process exit code.
        $quoted = foreach ($arg in $arguments) { '"' + $arg + '"' }
        $process = Start-Process -FilePath $program -ArgumentList $quoted -Wait -PassThru -WindowStyle Hidden -RedirectStandardError $log -ErrorAction Stop
        $code = $process.ExitCode
    } else {
        & $program @arguments *> $log
        $code=$LASTEXITCODE
    }
    $ErrorActionPreference='Stop'
    $check.exitCode=$code
    if ($code -ne 0) {Get-Content $log -Tail 25; throw "$name failed ($code)"}
    $check.status='passed'
}
Push-Location $root
try {
    $report.game=Get-TreeState $root
    $report.items=Get-TreeState $items
    $report.prebuilt = $portable
    if ($portable) {
        Write-Host 'Local Creator release runtime checks only. Source compilation and unit tests skipped.'
        foreach ($step in 'format','build','lint','tests') {
            $report.checks+=@{name=$step;status='skipped'}
        }
        Invoke-Check replay @($fixture,$out) (Join-Path $bin 'observer-runner.exe')
    } else {
        $report.compiler= & rustc -V
        if ($LASTEXITCODE) {throw 'rustc unavailable'}
        Get-Command cargo -ErrorAction Stop | Out-Null
        $engine = Join-Path (Split-Path -Parent $root) 'observer-sim'
        $report.engine = Get-TreeState $engine
        $manifest = @('--manifest-path', (Join-Path $engine 'Cargo.toml'))
        $profileFlags = @()
        if ($Release) { $profileFlags = @('--release') }
        $engineScope = $manifest + @('--workspace') + $profileFlags
        Invoke-Check engine-format (@('fmt','--all')+$manifest+@('--','--check'))
        Invoke-Check engine-build (@('build','--locked')+$engineScope)
        Invoke-Check engine-lint (@('clippy','--locked','--all-targets')+$engineScope+@('--','-D','warnings'))
        Invoke-Check engine-tests (@('test','--locked')+$engineScope)
        $scope=@('--workspace')
        if ($HeadlessOnly) {$scope=@('-p','observer-runner')}
        $scope += $profileFlags
        Invoke-Check format @('fmt','--all','--','--check')
        Invoke-Check build (@('build','--locked')+$scope)
        Invoke-Check lint (@('clippy','--locked','--all-targets')+$scope+@('--','-D','warnings'))
        Invoke-Check tests (@('test','--locked')+$scope)
        Invoke-Check replay @('run','--release','--locked','-p','observer-runner','--',$fixture,$out)
    }
    $report.finance=Get-Content (Join-Path $out 'finance-check.json') -Raw | ConvertFrom-Json
    if (!($report.finance.balanced)) {throw "finance check failed"}
    $report.services=Get-Content (Join-Path $out 'services-check.json') -Raw | ConvertFrom-Json
    if (!($report.services.recovered)) {throw "services check failed"}
    $report.ambitions=Get-Content (Join-Path $out 'ambitions-check.json') -Raw | ConvertFrom-Json
    if (!($report.ambitions.wonder)) {throw "ambitions check failed"}
    if (!$report.services.large.recovered) {throw 'Large service coverage recovery failed'}
    $report.society=Get-Content (Join-Path $out 'society-check.json') -Raw | ConvertFrom-Json
    if (!($report.society.replay)) {throw "society check failed"}
    $report.banking=Get-Content (Join-Path $out 'banking-check.json') -Raw | ConvertFrom-Json
    if (!($report.banking.replay)) {throw "banking check failed"}
    $report.campaign=Get-Content (Join-Path $out 'campaign-check.json') -Raw | ConvertFrom-Json
    if (!$report.campaign.replay -or $report.campaign.unlimited -or $report.campaign.lowest_projected_cash -lt 0) {throw "Regular treasury campaign failed"}
    $report.legacy=Get-Content (Join-Path $out 'legacy-check.json') -Raw | ConvertFrom-Json
    if (!($report.legacy.replay)) {throw "legacy check failed"}
    $report.journals=Get-Content (Join-Path $out 'journals-check.json') -Raw | ConvertFrom-Json
    if (!($report.journals.replay)) {throw "journals check failed"}
    $report.diplomacy=Get-Content (Join-Path $out 'diplomacy-check.json') -Raw | ConvertFrom-Json
    if (!($report.diplomacy.replay)) {throw "diplomacy check failed"}
    $report.creator=Get-Content (Join-Path $out 'creator-check.json') -Raw | ConvertFrom-Json
    $exchange=$report.creator.exchange
    if (!$exchange.recovery -or !$exchange.dependency -or !$exchange.interruption -or !$exchange.disk_full) {throw "Save recovery check failed"}
    if (!$report.creator.ferry.cycle_isolated -or $report.creator.ferry.checkpoint -ne 89) {throw "Ferry verification failed"}
    if (!$portable -and !$HeadlessOnly -and !(Select-String -LiteralPath (Join-Path $out 'tests.log') -SimpleMatch 'silent_keyboard_opening ... ok' -Quiet)) {throw "Muted keyboard opening missing"}
    $report.generations=Get-Content (Join-Path $out 'generations-check.json') -Raw | ConvertFrom-Json
    if (!$report.generations.branch -or $report.generations.depth.Count -ne 3) {throw "Archive verification failed"}
    $report.breach=Get-Content (Join-Path $out 'breach-check.json') -Raw | ConvertFrom-Json
    if ($report.breach.estates.types -ne 3 -or !$report.breach.estates.replay) {throw "Specialty castles failed"}
    if (!$report.breach.replay -or !$report.breach.peaceful) { throw 'Breach command replay failed' }
    $report.lantern=Get-Content (Join-Path $out 'lantern-check.json') -Raw | ConvertFrom-Json
    if ($report.lantern.midnight.pages -ne 10000 -or !$report.lantern.midnight.replay) {throw "Daily journal check failed"}
    if ($report.lantern.trials[-1].residents -ne 10000 -or @($report.lantern.trials | Where-Object { !$_.replay }).Count) {throw 'Lantern Street replay or population mismatch'}
    $report.layers=Get-Content (Join-Path $out 'layers-check.json') -Raw | ConvertFrom-Json
    if (!$report.layers.replay -or $report.layers.population.Count -ne 4) {throw 'Free Build layer trial failed'}
    $report.heights=Get-Content (Join-Path $out 'heights-check.json') -Raw | ConvertFrom-Json
    if ($report.heights.runs.Count -ne 2 -or $report.heights.runs[1].people -lt 1000) {throw 'Incomplete district replay'}
    $report.working=Get-Content (Join-Path $out 'working-check.json') -Raw | ConvertFrom-Json
    if (!$report.working) {throw 'Missing Working Neighborhood replay'}
    $report.meadow=Get-Content (Join-Path $out 'vale-check.json') -Raw | ConvertFrom-Json
    if ($report.meadow.tiles -ne 15376 -or $report.meadow.people -le 24 -or !$report.meadow.undo_redo -or !$report.meadow.properties) {throw 'Meadow growth failed'}
    $report.growth=Get-Content (Join-Path $out 'development.json') -Raw | ConvertFrom-Json
    if ($report.growth.homes -ne 8 -or $report.growth.market_meals -ne 24 -or !$report.growth.replayed -or $report.growth.paved -ne 3) {throw 'Automatic development failed'}
    $report.city=Get-Content (Join-Path $out 'city.json') -Raw | ConvertFrom-Json
    if ($report.city.residents -ne 100 -or !$report.city.recovered -or !$report.city.material_sale -or !$report.city.staff_recovered) {throw 'City recovery or works validation failed'}
    $report.founding=Get-Content (Join-Path $out 'founding.json') -Raw | ConvertFrom-Json
    if (!$report.founding.pending_applied_once -or !$report.founding.wall_blocked -or !$report.founding.closure_blocked -or $report.founding.scout_rounds -ne 1) {throw 'Founding or route check failed'}
    $report.storage=Get-Content (Join-Path $out 'storage.json') -Raw | ConvertFrom-Json
    $report.simulation=Get-Content (Join-Path $out 'simulation.json') -Raw | ConvertFrom-Json
    if (!$report.storage.branch_restored -or !$report.storage.parent_preserved -or !$report.storage.over_budget_refused -or $report.simulation.rows.Count -lt 4) {throw 'Missing persistence or scale evidence'}
    $report.seed=(Get-Content -LiteralPath $fixture -Raw | ConvertFrom-Json).seed
    if ($HeadlessOnly) {
        $report.checks+=@{name='capture';status='skipped'}
        $report.status='headless passed'
    } else {
        if ($portable) {
            Invoke-Check capture @($fixture,'--capture',$out) (Join-Path $bin 'fantasy-observer.exe')
        } else {
            Invoke-Check capture @('run','--release','--locked','-p','observer-preview','--',$fixture,'--capture',$out)
        }
        $report.alder=Get-Content (Join-Path $out 'alder-interaction.json') -Raw | ConvertFrom-Json
        foreach ($populated in $false, $true) {
            $speeds = @($report.alder.runs | Where-Object { $_.populated -eq $populated } |
                ForEach-Object { $_.speed } | Sort-Object)
            if (($speeds -join ',') -ne '0,1,4,12') {throw "Unexpected Alder Vale speeds for populated=$populated"}
        }
        foreach ($run in $report.alder.runs) {
            if ($run.frame_us.samples.Count -ne 24 -or ($run.populated -and $run.people -lt 100)) {throw 'Incomplete Alder Vale interaction trial'}
        }
        $report.interaction=Get-Content (Join-Path $out 'interaction.json') -Raw | ConvertFrom-Json
        if ($report.interaction.samples -ne 48 -or !$report.interaction.preview_before_tick) {throw 'Interaction test failed'}
        foreach ($stage in 'brush','paint','zoom','growth') {
            if ($report.interaction.stages.$stage.samples -ne 12) {throw "Missing $stage measurements"}
        }
        $report.graphics=Get-Content (Join-Path $out 'graphics.json') -Raw | ConvertFrom-Json
        $report.orbit=Get-Content (Join-Path $out 'native-orbit.json') -Raw | ConvertFrom-Json
        if ($report.orbit.width -ne 3840 -or $report.orbit.height -ne 2160 -or $report.orbit.synchronized_ms.Count -ne 64 -or $report.orbit.median_ms -le 0) {throw 'Invalid native orbit measurement'}
        if (!(Test-Path (Join-Path $out 'preview.png')) -or $report.graphics.seed -ne $report.seed -or $report.graphics.synchronized_frame_ms.Count -ne 10) {throw 'Missing capture evidence'}
        foreach ($name in 'overhead','street','morning','sunset','flow','boundary_before','boundary_after','away','return','detail','paint_0','paint_90','paint_180','paint_270','paint_far','paint_shift','variants','cottages','plots','porch','mounted','dusk','locked','rerolled','reloaded','meadow','gust','garden','distance','calm','calm_later','bridge','approach','farm','alignment','village','mill','span','lane','marked','walkers','night','planning','tunnel','canopy','stride','sails','evening','lamps','grass','unload','restored','districts','expedition','families','arrival','camp','junction','connected','closed','zoning','works','disruption','market_day','household_view','growth','wilds','blueprint','neighborhood','scale_view','farmstead','yards','campus','working_plan','worker','shopping','freight','closure','supplied','free_surface','free_mine','free_copperdeep','free_boughs','free_canopy','free_loft','lantern_day','lantern_food','lantern_night','lantern_trade','lantern_cargo','lantern_utilities','breach_castle','breach_loft','breach_party','breach_defense','breach_plan','vale_overlook','vale_finance','vale_services','vale_guild_preview','vale_ambitions','vale_society','vale_banking','vale_landmarks','vale_legacy','vale_diplomacy','vale_seasons','vale_crises','vale_politics','vale_objectives','vale_peoples','vale_magic','vale_festival_rites','vale_neighbors','vale_allies','vale_frontier','vale_production','vale_regional','vale_enterprises','vale_budgets','vale_cycles','vale_households','vale_population','vale_families','vale_housing','vale_careers','vale_home','vale_keys','vale_tutorial','vale_homes_bright','vale_homes_dim','vale_choose_races','vale_lesson','vale_elf_market','vale_dwarf_forge','vale_farm_drag','vale_civic_style','vale_clinic','vale_wait','vale_signatures','vale_clinic_bonus','vale_visit','vale_haven','vale_copperroad','vale_ruins','vale_lives','vale_freehand','vale_advice','vale_chapters','vale_recap','vale_owners','vale_swaps','vale_delivery','vale_compare','vale_profit','vale_patrols','vale_practice','vale_relics','vale_inside','vale_descent','vale_ascent','vale_skyline','vale_treetop','vale_headframe','vale_mine_lesson','vale_canopy_lesson','vale_budget','vale_skyball','vale_drake','vale_craft','vale_rune','vale_moonbow','vale_graduate','vale_waterfront','vale_digs','vale_grove','vale_advisors','vale_leases','vale_wealth','vale_justice','vale_competition','vale_hearings','vale_alerts','vale_campaign','vale_ages','vale_journals','vale_wonders','vale_lane','vale_capital','vale_spires','vale_mill','vale_moonbridge','vale_plan','vale_court','vale_festival','vale_market','vale_lanterns','vale_neighbors_walk','vale_neighbors_later','vale_planting','vale_quay','vale_banks','vale_evening','vale_dusk','creator_quay','vale_hill','vale_walk00','vale_walk01','vale_walk02','vale_walk03','vale_walk04','vale_walk05','vale_walk06','vale_walk07','vale_walk08','vale_walk09','vale_walk10','vale_walk11','vale_walk12','vale_walk13','vale_walk14','vale_walk15','vale_walk16','vale_walk17','vale_walk18','vale_walk19','vale_return','vale_heir','vale_gables','vale_faces','vale_pasture','vale_ride','creator_rules','creator_access','creator_share','history_family','history_museum','history_realms','tier_surface','tier_mine','tier_upstairs','tier_canopy','tier_seam','tier_crowd','vale_community','vale_stoneworks','vale_woodcraft') {
            if (!(Test-Path (Join-Path $out "$name.png"))) {throw "Missing $name capture"}
        }
        $report.density=Get-Content (Join-Path $out 'density.json') -Raw | ConvertFrom-Json
        if ($report.density.matrix.Count -ne 5 -or $report.density.return_test.Count -ne 2 -or $report.density.return_test[1].hits -lt 1) {throw 'Incomplete density trial'}
        $tour=Get-Content (Join-Path $out 'walkthrough.json') -Raw | ConvertFrom-Json
        $ids=Get-Content (Join-Path $out 'identities.json') -Raw | ConvertFrom-Json
        if ($tour.profiles.Count -ne 4 -or $ids.plots.Count -ne 12 -or $tour.x04_probes -ne 10818) {throw 'Incomplete Living Village evidence'}
        foreach ($profile in $tour.profiles) {if ($profile.samples.Count -ne 20) {throw 'Incomplete tour'}}
        $report.village=@{profiles=$tour.profiles | Select-Object viewport,pass,p95_ms,p99_ms,worst_ms,within_trial;peak_working_set_bytes=$tour.peak_working_set_bytes;x04_probes=$tour.x04_probes}
        $report.route=Get-Content (Join-Path $out 'route.json') -Raw | ConvertFrom-Json
        $report.vegetation=Get-Content (Join-Path $out 'vegetation.json') -Raw | ConvertFrom-Json
        $report.cottage=Get-Content (Join-Path $out 'cottage-check.json') -Raw | ConvertFrom-Json
        $report.comparisons=Get-Content (Join-Path $out 'comparisons.json') -Raw | ConvertFrom-Json
        $report.performanceReview=if (@($tour.profiles | Where-Object {!$_.within_trial}).Count -gt 0) {'review required'} else {'route targets met'}
        Write-Host "Route performance - $($report.performanceReview)"
        Write-Host "Return cache median preparation savings (ms) - $($report.density.median_prepare_saved_ms)"
        if ($FunctionalOnly) {
            $report.checks += @{name='release-performance';status='skipped';reason='FunctionalOnly'}
        } elseif (!$portable) {
            Write-Host 'Checking release performance'
            $perf = Join-Path $out 'performance'
            & python scripts/Performance.py --extended --milestone --out $perf
            if ($LASTEXITCODE) {throw 'Release performance verification failed'}
            $report.milestoneMetrics = Get-Content (Join-Path $perf 'metrics.json') -Raw | ConvertFrom-Json
        }
        $report.status=if ($FunctionalOnly) {'functional passed'} else {'passed'}
    }
    if ($portable) { $report.status='prebuilt runtime only - '+$report.status }
} catch {
    $report.error=$_.Exception.Message
    Write-Host $report.error
} finally {
    Pop-Location
    $report | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $out 'report.json') -Encoding UTF8
    Compress-Archive -Path "$out/*" -DestinationPath "$out.zip"
    Write-Host "$($report.status) - $out.zip"
}
if ($report.status -eq 'failed') {exit 1}
exit 0
