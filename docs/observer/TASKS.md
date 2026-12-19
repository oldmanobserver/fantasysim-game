# Fantasy Observer | Session tracker

## Current handoff | 19 December 2026

- **Latest playable** is Alder Vale Properties. The attached source snapshot is fantasysim.0001.zip. The current change is documentation only. No runtime or schema changed.
- **Active review** is the city-building loop. Proposed next implementation is A17–A24 together in [PLAN.md](PLAN.md). It has not started. Gate A remains open. No approval of B or release readiness is recorded.
- **First action** is to check both working trees and establish a source-built Windows baseline, then reproduce the plan in PLAN.md. Start in sim/src/meadow.rs, sim/src/meadow/parcel.rs and preview/src/ford/meadow. Check content/src/lib.rs and sibling fixtures/observer/v1/terrain.json. Integrate runner/src/main.rs, preview/src/gpu.rs and scripts/Verify.ps1 for evidence.
- **Owner decisions** are empty paused Free Build, automatic growth, real properties, individually placed specialty buildings, larger integrated reviews and lead-managed parallel agents. Start fresh. Defer old map and save compatibility until requested. The existing FO-LAND1 branch still exists in source. Remove it with A17. Keep current-format round trips.
- **Evidence** from 20261219-052102-215.zip includes report.json, vale-check.json and 74 PNGs. Prebuilt Properties replay and capture passed on RTX 4090 Vulkan. Route targets met. The scripted check reports 9,216 tiles, 36 households, 121 residents, 76 dwarves, property and undo/redo checks true. Format, build, lint and tests were skipped in this report. The previous build log records 43 tests separately. The source archive excludes target binaries.
- **Player view** in two screenshots shows a separate paused town of 82 people in 27 homes, 64 humans and 18 dwarves. Needs show food +2, shops +3, workshops +2, health +1 and education +2. Use it as a usability example. No exact save or reproduction is assumed. Check overlapping walkers, service explanations and whether the remaining farm land fits a whole site before diagnosing defects.
- **Open evidence** includes actual Alder Vale interaction timing, representative hardware beyond this run, first-time player understanding and integrated delivery/accounting under interruption. Previous graphics and engine trials are evidence for specific scenes only. G12 remains conditional.

## 19 December 2026 | Documentation handoff

Game changes cover AGENTS.md, README.md, START-HERE.md and docs/observer/{PLAN,TASKS}.md. Items changes cover AGENTS.md, README.md, docs/observer/CONTENT.md and the nine Markdown design documents in 2026/Requirements. Compared both ZIP inventories, report, code paths and design decisions. Checked changed-only overlay bytes and Markdown file links against the supplied trees. No new executable or runtime testing in this documentation pass.

## Prior implementation history

Earlier next-step suggestions, compatibility promises and pending Windows checks are historical. Use the current block above.


Cloud implementation status as of 18 December 2026. Record owner, commands, evidence path and any remaining risk for each. Keep just one main demonstration and one bounded experiment active.

| ID | Depends on | Owner | Completion evidence | Status |
|---|---|---|---|---|
| 00 | none | Lead | Both Git roots, instructions, toolchain and Windows prerequisites checked | Local Git and toolchain pending |
| 01 | 00 | Lead | P01 to P05 recorded. Check 720 / 24 = 30 days and 1000 less 600 = 400 available. Record unreviewed UI decisions and pending budgets explicitly | Recorded |
| 02 | 01 | Lead | Cargo workspace builds, crate boundaries and content contract documented | Verified |
| 03 | 02 | Simulation | X02 delivery replay equivalence and failure tests pass headlessly | Verified |
| 04 | 02 | Lead | One versioned content fixture validated across both repos, invalid inputs rejected | Verified |
| 05 | 02 | Graphics | X01 camera route specified for overhead, street, tunnel and canopy. Record unavailable views as deferred | Verified |
| 06 | 04, 05 | Graphics | G01 preview, camera, reset, resize and repeatable capture with adapter evidence | Captures verified, Windows input pending |
| 07 | 03, 06 | Lead | One-command verification produces review archive, negative test confirms failures propagate | Verified on Linux PowerShell 7 |

## Run log

Append date, task IDs, decisions, evidence and next action. Keep deferred gates visible. A terrain preview alone does not complete G03 or Phase G.

## 18 December 2026 | Phase 0

P01 uses the supplied GDD Review 46, TDD revision 2 and supporting snapshots. P02 trial figures reconcile to 30 days of food, three residents per household on average and 400 available crowns. P03 player review of the five UI screens remains open. P04 uses the PHASE-0.md capture route, no active simulated population in rendering and eight logical ticks for replay. Normal day duration, save budget, pause budget and representative GPU remain undecided. P05 limits this work to a local desktop demonstration and independent replay.

Game changes include Cargo workspace, sim, content, runner, preview, scripts and launchers. Items changes include fixtures/observer/v1/terrain.json and the v1 notes. No migration of existing assets. Full and headless verification passed. The invalid fixture run failed with exit 1 and retained logs as expected. See PHASE-0.md for commands. Check local Git status before merging. Follow up with native Windows verification and input review before claiming desktop acceptance.

## G02 and G03 | 18 December 2026

Phase 0 Windows prebuilt verification passed on NVIDIA GeForce RTX 4090, Vulkan driver 610.88. Source checks were skipped on that run. The ten synchronized preview samples averaged 0.267 ms at 1280 by 720.

G02 implements moving sun, shadow mapping, ambient lighting, sky and distance fog. G03 implements camera-driven terrain residency, animated river shading and boundary checks. See G02-G03.md for controls and acceptance evidence. The game loader, viewer, Play.cmd, verifier and bundled binaries change together with the items terrain fixture and its notes. The delivery simulation is unchanged. Linux software Vulkan capture and Windows cross-build are separate evidence. Native Windows acceptance remains pending for this revision.

## G04 | 18 December 2026

G02/G03 Windows prebuilt verification passed on RTX 4090 Vulkan. Preview, street and overhead averaged 0.328, 0.406 and 0.300 ms respectively in the synchronized capture test. The original scene reloaded with zero changed channels above the comparison tolerance.

G04 adds a versioned palette to the items fixture and content loader, a procedural texture baker, building UVs and a repeatable inspection route. Updated launchers and Win64 binaries use target/g04-win64. See G04.md for controls and acceptance criteria. Native Windows visual approval for G04 is pending.

## G05 | 18 December 2026

G04 Windows prebuilt verification passed on RTX 4090 Vulkan. The default capture averaged 0.336 ms. Distant sampling changed by 2.256 RGB levels on average. The return check showed no changed channels above tolerance.

G05 implements the internal 12-plot workshop, roof comparison and revision round trip. Changes cover the content kit and validation, viewer, shader, Windows launchers and binaries, and the items fixture and notes. See G05.md for the review route. Source tests include 256 seeds, clearance rejection, revision history and comparison isolation. Cloud verification uses Linux Vulkan. Native Windows interaction still needs confirmation.

## G06 | 18 December 2026

G05 Windows verification passed on RTX 4090 Vulkan with 26 captures. G06 adds instanced plants, two detail levels, wind and clearance checks. See G06.md. The game changes are in content/src/lib.rs, preview/src/{foliage,cottage,gpu,main,scene}.rs, preview/src/view.wgsl, Play.cmd, scripts/Verify.ps1, this log and the review guide. Bundled x64 executables use target/g06-win64. Items changes are fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Install both sides together. The new reader defaults missing vegetation settings for G05 fixtures.

Cloud format, build, lint, 16 tests, replay and 32 Linux Vulkan captures passed. The tests include 32 vegetation seeds. Windows GNU x64 builds and MSVC target checks passed. Windows launch and visual review remain pending.

## G07 | 18 December 2026

G06 Windows runtime passed 32 captures with zero reported obstructions. G07 adds a fixed graded farm road, fences, stone crossing, camera views and geometry checks. The game changes cover content/src/lib.rs, preview/src/{route,scene,foliage,main,cottage,gpu}.rs, preview/src/view.wgsl, Play.cmd, scripts/Verify.ps1, this log and G07.md. The two Windows binaries ship in target/g07-win64. Items changes cover fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Older fixtures load using defaults. Keep the G07 fixture and binaries together.

Cloud verification passed formatting, build, lint, 18 tests, replay and 36 Linux Vulkan captures. Sampled peak grade was 11%, lane width 2.854 m, deck join mismatch 0 m and central channel headroom 0.78 m. The approach was visually rechecked after correcting a grass line at the bank. Windows x64 cross-build and MSVC target checks passed. Native Windows verification remains pending.

## Living Village | 18 December 2026

G07 Windows runtime review passed 36 images with no clearance failures. G08, G09, G10 and X04 are integrated for Windows review. See Living-Village.md for controls, verification and the scope of the measurements.

Changed game paths include Cargo.lock, preview/Cargo.toml, preview/src/{actors,village,survey,cottage,foliage,gpu,main,route,scene}.rs, preview/src/view.wgsl, sim/src/{lib,site}.rs, runner/src/main.rs, content/src/lib.rs, Play.cmd, scripts/Verify.ps1, this log and the review guide. Bundled x64 programs are in target/living-village-win64. Items changes cover fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Install both parts over G07. The new reader accepts older fixtures.

Cloud verification passed formatting, build, lint, 21 tests, replay, 10,818 X04 permission checks and 53 images. The 541-position default camera test detected no cottage collisions. Reload changed zero channels above tolerance. Windows GNU binaries built and MSVC target checks passed.

The Linux CPU Vulkan review recorded 720p reduced cold/warm p95 of 73.5/64.1 ms and 1080p full cold/warm p95 of 167.2/186.8 ms. Peak working set was 277 MiB. These software results miss the trial targets and cannot establish Windows GPU performance. A concurrent verification run may affect timing.

Visual review against concepts 02, 01, 08, 09 and 10 found readable mill sails, two body shapes and a lit lane. An early lamp obscured the sheep and the road overlay missed a terrain cell. Both were corrected and rechecked. The regular cottage spacing, repeated roof materials, angular livestock and visible vegetation switches still need art review. The trial uses procedural geometry and a fixed layout. Hold the native gate until Windows performance and visual review, then decide whether to revise before expansion.

## Engine Validation | 18 December 2026

The Living Village Windows run passed functional checks on RTX 4090 Vulkan. Its 1080p p95 times were 24.99 ms cold and 22.20 ms warm. The cold opening frame spent 44.2 of 51.1 ms in preparation. Returning to the overhead view took 22.3 ms in preparation alone. This motivated optimized workspace code and bounded mesh reuse.

The changes cover Cargo.toml and Cargo.lock, runner/Cargo.toml, runner/src/{main,scale,storage}.rs, sim/src/{lib,households}.rs, content/src/lib.rs, preview/src/{main,gpu,density}.rs, preview/src/view.wgsl, Play.cmd, scripts/Verify.ps1, Engine-Validation.md and this log. Bundled programs are under target/engine-validation-win64. Items changes cover fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. The current reader accepts older fixtures with defaults. Install both directories over Living Village.

Cloud build, formatting, Clippy, 24 tests, replay, storage recovery and 54 Linux Vulkan captures passed. The overview and valley showed zero changed channels above tolerance after regeneration. Both Windows GNU binaries built and MSVC target checks passed. The native Windows run remains outstanding.

- X03 selects the versioned binary checkpoint and separate recovery journal for further testing. The 10,000-resident fixture occupied 220,024 bytes, excluding the journal. The five-year protected log reached 28,288 bytes and the last rolling window occupied 49,472 bytes. The trial restored day 81 after truncation, resumed a distinct day-114 branch and refused an over-budget reservation.
- X05 retained identical states for both models. Under the accelerated 1 ms per day trial the first missed samples were 500,000 households for daily updates and 3,200,000 for interval updates. No normal-pace miss was observed. The results apply to the synthetic ration and delivery model only.
- G11 found a cold generation cost and a separate rendering cost as geometry increased. On Linux software Vulkan the median warm full frame rose from 23.0 to 51.6 ms across 12 to 48 cottages. With 24 cottages held constant, adding resident calculations did not show a consistent slowdown above frame variance. The static cache recovered 65 cells in five returns with no rebuilds. Median preparation fell from 7.05 to 1.98 ms. Complete synchronized frames rose from 76.45 to 99.34 ms in that run. Static cell buffers peaked at 8,079,264 bytes with reuse versus 6,157,728 bytes without. The software device missed both profile targets. The initial district capture showed stray tunnel shading and missing road sections. Both were corrected and checked visually.

Decision pending Windows timing and visual review. Compare the two return modes on the same adapter before attributing any complete-frame improvement to caching. If 1080p still misses, investigate remaining per-cell generation and graphics costs before advancing to A01.

Clean Living Village overlay retest passed the headless and full bundled routes with Linux equivalents. In the second software-rendered run median return preparation went from 6.91 to 2.02 ms. Median synchronized frames went from 73.61 to 79.51 ms.

## First Playable | 18 December 2026

Engine Validation on Windows passed all four sampled route targets with 1080p cold and warm p95 times of 8.57 and 4.82 ms. Cold worst frame was 37.91 ms. Proceed to the playable trial on that hardware, with visual review and wider hardware checks still open.

A01 adds a fixed clock, stable roster IDs, ordered actions and checkpoint replay. A02 starts an East Ford charter with an optional arrival and a family list. A03 implements two surfaces, junctions, closure, wall and gate access, and a scout route. See First-Playable.md for the review sequence and prototype limits.

Game files include Cargo.lock, Play.cmd, scripts/Verify.ps1, content/src/lib.rs, sim/Cargo.toml, sim/src/{lib,founding}.rs, runner/src/main.rs, preview/src/{actors,gpu,main}.rs, preview/src/view.wgsl, preview/src/ford/{mod,ui,valley}.rs, the glyph data, rebuild script, font license, review guide and this log. Two Windows x64 programs are under target/first-playable-win64. Items changes are fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Install both halves together. The reader defaults the new charter for earlier fixtures.

Verification passed formatting, compilation, lint, 28 tests, 61 Linux Vulkan captures and clean overlay runtime checks using Linux equivalents. Pending orders replayed once. The closed link stopped travel and reopening allowed one scout completion. Arrival and skip outcomes matched. The Windows GNU builds and MSVC target checks passed. This release has not been run interactively on Windows. Cloud software rendering remains outside the hardware frame budgets.

## City Construction | 18 December 2026

First Playable passed the Windows runtime review with 61 captures and route targets met. A04 adds household bids, reservations and job assignments. A05 adds one farm, an outside store, one market and a carrier. A06 adds treasury holds, two approvals, cancellation and stone sales. A07 adds family bookmarks, resident tracking, street and overhead views, lot inspection and alerts. A08 runs the larger closure and recovery trial. See City-Construction.md for gameplay and limits.

Changes cover Play.cmd, scripts/Verify.ps1, content/src/lib.rs, sim/src/founding.rs and founding/{city,trial}.rs, runner/src/main.rs, preview/src/gpu.rs and ford/{mod,ui,valley}.rs, this log and City-Construction.md. The x64 viewer and runner are bundled under target/city-construction-win64. Sibling changes are fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Missing prices default for old saves and content. Install both folders together.

Format, lint, builds, 32 tests, replay, 65 Linux captures and a clean overlay runtime check with Linux equivalents passed. The 100-person run loaded in 3456 microseconds and processed the initial works batch in 3359 microseconds. One 30-unit import arrived and 90 market meals reconciled. V01 compared serial and four concurrent independent replays at different frame rates and camera positions. A town still has a single simulation writer. V04 covered an occupied junction split, sale and cancellation. V06 used a single road link as a stair with an ore and staffing fixture. Windows GNU binaries built and MSVC target checks passed. Native Windows play, hardware timing and the ten-minute newcomer trial remain open. Software rendering exceeded route timing targets.

## City Growth & Responsiveness | 18 December 2026

City Construction passed the user's Windows prebuilt review with 65 captures and route timing targets met. The player reported sluggish interaction and unnecessary private approvals. The GDD opening and zoning sections call for automatic private development. Move that behavior ahead of B01.

A09 shows projected commands immediately, including while paused, and eases camera zoom. A10 splits terrain, buildings, brush, stationary figures, moving figures and landmark labels into reusable GPU batches and selects release executables. A11 adds drag zoning, a live preview, occupancy rules and erase. A12 generates one-cell parcels at connected frontage. A13 exposes unmet household, food production and trade demand for the small founding population. A14 advances projects without confirmation and separates private spending from civic paving funds. A15 interpolates the scout, carrier and daily work and market trips. Street observation cuts away intervening player buildings. A16 adds a synchronized 1080p interaction trial with separate CPU measurements.

Game changes include City-Growth.md, this log, Play.cmd, scripts/Verify.ps1, content/src/lib.rs, sim/src/founding.rs and founding/{growth,city}.rs, runner/src/main.rs, preview/src/{main,gpu}.rs and ford/{mod,ui,valley}.rs. Bundled Windows release programs go under target/city-growth-win64. Items changes are fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Existing default saves replay through the older orders. Unfinished legacy projects resume via a queued automatic construction order. Earlier strict readers cannot load new content.

Scope remains East Ford. No immigration, private balance sheets, multi-cell property subdivision or additional production chains. Daily travel animation is illustrative. The 100-person trial remains headless. Verify the feel of painting, zooming and growth on Windows before deciding whether to advance to B01.

Formatting, lint, 36 tests, Windows GNU release builds and MSVC target checks passed. The release viewer passed 67 captures on Linux Vulkan with a software adapter. The 48 scripted samples verified visible planning state before the first simulation tick. The cloud route exceeded the hardware frame budgets. Measure native Windows interaction separately. Runtime checks use Linux release equivalents in a disposable overlay. development.json stores the simulation check separately from the growth.png camera metadata.

## City Growth playtest revision | Alder Vale | 18 December 2026

Remain in the current phase. Make an empty paused 96 by 96 map the default. Add rotation and tilt with projection checks, colored immediate plans, snapshot undo and redo, scaled people, variable households, independent road-network demand, industry, clinics and schools. Keep East Ford behind F3 with separate saves. See Alder-Vale.md for controls and trial boundaries.

Game changes include Play.cmd, scripts/Verify.ps1, Alder-Vale.md, this log, content/src/lib.rs, sim/src/{lib,meadow}.rs, runner/src/main.rs, preview/src/{main,gpu}.rs, view.wgsl, ford/{mod,ui,valley}.rs and ford/meadow/{mod,panel,view}.rs. Two optimized Windows programs are in target/alder-vale-win64. Companion items changes include fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. The new reader defaults omitted service capacities. Older strict readers require their matching fixture.

Formatting, strict lint, 40 tests, Windows GNU release compilation and MSVC target checks passed. A clean overlay with Linux release equivalents passed the bundled verification route and 71 captures. The trial grew 36 homes to 121 people, including 76 dwarves. Native Windows interaction remains unverified. The software renderer exceeded legacy route timing targets. Keep actual Windows play and usability review open.

## Alder Vale properties

Stay in free build. Multi-cell plots have a fixed entrance, one project and one service or family. Private builders prefer deeper sites. Schools and clinics require individual placement. See Alder-Vale.md for site sizes and save migration. FO-LAND2 reads FO-LAND1, retaining occupied single lots and dropping unstarted civic paint. Older readers cannot load new saves.

Changed Play.cmd, scripts/Verify.ps1, Alder-Vale.md, this log, content/src/lib.rs, sim/src/meadow.rs and meadow/parcel.rs, preview/src/gpu.rs and ford/meadow/{mod,panel,view,grounds}.rs, target/properties-win64/{observer-preview,observer-runner}.exe and companion items fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md.

Formatting, strict Clippy, 43 tests, Windows GNU release cross-build and MSVC target checks passed. The clean overlay with Linux equivalents passed PowerShell replay and 74 captures. Parcel checks include erase, undo, reload, counts and access. Windows play remains unverified. Software rendering missed the legacy route timing targets.
