# Performance protection, rendering and connected regions

## Running the checks

Full source verification via `scripts/Verify.ps1` runs the release suite. Headless-only and portable checks skip that GPU suite. To run just the performance portion from the game root, choose an unused output directory.

```powershell
python scripts/Performance.py --test
python scripts/Performance.py --extended --milestone --out target/NextReview
```

On first use the suite creates local 424- and 12,197-person saves at ticks 1,440 and 1,512 under `target/performance-reference/cities`. Each milestone reproduces the four snapshots and compares every byte. The first successful timing run pins metrics in a host-specific folder under `target/performance-reference`. Keep that folder outside any build cleanup if carrying evidence across a clean. Back it up before cleaning target. Retire a baseline only after documenting an intentional simulation or benchmark change. A new checkout without these local artifacts establishes a new baseline.

The check fails on a missing workload or an increase exceeding both 15% and 500 µs. Inspect raw timings and repeat under comparable load before acting. For explicit comparisons, replace `--milestone` with `--baseline target/PreviousReview/metrics.json`. That mode skips the four local fixture comparisons. Matched replays within the benchmarks remain required.

## Desktop and memory measurements

For a live desktop sample, choose a new CSV name, play normally and exit the game before summarizing. Frame capture is disabled by default. It records timing and scene metadata without key values or pointer positions.

```powershell
$env:OBSERVER_FRAME_LOG = Join-Path (Resolve-Path target).Path 'play.csv'
try {
    Start-Process -FilePath target/release/fantasy-observer.exe -Wait
} finally {
    Remove-Item Env:OBSERVER_FRAME_LOG
}
python scripts/FrameReport.py target/play.csv
```

Compare paused, 1×, 4× and 12× camera motion and picking. The report groups focused frames by size and speed, separating menus. Input time runs from the first pending winit event to return from presentation. Physical display latency requires separate measurement. A dropped sample count indicates gaps. Desktop updates now run before presentation on the same event loop, yielding between overdue simulation steps. A single expensive step can still delay input.

```powershell
./scripts/Memory.ps1 -OutDir target/MemoryReview -Days 3
./scripts/Memory.ps1 -OutDir target/LiveReview -GameProcessId (Get-Process fantasy-observer).Id -Seconds 3600
```

The first command starts an isolated offscreen city, advances 720 ticks per day and verifies a save and restore every day. The second monitors an existing game without changing its state. Both write process private bytes, working set and peak working set twice per second. Compare matched simulation points and track resident count and archive size before attributing growth to a leak.

## Coverage

- AN protects subsequent milestones with deterministic fixtures, repeatable timing and optional desktop and memory capture.
- AO separates CPU preparation, submission and queue wait, after twelve warm-up draws at each speed. Queue wait includes synchronization. Ground and shell geometry is cached per parcel with a 32 MiB vertex budget per rendering thread. Specialized decorations and terrain-dependent work can still regenerate. The GPU batches runs of at least twelve compatible blocks using exact endpoints. Unsupported geometry follows the regular draw path. Hidden terrain and interior selection were checked against reference draws.
- AP uses real town records with prepared housing, initial parts inventories and negotiated tool routes. Three, five and six towns hold 25,000, 50,000 and 100,000 people respectively. The linked workload measures 48 ticks in transit and verifies every town after restoration. A separate four-town replay rotates the active map across 740 ticks, covering freight and migration. Observer reports, active index and serialized lengths are excluded from the book comparison. All town worlds must match. The 500,500-person serial sweep is separate.
- Paused switches can reuse recently validated towns when the byte contents and all payload boundaries match. Book references, checksums, write verification and recovery remain active. Switch timings measure the underlying durable operation. Foreground snapshot cost and perceived UI responsiveness need a separate interactive check.

## 1 January 2027 release review

Base 676f298, game source efeae4a, items 5caf9e4 unchanged. The comparison uses the previous PerformanceFinal and current PerformanceAP runs on the same machine. The new warm-up differs. The city uses three runs of 24 samples per speed with a 250 ms simulated input interval, so these timings are workload costs and cannot establish desktop FPS. Each six-city variant is a single run.

| Offscreen measurement, ms | Previous | Current |
|---|---:|---:|
| Paused frame p50 | 2.051 | 0.814 |
| 1× frame p50 | 3.209 | 1.836 |
| 4× frame p50 | 11.646 | 11.558 |
| 12× frame p50 | 25.029 | 24.745 |
| 12× frame p95 | 29.239 | 28.695 |
| 12× update p50 | 19.767 | 19.321 |
| 12× inspect p95 | 4.998 | 5.194 |
| Six cities 12× frame p95 | 31.236 | 32.7 |
| Markets 12× frame p95 | 35.513 | 39.676 |
| Six cities switch | 283 | 225.5 |
| Markets switch | 284.5 | 224 |
| Six cities save | 300 | 227 |
| Markets save | 299 | 221 |
| stadium frame p95 | 18.871 | 17.563 |

At 25k, 50k and 100k linked residents the 95th percentile step took 3.758, 4.896 and 8.238 ms. In the largest ring local work took 8.157 ms at p95 and regional settlement took 90.8 µs at p95. The individual percentiles need not add up. The festival scene took 2.197 ms at p95 with 41 residents. The larger stadium scene had 415 residents.

Three 1080p market p95 readings crossed the regression threshold against the prior build. Single-town 1× and six-town 1× remained within tolerance on all three follow-up runs. The six-town paused p95 reached 2.365, 8.107 and 2.201 ms against 2.304 ms previously. Investigate intermittent paused stalls before changing detail settings. The 12× market p95 on repeat ranged from 35.292 to 35.826 ms. The original run remains in the table. The first run failed during report formatting after every workload ran. The visit key parser was fixed and tested, then the saved samples were processed again to pin the local reference and compare against the prior release.

Formatting, strict workspace Clippy, ten performance harness tests and the full workspace suite passed. The suite passed 1,115 tests with 57 excluded by default. Selected additional release tests covered pixel equivalence at three resolutions, all 18 visit captures matching the prior build, linked populations, crowd scenes, checkpoint comparisons and per-stage timings. The performance branch of full verification was exercised directly. The full packaging script was not run.

The three-day soak produced 117 samples over about 61 seconds with 12,197 residents. Private bytes peaked at 1.68 GiB and peak working set was 1,071,042,560 bytes. Restore checks passed at ticks 2,232, 2,952 and 3,672. This short run does not determine leak behavior over hours. Interactive input, subjective smoothness and long-term memory stability remain open.

## Phase evidence

Integration names the associated milestone workload. Visual review remains open for interactive changes. A dash marks no separate visual claim.

| Phase | Commit | Implementation | Focused checks | Integration | Visual |
|---|---|---|---|---|---|
| AN 269 | 2eacc4f | Run release performance suite during full desktop milestone verification | Passed | Release harness | — |
| AN 270 | 2d3edfe | Pin host-specific performance references and fail on regression | Passed | Release harness | — |
| AN 271 | 2e775d5 | Sample game memory during live play or sustained rendered city days | Passed | Release harness | — |
| AN 272 | a327310 | Record optional desktop frame pacing, input-to-present and CPU times | Passed | Release harness | Open |
| AN 273 | 0198a4f | Capture and reload reusable village and metropolis checkpoints | Passed | Release harness | — |
| AN 274 | 114f062 | Fail milestone verification when any saved simulation outcome changes | Passed | Release harness | — |
| AO 275 | 4b4a8a9 | Measure warm city preparation, submission and queue waits independently | Passed | Offscreen and replay | Open |
| AO 276 | f3dc797 | Schedule city work outside presentation and yield between overdue steps | Passed | Offscreen and replay | Open |
| AO 277 | d514683 | Reuse unchanged parcel shells before applying terrain and interior cuts | Passed | Offscreen and replay | Open |
| AO 278 | bd25c35 | Instance matching architectural blocks with exact endpoints in shadow and color passes | Passed | Offscreen and replay | Open |
| AO 279 | cde746c | Select the room once per layer and skip fully buried terrain in surface views | Passed | Offscreen and replay | Open |
| AO 280 | 6831175 | Track festival attendance and stadium rendering with exact replay and frame stages | Passed | Offscreen and replay | Open |
| AP 281 | dc3c1fd | Exercise real trading rings of 25k, 50k and 100k residents | Passed | Regional replay | — |
| AP 282 | c9fad66 | Verify interrupted cross-border moves and freight together through reload | Passed | Regional replay | — |
| AP 283 | 7d0203d | Balance background city work by combined household and plot load | Passed | Regional replay | — |
| AP 284 | 1e5524b | Reuse verified town payloads when switching a paused connected world | Passed | Regional replay | Open |
| AP 285 | 5162676 | Time local resident updates and regional settlement independently | Passed | Regional replay | — |
| AP 286 | 782c586 | Verify distant migration, cargo and city state across rotating observation | Passed | Regional replay | — |
