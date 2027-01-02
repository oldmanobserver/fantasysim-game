# Fantasy Observer | Session tracker

## Shared engine migration complete | 2 January 2027

Removed the 233 tracked files under fantasysim-game/sim and content after confirming clean trees identical to observer-sim. Both preview and runner use the sibling crates. The owner approved tracking performance separately. A fresh locked release build passed with an empty target directory. After removal, scripts/Verify.ps1 -Release -FunctionalOnly passed both builds, formatting, strict Clippy, 781 engine and 493 game tests (65 ignored), replay, recovery and 276 captures. The catalog, pacing smoke, ten Python tests and four byte-for-byte archive checks also passed. Evidence is in target/reviews/20270102-074521-741 and target/migration-ab.

## Open rendering performance follow-up | 2 January 2027

Repeat paused single-city rendering at 1080p and QHD under quiet conditions. Compare first-frame and steady-state costs and 4x preparation time. Keep the historical timing limits. The default release verifier still includes the performance suite. Functional verification explicitly marks it skipped.

## Shared engine performance review | 2 January 2027

Restored the original opt-level 2 for both standalone development packages in observer-sim/Cargo.toml and aligned its Cargo.lock with the original game for serde_json, syn and proc-macro2. No game or MMO lock changes. Verified both compiler flags, worker replay and matching dependency features. The standalone sim release test code section matched the embedded control byte for byte.

Full release review 20270102-072818-919 passed 1,274 tests with 65 ignored, Clippy, replay, four exact saves and graphics. The unchanged January 1 timing limits flagged 12 of 119 metrics and 20 in a separate rerun, with three flags in common. Matched builds on the same drive showed median six-city saves of 223 ms embedded versus 224 ms shared. Only single-city paused first-scene p95 exceeded both thresholds in the matched 1080p and QHD comparisons. Investigate that rendering cost under quiet conditions. Other apps were active during measurement. See target/migration-ab/comparison.md and background.txt.

## Shared engine | 2 January 2027

Fantasy Observer at 16febf2 now builds preview and runner against sibling observer-sim a42b847 (sim and content). Items 5caf9e4 unchanged. The original crates were retained during the initial checks. The game and shared engine Cargo locks both passed unchanged. Scripts and build instructions now use the two workspaces. The engine extraction check uses SOURCE. No gameplay changes.

Verify.ps1 -Release passed formatting, builds, strict Clippy, 493 game and 781 shared tests (65 ignored total), replay, recovery and 276 graphics captures. Checked all eight empty/populated speed cases and documented the existing stadium for the 36-service catalog. Pacing smoke and ten Python performance tests passed. The January 1 save fixtures failed with the original embedded build as well. Preserved them in target/performance-reference/cities-20270101. All four fresh 16febf2 checkpoints matched the shared engine byte for byte.

Release performance remains open. Against the unchanged host baseline, 47 timings exceeded limits in target/reviews/20270102-070550-657/performance, 31 in target/shared-perf-repeat and 34 in target/embedded-perf-16febf2. See target/shared-comparison.md. The later matched comparison is recorded above. No release or player acceptance implied.

## Workforce and construction | 2 January 2027

In fantasysim-game, City Needs shows the last daytime assignment and conditional housing advice. Inspect a site for labor, crew and timber status, pause or priority. A warning points to one site after three days without deliveries or labor. Older saves fall back to project opening time until the first recorded progress. Family shelter and access take precedence, with camp timber protected for staffed family homes. After founding, ordinary projects share first crew slots and idle buildings move up after one day. Costs and work rates are unchanged. No items changes.

Strict release Clippy passed. Workspace release tests passed 1,274 with 65 ignored. At 90 days all seven layouts across six seeds retained median population and housing. Two of three existing saves housed three fewer people at 90 days. All three housed everyone present at 120 days. Reports 15 and 16 lacked a save. Eight approximate replays and eight clinic priority variants ran for 120 days against 80-day controls. In the valley the second shop opened on day 12 instead of 43, the clinic on day 59 instead of 47. Clinic priority from day 23 brought it forward to day 54. Watch clinic waits and housing in live play. Human acceptance and distribution remain open.

## Farm collection and first winter | 2 January 2027

In fantasysim-game, settlement households can collect from staffed farms within 24 horizontal street tiles on the same walking network. Workers can carry a share home from farther away. A cart leaves six portions for local use and uncollected cargo stays reserved. Bulk stores hold up to half a year of rated demand before bonuses and spoil slowly. No schema change. The sibling fantasysim-items repository supplied the terrain fixture and was unchanged.

Strict release Clippy passed. The release workspace suite passed 1,270 tests with 65 ignored. Off-tree runs covered 115 cases and 23,880 elapsed days, including three 1,080-day tests. On six seeds, nearby homes and farms alone reached a median 57 at 90 days with no missed meals after day 30 through day 90. The Day 7 Map 211 save missed 1,959 of 38,303 winter portions, previously 37,383. Watch early spring stocks, emergency import costs, rapid expansion and long-term waiting lists. Human acceptance and distribution remain open.

## Mixed zoning and Map 211 | 2 January 2027

The opening now follows settlement milestones instead of expiring on Day 3. Priorities cover household gates, the first farm, shop and workshop and the streets they need. The first nearby family may bring provisions to help a staffed farm with a street backlog during shortages. Homes on other levels forage from a finished surface entrance. Frontier hearings and petitions wait for at least 16 people. The Activity panel defaults to Auto and leaves when founders move in. Its close control and mode persist in options. Road stages and crew movement span the work hour. Travel between assignments remains abstract.

The Day 7 save at tick 4425 had six residents and 48 finished roads. Replay reached nine housed at tick 5132 and all three trades staffed at 5160 with 59 of 114 roads finished. After 30 days it had 15 housed. Four seeds (46, 47, 48, 211) on compact and grid layouts reached 22 to 25 housed after 30 days. Before the harvest these towns can still miss meals, delaying subsequent arrivals. Track that balance separately. The release workspace suite passed 1266 tests. The ignored replay_stalled_mixed_town takes OBSERVER_ACTIVITY_SAVE pointing at the stalled Day 7 file. Use the earlier settlement file for capture_activities. Checked road work on a GPU capture and worker continuity at 1x, 4x and 12x.

## Opening at normal speed | 2 January 2027

Game sim/src/meadow/works.rs, pacing, settlers/night.rs and economy/daily.rs tune founding contracts, wagon unloading, water, evening availability, access streets, first farm and market, and the first nearby family. The founding window lasts up to three simulated days, nine housed residents and one incoming family. Existing contracts retain their quotes. The clock still advances one two-minute tick each second at 1x. No changes in fantasysim-items.

Game preview/src/ford/meadow/work_panel.rs shows current activity, labor, materials and overnight timing. Completion notices and the first timber trip are visible. A fresh 16-tile street replay housed six people by tick 212, staffed a farm at 300 and a shop at 390, with three arrivals at 390. The saved map replay from tick 87 reached these milestones at 303, 393, 783 and 480 respectively. Check overnight quiet periods and wider layouts during playtesting. Release build and workspace tests passed (1264 tests), followed by the preview suite, fresh and saved GPU checks and strict workspace Clippy after the delivery animation adjustment.

## Settler work and founding priorities | 2 January 2027

Game preview/src/ford/meadow/view/activity.rs draws current camp duties and assigned crews. The follow camera uses the project level. Roadbeds and frames follow lot progress. The renderer interpolates trips and tool strokes within shifts. Construction assignments have no simulated commute, so a change of site can reposition a worker directly.

Game sim/src/meadow/{works,parcel,pacing/shelter}.rs prioritizes assigned family homes and feasible road entrances while preserving manual priorities, basic needs, crew sizes and tick timing. No changes in fantasysim-items. In the saved town replay the first family moved at tick 2430 with three surface roads complete and the second at tick 2550. The release workspace suite passed. GPU checks covered unloading, water, roads, supplies and building across the surface, mine and canopy. Review visibility at normal play speeds and shift transitions in person.

## Find settlers | 2 January 2027

The free-play map has a temporary button beneath Menu. It centers the camp, cycles through campers and disappears when everyone moves in. The badge uses the live camp roster. Camera tracking accounts for surface height. Alerts leave room for the button. Game preview/src/ford/meadow/{finder,mod,panel,flight,tutorial,alerts}.rs only. No simulation, save or fantasysim-items changes. Release build passed on single-job retry, formatting and strict preview Clippy passed, preview library 486 passed and 19 ignored. Separate GPU test passed. Reviewed target/finder-review/{finder,camp,settler}.png. Confirm discoverability in playtesting.

## Road construction visibility | 2 January 2027

Game preview/src/ford/meadow/{view,panel,zoning,mod}.rs now shows survey lines and striped barriers until each road tile opens. Parcel, community and civic guidance recognizes unfinished frontage and respects active access on corner lots. Construction timing and routing are unchanged. No edits to fantasysim-items. Release build passed, preview library 484 passed / 18 ignored. Ran the GPU lesson capture separately and reviewed target/lesson-review/homes-1280.png. Check player recognition on busy junctions in playtesting.

## Settlement pacing AQ through AZ | 1 January 2027

Phases 357–436 begin at db73ecd. See docs/observer/PacingMatrix.md and AY-First-Street-Playtest.md. New unguided towns opt into sim/src/meadow/pacing, works, provisions and briefing. The short guided street in preview/src/ford/meadow uses actual labor and preserves the two original families. In the report reconstruction the same six founders remain at tick 332. Thirty controlled towns yielded Day 90 medians of 9, 54 and 59 people. At year five on seed 46 the moderate layout had 52 housed and 10 waiting. Keep displacement and Haven returns separate in future tuning.

Hold public rollout. Confirm first-time controls, narrator output, motion, winter travel and housing recovery on real maps. Check automatic guardians during succession, independent source economies, worksite wages and visuals, barter, clinic inventory and local services. Keep 24x and 48x experimental. The release workspace passed 1,255 tests with 62 ignored. Separate release tests cover the 90-day matrix and five years. The final Day 1 gate passed separately. Review local target/lesson-review, target/az-evidence and target/trafficAZ.log. Milestone executables through AY passed 18 visit captures each. Rebuild AZ after this commit. The adjacent junction work remains separate.

## Curved road junctions | 1 January 2027

Game preview/src/ford/meadow/view/architecture.rs follows terrain triangles and clears shared dirt shoulders at junctions. Routing and sibling fantasysim-items content unchanged. Added an offset three-way junction regression. Formatting, strict preview Clippy and release build passed. Preview tests passed 473 with 17 ignored. Check the reported junction visually in the original town on relaunch.

## Both families in the first cottages | 1 January 2027

Game b11005c through 93e9746. Sibling content 5caf9e4 unchanged. In preview/src/ford/meadow, 208af1c restores Kokoro af_heart for arrival (scripts/Render-Voice.py, clip 699), 6db9d6b clears the Civic panel and 93e9746 updates clips 605–606, home.rs, tutorial/settlement.rs, home/tests.rs and Alder-Vale.md. The original zone fits two households. The last family needed to unload before competing for housing. Tutorial Map simulates the prior camp day and waits for both moves. Free Play unchanged.

Formatting and strict workspace Clippy passed. Preview tests passed 472 with 17 ignored. Ran capture_first_settlement separately and inspected cottages and clinic at 1280×720. See target/{captureHomes.log,fullFinalHomes.log,lintFinalHomes.log,buildFinalHomes.log,visitsFinalHomes}. Release visit check exited zero with 18 frames. Launch target/release/fantasy-observer.exe SHA256 A9378ED42FE7C6FA5CD787C9C83BC92369E306AAE2FD01D89DFD736BE8FCEDEE. Review audio by ear and framing at 4K on a fresh Tutorial Map.

## Founders before the first street | 1 January 2027

Game 52901fa through dfbc4f1 plus docs. Sibling content 5caf9e4 unchanged. New Game → Tutorial Map opens with six live homesteaders, Windows speech and one highlighted action leading to the recorded road instructions. See preview/src/ford/meadow/{home,mod.rs,tutorial,view.rs} and Alder-Vale.md. The first household moves into the tutorial cottage. The other waits for eligible housing. Tests covered the click, identities, graduation, additional zoning and save restoration.

Strict workspace lint and formatting passed. 471 preview tests passed, 17 ignored. Separately ran capture_first_settlement and reviewed the arrival and road placement at 1280×720. Verify audible speech and 4K framing in live play. Release --visit-check produced 18 images and exited zero. See target/{fullArrival.log,lintArrival.log,buildArrival.log,visitsArrival,guidegpu.log}. Launch target/release/fantasy-observer.exe SHA-256 62EA851183D6DCF32B3A07C7BB6D8075E27937E5E7B4EF2D09AD086AA3F23F10. Previous running executable retained as fantasy-observer-before-arrival.exe.

## Guided road opening | 1 January 2027

Game 627de29 through e5c9afb plus capture harness and docs. Sibling content 5caf9e4 unchanged. New Game → Tutorial Map now opens the recorded, constrained road walkthrough. The camp guide is optional under F1 → Practice list and uses Windows speech. Updated preview/src/ford/meadow/{home,mod.rs,pioneers/guide.rs,view.rs} and Alder-Vale.md. Camp detail stays consistent through street zoom. Distant figures still simplify.

Strict workspace lint and formatting passed. 470 preview tests passed, 17 ignored. Separately ran the ignored capture_first_settlement and checked dirt.png and drag.png at 1280×720. Release --visit-check produced 18 images and exited zero. See target/{fullRoad.log,lintRoad.log,buildRoad.log,visitsRoad,guidegpu.log}. Release target/release/fantasy-observer.exe SHA-256 4C8DC83D0906A17D5E03545CF5B62BFE00ABCEF5ED24E595C85C6E97EBFBE2DC. Check speaker output and 4K camera transitions in live play.

## Title, teaching, Field Guide and save recovery | 1 January 2027

Game a5a71f0 through d417285 plus this documentation. Sibling content 5caf9e4 unchanged. See Alder-Vale.md, preview/src/ford/meadow/{home,access,pioneers,discovery}, sim/src/meadow.rs and sim/src/meadow/exchange/obsolete.rs. Launch target/release/fantasy-observer.exe → New Game → Tutorial Map. Press F1 for practice and examples. World Atlas is under Pick a Map.

Phase checks followed by locked workspace tests (1,165 passed, 58 ignored, zero failures), formatting and strict workspace Clippy. Ran the ignored capture_first_settlement separately and checked title, older maps, new game, map picker, camp and Field Guide at 1280×720. Release --visit-check exited zero with 18 images. Evidence in target/{fullMenus.log,lintMenus.log,guidegpu.log,buildMenus.log,visitsMenus}. Release SHA-256 94AF4211F75C232777F06D76BEFC9E6662E2C6694C0409CDE1C3C5181C633478.

Before rollout, check copies of actual prior builds' saves. Tests used generated old records. Keep preserves unavailable local saves and blocks local autosave when its slot is unavailable. Removal requires a recognized incompatible slot and archives files in place. Atlas registries and unverifiable files are excluded. Further review should include large text and other resolutions.

## First Settlement | 1 January 2027

[AR through AY acceptance review](FirstSettlement.md). Game 8d28c42 to 7ca4ba2 plus documentation, sibling content 5caf9e4 unchanged. Launch target/release/fantasy-observer.exe and choose New Settlement → First Settlement. Updated preview menus, inspectors, voice, guided lessons and tests, sim town save data and election query, and Alder-Vale.md.

Formatting and strict workspace lint passed. Final locked workspace run had 1,150 passing, 58 ignored and zero failures. Separately ran capture_first_settlement with GPU and inspected opening frames at 1280×720. The release visit check exited zero with 18 PNGs. Local evidence in target/fullFirstTown.log, target/lintFirstTown.log, target/guidegpu.log, target/buildFirstTown.log and target/visitsFirstTown. Release SHA-256 14BF8063437743F06550A6F030B9AD87A434C8015C54DA58DE8C7A0697B4D259.

Next run a full player-led town from departure to legacy. Review waiting periods, failure recovery, family continuity across districts and generations, Windows voice quality, keyboard use and high DPI. Keep the partial entries open. AQ performance endurance remains separate.

## Performance protection and regional scale | 1 January 2027

[AN through AP verification, timings and remaining interactive checks](PerformanceProtection.md). Game 676f298 to efeae4a, sibling content 5caf9e4 unchanged. Changed scripts, preview rendering, scheduling and profiling, and sim connected-town processing and fixtures. Ran workspace tests, strict lint, release build, milestone checks, memory sampling, GPU reference and visit tests. Evidence in target/PerformanceAP, target/soakAP and target/visitsAP. Next compare live input and movement at 1× and 12× on the owner's desktop. Player acceptance and AQ remain open.

## Scale and continuity | 1 January 2027

[Phase ledger and measured release results](ScaleReview.md) covers AF–AM, phases 205–268. See d8016c0 for the tested source. Verification includes baseline archive comparisons, busy visits and linked markets. Continue with input latency during simulation and map changes, the paused and 1× frame regressions and camera review. No content changes.

## Performance review | 1 January 2027

[Release benchmarks and remaining decisions](PerformanceReview.md). Base 337dcfe. Game changes cover census, age and household lookups, save encoding, checkpoint readback and the optional 4K market stress test. No item edits. The final release SHA-256 is 55C2210C5AF5A6EC5DB612A0CDE74260763FC89CBDE905A14A6F9226C3E942B8. The 12× metro update median moved from 28.44 to 21.07 ms. Four baseline saves matched exactly. Workspace tests passed 1,071 with 49 ignored before the additional 4K test, which passed separately. All release visits, metro replay, both six-city variants and the 320-ward week passed. Continue with interactive frame pacing and checkpoint responsiveness.

## Building inspector | 1 January 2027

Game base b36068b. The four local phases cover direct and directory inspection with explicit management (4de0f15), person and visitor rosters (d80d99b), accounts, supplies, watch, labels and tours (092c4fa), then persistent visitation and history. See Alder-Vale.md under Inspect a building, preview/src/ford/meadow/inspector.rs and its modules, and sim/src/meadow/economy/ledger.rs. No authored content changes. Existing planning and UI design edits in the two checkouts are separate.

Phase 1 passed 395 preview tests after restoring Follow guard and requiring Manage property to add a flat. Phase 2 passed four inspector tests. Phase 3 passed seven focused tests and the GPU review. Phase 4 passed cargo test --locked --workspace (1,070 passed, 49 ignored), formatting and strict all-target workspace Clippy. After route and return-navigation refinements the preview library passed 401 tests with 12 ignored. The separate capture_buildings GPU run rendered the tavern in target/buildings-review at 1280 by 720. The optimized Windows build passed --visit-check (16 visits, catalogue and local response) and --metro-check.

Staff and title observations are daily. Recent visits count local leisure and civic arrivals and grocery collections, including empty baskets. No per-shop grocery payments inferred from household budgets. Visiting town identities remain separate from local follow controls. History retains 32 detailed visits and 24 milestones per site and a seven-day frequency window. Independent play acceptance remains open for large-town label density, busy multi-storey properties, and regional visitors. Test a tavern from both map and directory, compare inside and outside guests, follow a patron and return, then save and reload across midnight.


## Lantern Street management | 1 January 2027

Game base 828d1ee. Six local phases. 9e49ff7 prevents unintended edits and redirects independent trade. 1eb1b05 adds shared navigation and a map view. 10fc819 previews food policy. 379cc2c reviews road services. 9d6b8cf integrates street works, customs and regional freight. Phase 6 adds keyboard focus, guided confirmation, player documentation and GPU checks. The narrated lessons combine Apply and exit to preserve voice timing. See Lantern-Street.md, Alder-Vale.md, preview/src/ford/meadow/lantern.rs and its modules, panel, ribbon, tutorials and sim/src/meadow street, customs and utilities. No authored content or schema changes in fantasysim-items.

Focused tests passed at each phase. The first integrated run caught two narration count mismatches. After correction the locked workspace passed 1,057 tests with 49 ignored. Formatting and strict workspace Clippy passed. Run cargo test --locked -p observer-preview --lib lantern -- --include-ignored for 12 focused checks including 21 GPU captures in target/lantern-review at 1280, 1920 and 3840 widths. The Windows release passed --visit-check (16 visits, catalogue and local response) and --metro-check. Independent player acceptance remains open. Compare inspection and map editing, new regional trade against Copperdeep customs, and food review in a busy settlement.

## Buildings directory | 1 January 2027

Owner requested all three discovery phases with local tests and a commit after each. Game base 48b57d4. Items d88343b unchanged. Phase 1 (8603353) added the property catalog, filtered map and Atlas integration. Preview library passed 384 tests with 10 ignored and strict preview Clippy passed. Phase 2 (f7dc176) added saved favorites, relocation and observation controls. Simulation library passed 643 tests with 34 ignored and four directory tests passed. Favorites use an optional per-town journal field. Filters last for the session.

Phase 3 adds district, activity and economic filters, metric sorting and links to journals and supplier sites. See Alder-Vale.md, preview/src/ford/meadow/buildings.rs and its modules, the Atlas, Inspect and ribbon controls, and sim/src/meadow banking, production, venue inventory and journals. Run cargo test --locked -p observer-preview --lib buildings -- --include-ignored to reproduce nine checks and four 1280 by 720 frames in target/buildings-review. Verified the Founders' Day tavern name and address, capacity, staff, map, close inspection and match controls. The first visual review prompted scaling the map to developed land. Strict workspace Clippy passed. cargo test --workspace --locked passed 1,051 with 48 ignored. The directory capture passed separately. Formatting and the locked Windows release build passed. The release --visit-check exited successfully for all sixteen visits, catalogue and local response in target/buildings-review/visits.

Independent acceptance remains open. Start by using Ctrl+F in a large town with several districts, compare similar venues and check the saved favorites after a firm moves. Large-town directory frame time has not been benchmarked.

## Alert and advisor usability | 1 January 2027

Seven local phases in fantasysim-game. Navigation ce118cb, decisions 7ba031b, destinations ef28316, alert purpose 0f85c32, action labels 6a54030, advisor routes and history 58a4d0e, then visual and interaction verification. Sibling fantasysim-items unchanged. No save format change.

All eight alert routes and all 26 advisor buttons passed automated hit testing. The Scholars checks cover accepting, completing and letting a request close automatically. Reviewed 36 native 1280 by 720 captures including forced advisor topics for layout. A housing click could leave the pointer over another service, so zoning instructions now stay visible. Reproduce with `cargo test -p observer-preview --lib capture_alert_destinations -- --ignored`. Images go to target/alert-review. Forced topics exercise layout independently of trigger timing.

Formatting and strict workspace Clippy passed. Locked workspace tests passed 1,042 with 47 ignored, including the GPU test run separately above. Windows release build and visit check passed the catalogue, sixteen visits and local response. First-time player acceptance and natural notification timing across longer play remain open. Continue the continuity work below.

## Continuity • V–AE • 1 January 2027

[Review of phases 175–204](ContinuityReview.md) lists all 30 tested commits and outstanding requirements. [Acceptance matrix](Continuity.md) keeps every phase open. Formatting and strict Clippy passed. Workspace tests passed 1,028 with 46 ignored. The Windows release at 14:22:51 passed all sixteen visit reload probes, local response and metro replay. Continue with named regional rosters, lifetime ownership transfers, passenger river transport and the integrated family journey.

## Continuity · V · local response and actor audit | 1 January 2027

[Open review and proposed phases 175–204](Continuity.md). Four independent review columns cover phases 26–204. Local defense uses resident models and selection. Regional columns and expeditions have status flags pending real rosters. Keep routes now survive all 48 drill reloads. See phase 175 for remaining player checks and phase 176 for the outstanding audit. Game changes only in fantasysim-game. Sibling fantasysim-items unchanged.

Workspace tests passed 1,011 with 46 ignored. After alert and shield adjustments the preview rerun passed 365 with 9 ignored. Formatting and strict workspace Clippy passed. Windows release 13:45:41, 70,462,464 bytes, SHA-256 `ED7708CB34EA73BEE7366CCC48DCFF9FADC328D4F003BBEDE212940890ABC85E`. Release visit check passed the catalogue, sixteen visits and local response. Metro replay matched. Human gameplay and visual acceptance remain open.

## Living world · phases 95–174 | 1 January 2027

[Review, release probes and remaining acceptance work](LivingWorldReview.md). All 80 phase commits passed focused tests in sequence. Use the main menu’s Visit the World for all sixteen visits. Workspace verification passed 1,008 tests with 46 ignored. Strict Clippy and formatting passed. The 13:23:47 Windows release is 70,471,168 bytes, SHA-256 `64451CF3C088ABD1F70555CD62AF07D61F51DC17BDF453C5C1CC2434DDEB563D`. Keep the outstanding cases in the review open, particularly end-to-end inheritance and manufacture, independent tenants, water crews and the remaining actor audit.

## First settlers and E–K follow-up | 1 January 2027

[Build review](SettlersReview.md) tracks tested changes across all 42 phases, open acceptance work and the ten visit captures. Workspace tests passed 951 with 41 ignored. The final market and lighting changes passed the preview library again. Formatting and strict Clippy passed. The Windows release at 11:59:40 local time is 69,947,904 bytes, SHA-256 `5F8BED1F63390EAE2AA44B27014586204A4A3028E9573ADCA6717FDA0B3C7991`. Both --visit-check and --metro-check passed. The metro scenario matched with 12,197 residents.

## First settlers and E–K original pass | 1 January 2027

See [the build review](SettlersReview.md) for play instructions, phase commits and remaining acceptance checks. New Game → Founding expedition offers five independent origins and eight review visits. Regional sponsorship is available from eligible source settlements. The release executable was rebuilt and checked with --metro-check. Workspace tests passed with 41 ignored, plus two separate founding tests. Prioritize the outstanding economy and visible resident audits before treating the roadmap as complete.

## Regional proportions A–D | 1 January 2027

The owner requested work across phases 26–52 with independent player-founded towns, playable buildings, visible residents, tested local commits and a Windows release. The [roadmap](Regions.md) records delivered scope and remaining limitations. [Try the region](../../Alder-Vale.md#try-the-region) covers both new visits, House Walk, the away team, ordinary Free Play and the backquote guide. See [ScaleAudit.md](ScaleAudit.md) for mesh measurements and memory, timing and save evidence.

Game baseline bc3e9ea through f48795d with a closing formatting and verification pass. Items d88343b unchanged. Changes span sim/src/meadow, preview/src/ford/meadow, scripts/Verify.ps1 and the guides. Household leases use the loft network. Extended wards share identity and clock while keeping separate budgets. The developer-selected timings, travel distances, relief formula and seven-a-side league need owner play review. The large synthetic benchmark excludes inter-town roads and rendered crowds.

Focused checks ran per phase. The first workspace pass caught a reader switching floors under light demand. Fixed in 1f8e4e8. Final cargo test --locked --workspace --no-fail-fast passed 850 with 41 ignored. Cargo fmt --all -- --check and cargo clippy --locked --workspace --all-targets -- -D warnings passed. Built both locked release targets. Verified new labels in target/release/fantasy-observer.exe. The first Windows PowerShell prebuilt report checked an unfinished GUI process. Verification now waits for its actual exit.

First next check for the owner is Visit Neighbours → Follow coach → Resume, then compare a crowded connected region with the isolated benchmark. Player acceptance remains open.

1 January integration entry. Verify.ps1 -Prebuilt replay and GPU capture passed against the rebuilt runtime, including all route thresholds. Source checks were run separately as recorded above. Evidence in target/reviews/20270101-092853-343/report.json and target/region-all.log.

## Capacity and overcrowding | 1 January

Open New Game → House Walk. Click left from the overview to reach stops 15, 14 and 13. The [tour notes](../../Alder-Vale.md#watch-families-make-room) explain how to compare temporary bedding, a weekly purchase and recovery. All three homes use ordinary live reviews over seven opening days. The arrival schedule and opening cash are curated. The simulation shares sleeping places and occupant priority with rendering and the roster. Housing projects, estate subdivisions and moves check available space. Sleep history follows the household while installed frames stay with the building.

Inspect occupied homes to page through every resident. Public and private workplaces report the inventory for their type. Treatment rounds and work shifts are distinct from simultaneous capacity. Recheck hospital access in large cities, with 116 daily treatments at base service instead of 1,000. Regional guests occupy booked inn places. Independent overnight guest routines, separate apartment leases in one building, and moving horse or coach traffic remain outside this build. Estate branches can still take an eligible separate lodge. The floor plan supplies berth counts and furniture, with no free-form furniture editor.

Work in fantasysim-game only. Read the sibling fantasysim-items design materials without modifying them. Keep manual play review open. Final workspace validation passed 810 tests with 40 ignored. The focused seven-test preview run included offscreen captures. Formatting and strict workspace Clippy passed. The optimized fantasy-observer binary was rebuilt and checked for the new labels.

## Full floors and the expanded House Walk

Use New Game → House Walk. Tour eight households and four workplaces using the arrows, then inspect the estate cellar, isolate a bedroom level or spread the Goblin townhouse. See the [player guide](../../Alder-Vale.md#follow-a-household-on-living-street). The floor controls are local to the focused building. Overhead follow tracks the resident on the stairs. First person keeps the surrounding building intact.

Dense upgraded homes can grow vertically. Existing household capacity stays at six. Paid yard stores reduce repair costs. Cellar supply runs illustrate meal preparation using the existing food inventory. Underground cutaways lift the room to grade. Additional workplace floors use existing jobs and visits. Castle controls reveal built upper rooms. No new apartment tenancy or separate business per floor.

Validated with 800 workspace tests passed and 40 ignored, 73 targeted preview tests passed including offscreen rendering, strict workspace Clippy and formatting. Release target rebuilt. Manual interactive play remains to be checked.

## Professional Skyball at Match Day

Open New Game → Visit Match Day for the 10×10 stadium, then pan left for the neighborhood game. See the [weekly sports table](../../Alder-Vale.md#weekly-sports). Both grounds use the normal staff, admission, match result, local career and market systems. The stadium has 240 assigned places with aisle routes. Seven-a-side formations illustrate the match. Individual passes do not determine the score. Locker rooms and parked vehicles are scenery. Concession meals use the existing connected market logic, with no separate queues at the four stands.

The observation_offscreen test renders stadium, pro_pitch, clubhouse and arena_floor. Inspect the central steps, both team rooms, and the clear route between the concessions. The standard release executable was rebuilt. Checked offscreen, without an interactive desktop session.

## House Walk and three-a-side Skyball

Open New Game → House Walk. The [player guide](../../Alder-Vale.md) describes the prepared households and [Kingdom notes](Kingdom.md) list dimensions. Recheck all five normal focus distances with the observation_offscreen test. Match Day uses the existing arena lot. The two clubs have three positions each and share career results within each side. On-court movement is illustrative. Larger league grounds and individual possession simulation are open. The standard target/release executable was rebuilt and checked. No items repository changes.

## Kingdom | Phases 11–25 playtest

[Regional playtest, limits and repeatable checks](Kingdom.md) · [Living Street](LivingStreet.md)

Open New Game → Visit Match Day for live sports and tavern guests. Free Play uses district-based maps, with Kingdom as the default. The locked workspace run passed 772 tests with 40 ignored. The seven-day regional benchmark finished at 20,480 residents in 320 replicated towns. See the playtest notes for camera boundaries, vehicle and supply limitations, economic work and remaining buildings. The game changes are local commits. The items repository has no changes from this pass.

## Living Street | Phases 1–10 review build

[Playtest, scope, balance and verification](LivingStreet.md) · [Player guide](../../Alder-Vale.md) · [Original plan](Buildings.md)

The larger home, four levels, eight peoples, daily follow log, civic travel, crew-dependent work and household routines are ready to review. See the phase table for remaining work. The 360-day comparison found 114 residents versus 202 on the same 150 housing tiles. Investigate treasury differences before retuning the game. Preserve legacy placement in established towns. Review under crowded conditions and keep long-lived indoor queues, multistorey routes and exceptional sites open.

The locked workspace run passed 750 tests. The supplementary 42-test run included GPU checks. Monthly saves passed across three live years. Build the separate review executable with the command in the review guide.

## Living Street | Phases 1–4

Choose New Game > Visit the neighborhood. The four-layer town starts paused. Inspect a family and follow a child at the canopy school. School assignments require a district route, access and a staffed place. Primary shoppers remain available. The scene uses the layered town, not a replica of the owner's save. The ordinary start remains empty.

Fixed resident scale and fitted ground-level homes to plots. 2 proportion checks, 8 interior checks, 4 movement and shared-room checks, household clock test, school round-trip, four-layer scene and 11 home/menu checks passed. Timetables and visible indoor paths use the live clock. Domestic actions do not charge the household a second time. Freeform renovation, persistent indoor queues, multi-storey stairs and a full town scale conversion remain open.

## Buildings and daily life | Phase 0

[Plan and acceptance checks](Buildings.md). Run scripts/LivingCatalog.ps1 from the root. Checked 35 institutions, 9 trading identities, 8 housing grades and 21 business stages. Baseline locked workspace passed 690 tests with 37 ignored. Existing 3,400-person stress figures are historical. Fresh hardware baselines, the original riverside save and full placement survey remain open. Working in the game only.

## Prosperity & Trade | Stages A and B

PT 1–10 cover Treasury wording, overview, Development, Income opportunities, Expenses, construction cards, advice, History, F1 lessons and F9 diagnostics. See [Reading the Treasury](../../Alder-Vale.md#reading-the-treasury). The preview collects session-only history in preview/src/ford/meadow/trends.rs and presents it through ribbon/desks.rs and ribbon/clarity.rs. sim/src/meadow/finance.rs exposes read-only observations. No changes to settlement formulas, save fields, or sibling fantasysim-items content.

PT 11 and follow-ups cover the live and projected audits, GPU captures and findings from the screen review. PT 12 records the [balance review and reproduction steps](Prosperity-review.md). Keep the current balance. The pre-UI baseline and subsequent six-test run produced identical 84 matrix and two village readings. Workspace tests passed 690 with 37 skipped by default. Ran the four opt-in clarity trials and one GPU test separately. The full preview suite and strict workspace Clippy also passed after lesson wording changes. Keep generated captures and logs in target only.

Open review includes independent play, original player saves if supplied, additional seeds, longer live testing for large cities and approval before Stage C. Current reports distinguish settled income from readiness and base staff costs. They cannot recover individual past fee payers or exact departmental payroll from old saves.

## Take a resident tour

Phase 7 adds timed street-level tours of directory and family results. The pool is fixed at launch, with unavailable walkers skipped at each cut. Checked filtered rotation, pause, subject removal, camera restoration, manual controls, the preview suite, strict Clippy and offscreen captures. No tour state in saves.

## Follow a resident indoors

Phase 5 adds observation-only room visits, including tree and underground homes. Checked the preview suite, strict Clippy and offscreen home, work, shopping and sleeping scenes. Indoor gestures are illustrative. No new indoor pathfinding or economic state.

## Favorite residents

Phase 6 extends preview/src/ford/meadow and sim/src/meadow/journals.rs. A defaulted set of stable resident IDs persists with each town. No companion changes. Strict Clippy and 256 preview tests passed, including a save/restore, directory, family and alert check. Manual review of long-running family changes remains open.

## Surface pedestrian movement

The game preview now joins incoming and outgoing streets with curved paths, reserves space at terrace steps, and adjusts for other pedestrians, local delivery carts, the sightseeing horse and street fixtures. See preview/src/ford/meadow/view/walking.rs and walking/tests.rs. No simulation, save format or companion content changes.

Workspace formatting, strict preview Clippy and 255 preview library tests passed (7 ignored). The focused run also included the offscreen observation test. In the 180-frame town sample at 1x, no two measured surface walkers were closer than 0.25 world units. The largest frame displacement was 0.21 at 20 samples per second. This checks one scene. Review crowded junctions, high speeds and horse encounters by hand. Windows locked the running game during release installation, so the verified linked binary was copied to target/release/fantasy-observer-walking.exe for playtesting. The next regular build can update the main executable once the running game closes.

## Resident Observation Mode | phases 1 through 4

Game preview changes in preview/src/ford/meadow cover picking the visible street crowd, a resident card, double-click overhead follow, third-person orbit and first-person observation. See [controls](../../Alder-Vale.md#observe-a-resident). No simulation, save schema or companion fantasysim-items changes. Local commits aaa45b3, c5c4580 and 9b77b3c cover the first three phases. This entry accompanies phase four.

Focused tests passed after each phase. Final checks passed for workspace formatting, strict preview Clippy across all targets, 250 preview library tests (7 ignored), and the release build. The observation filter with --include-ignored passed all seven checks, including the GPU capture in target/resident-review. Reviewed the card and three camera views. Compared simulation state and encoded save against independent steps at 1x, 4x and 12x. Human review remains open for camera comfort, dense streets, clipping near scenery and changes of elevation. Observation tracks outdoor residents. Continuous interior activities remain outside these phases.

## Local freight visuals

Farm deliveries and gate wagons now draw a hauler with both hands anchored to the shafts. Local deliveries animate the stride during road movement. Regional drivers, delivery counts and simulation data are unchanged. No companion content changes. Formatting, strict preview Clippy, 244 preview library tests (6 ignored) and the release build passed. Reviewed a two-cart GPU sample. Live crowded-road review remains open.

## Business and agricultural growth | BAG-01 through BAG-12

Built on completed PD-08 (69ff799). Game changes are in sim/src/meadow (parcel, enterprises/development, investment, banking, finance, competition and economy), sim/tests/business_growth.rs, preview/src/ford/meadow and [Alder Vale](../../Alder-Vale.md#watching-businesses-acquire-land). Companion fantasysim-items commit d88343b updates the 2026/Requirements player requirements and development roadmap plus docs/observer/CONTENT.md. No terrain fixture or dependency changes.

- BAG-01 to BAG-03 preserved the PD-08 trade baseline, shared residential land checks and introduced paid construction with delivery checks. Repainting a site can cancel the order without charge.
- BAG-04 to BAG-06 exercised six improvements per sector, including constrained farms. BAG-07 and BAG-08 moved firms on the same road and freight networks, preserved startup valuations and left reusable shells. An in-flight move reloaded and replayed identically. Tested title, credit, stock and reopening.
- BAG-09 and BAG-10 added model changes, a construction badge, inspection and news. Set OBSERVER_BUSINESS_GALLERY to an existing directory and run the business_gallery preview test for twelve native renders. Reviewed the human gallery, enlarged the courtyard models, then checked plot bounds and kept outbuildings clear of specialized working beds. Independent review of cultural variants, interiors and scale in the running game remains open.
- BAG-11 and BAG-12 exercised ordinary Single hiring as well as crew capacity. Family owners previously collected all operating profit. While saving toward construction they now leave up to half in the firm. The day 420 workshop retained 290 crowns instead of 18. Dividend, family rescue and accounting checks passed.

Verification on Windows passed formatting, strict Clippy on both libraries and tests, 411 active simulation library tests, 243 active preview library tests and ten active simulation integration tests. Additional runs:

- Run cargo test --locked -p observer-sim --test business_growth -- --ignored --nocapture. Without grants, the riverside farm moved and reached 5×8. The open road-end farm reached 8×8 on day 696 and the shop reached 5×5 on day 460. The separate workshop reached 5×5 on day 2268. Reloaded after footprint changes.
- Run cargo test --locked -p observer-sim --lib -- --ignored business_live_century estate_scale --nocapture. A small street ran 100 live years, ending with 12 residents and three firms. The scale trial reloaded at days 1, 10, 20 and 30, ending at 1,127 households, 3,403 residents and 4,171,108 save bytes in about 380 seconds. This measures the opening month at scale.
- Run cargo test --locked -p observer-sim --test private_development -- --include-ignored --nocapture. Bankruptcy fell from 51 to two after exports resumed, matching PD-08. The hybrid run used one live day and 359 projected days per year with reloads every 25 years. Year 500 ended at 118 residents, 87 firms and 33 bankruptcies, compared with 118, 85 and 33 before BAG. Watch persistent vacancies in play. A fully live 500-year run, independent gameplay acceptance and release remain open.


## 2026-12-31 | F9 game logs and report archive

The game preview records current and previous session logs under FantasyObserver/Logs, each capped at 2 MiB. F9 offers both together by default. See Alder-Vale.md, Sending feedback. No simulation or fantasysim-items changes for this work. The sibling fantasysim-website-manage adds private log viewing, ZIP download and migration v0.2. Roll out management first, apply v0.2, then release fantasysim-website and the game. No production changes made.

Seven focused preview tests passed including the 720p F9 render. Preview Clippy passed with --no-deps --lib --tests and warnings denied. The public and management suites passed 11 and 8 tests respectively. Local cross-site verification covered authenticated log reads and ZIP contents. Live rollout and production checks remain pending.


## Private development | PD-01 through PD-08

- PD-08 Investor confidence follows realized economic conditions. Housing bids and rents respond to vacancies. The simple exchange counts competing firms once per sector. See [Private investment and empty lots](../../Alder-Vale.md#private-investment-and-empty-lots). Simulation and preview libraries passed 399 and 241 active tests respectively. All ten active simulation integration tests and strict Clippy on both libraries and tests passed.

Run `cargo test --locked -p observer-sim --test private_development -- --include-ignored --nocapture`. The seed 46 Free Play street had 89 residents and 10 farms, 35 shops and 16 workshops on day 15. After exports stopped, 51 businesses were bankrupt on day 47. Ten days after resumption two were bankrupt. Reload produced the same world. The hybrid trial ran one live day plus 359 projected days each year for 500 years, saving and reloading every 25 years. Year 500 had 118 residents, 85 firms and 33 bankruptcies outstanding. Review fast refinancing and sustained vacancy in independent play.

Extra library runs with `-- --ignored estate_projection_500 estate_century estate_scale --nocapture` passed. The fixed projection held seven households. On the isolated 100-year live estate, repairs stalled with 84 crowns due and no household. After unlimited public works resumed, occupancy returned in 15,600 ticks. The 30-day live scale test reloaded 1,127 households at four checkpoints and ended with 3,403 residents, 4,120,920 save bytes and 384 seconds elapsed. The original report save, full live 500-year development, visual review and release remain open. Regional backers use outside subscriptions and introductions from paid freight, without cross-map equity transfers.

- PD-07 An eligible local family can buy a vacant private business after four live days, retain a reserve and fund reopening. Seven tests passed, including acquisition, family rescue, succession and reload.

- PD-06 A delivered export introduces one backer for seven days, subject to freight access and trade policy. The latest introduction per sector replaces the previous one. Six focused tests passed, including customs closure, reopening and reload. The release-only metro trial was ignored.

- PD-05 Inspect shows district conditions and a bid estimate. The community overlay shows open-rule business bids and results. Enterprises identifies startup financing. Four focused tests and preview library check passed. PD-04 in 55130a3 adds idle costs and requires a local workforce for refinancing. The vacant shell and workshop recovery tests passed.

- PD-03 Nine focused tests passed. District profits, stock and unsold exchange orders influence interest. Simple export contracts share a finite sector budget. Existing household auctions continue to allocate orders and revise prices.

- PD-02 Three investor risk profiles have separate daily subscription budgets. Borrowing and frozen credit tests, current-build save and deterministic replay passed. Construction uses the existing four crowns per square paid to an outside builder.

- PD-01 Replaced the interim food exception below with staggered speculative reviews. Planning totals remain estimates. The long street and commercial-only street tests passed. See sibling items commit 80d0b41 for all eight acceptance gates.

## 2026-12-31 | Estate sites, families and scale, GE23 through GE30

See [Watching a family build an estate](../../Alder-Vale.md#watching-a-family-build-an-estate). Game work in sim/src/meadow/finance/residential, kin.rs, banking.rs, prosperity.rs and preview/src/ford/meadow. No sibling fantasysim-items source or fixture changes. Earlier observations below describe their original builds.

- GE23 and GE24 survey connected surface frontage, price vacant land, prefer voluntary neighboring sellers and check commissions again at delivery. The builder carries the cost until handover. An offer does not override a later player edit. The original house reopens after three days.
- GE25 adds founder colors, architecture variants, carriage buildings, gates and ceremonial halls. Set OBSERVER_ESTATE_GALLERY to an existing local output directory, then run `cargo test --locked -p observer-preview --lib estate_gallery` for estates.jpg. The first two rows use all eight surface grades. The third row compares underground and canopy manors and compounds. The gallery uses the game shader and individually framed models. Review in-town readability and cultural variation in human play.
- GE26 through GE28 give households six spending outlooks, split liquid savings and additional businesses across branches, suspend branch support during disputes and retain twelve first milestones per founder. The controlled lodge succession and voluntary ancestral exchange tests exercise separate household accounts. Whole businesses transfer, with no fractional stock ledger.
- GE29 counts acquisitions per founder across branches. Existing property is retained. New purchases respect a two-rental limit and a business limit of one quarter of firms rounded up, capped at four. Families waiting for a home protect vacant residential frontage against estate expansion.
- GE30 used `cargo test --release --locked -p observer-sim --lib -- --include-ignored finance::residential population::kin`. All 40 passed. Without a dedicated corner the three starter layouts reached family houses on days 169, 158 and 161, then manors on days 581, 584 and 587. Seed 46 with the extra Auto corner reached a 25-square grand estate on day 1,872 and Surface on day 1,849. The funded century trial recovered after public repairs resumed. The separate 500-year projection kept seven live households fixed.
- Run `cargo test --locked -p observer-sim --lib estate_scale -- --ignored --nocapture` for the 12-row live district. Days 1, 10, 20 and 30 matched after reload. There were 1,127 households throughout those samples and 3,409 residents at the end. Save bytes changed from 3,787,478 to 4,054,565. Housing changed from 147,647 to 163,641 bytes, unchanged at the last two samples. Thirty days took 432 seconds with other checks running. This is a stress observation, not a frame-rate guarantee.
- The locked workspace suite passed. Final library runs passed 394 simulation tests in release and 237 preview tests. Long estate trials were run separately. Formatting and strict workspace Clippy passed. The existing local food adjustments were present during verification and remain separate from GE changes.

## 2026-12-31 | Generational wealth and estates, GE13 through GE22

See [Prominent families and the property market](../../Alder-Vale.md#prominent-families-and-the-property-market). Ten phase commits run from da0cf71 through 28c08df. The Surface and Auto comparison follows in 8e54209. Game changes are in sim/src/meadow/finance/residential, banking, population and society systems and preview/src/ford/meadow. No sibling fantasysim-items fixture or authored asset changes. Current prosperity capacities were used for the new multi-street trials.

**Evidence and interpretation**

- Run `cargo test --locked -p observer-sim --lib finance::residential -- --ignored --nocapture` for the long trials. Three different seed and street combinations reached family houses after 169, 158 and 161 live days. None reached manor size within three years on the dense template.
- With an extra 5×5 corner on seed 46, Auto filled space with a hall. Improved homes peaked at two squares. Surface reached 25 without extra capital. Both ten-year runs reached three resident-owned businesses. The player guide records the timings.
- The funded single-estate century trial used 400 quarterly reloads. At day 36,000 the isolated property was damaged and the treasury could not cover the remaining 84 crowns. Unlimited public repairs restored occupancy after 15,600 ticks. The separate 500-year projection checked accounts annually and reloaded every decade with seven households held at the live checkpoint. Projections do not simulate 500 years of household turnover.
- Review automatic exchanges in a more diverse town and test how often children stay long enough to open lodges. The lodge and succession regressions use controlled arrangements. The estate panel counts founder branches, properties, current firms and generation. Prestige follows household stewardship and patronage. No human visual acceptance claimed.

## 2026-12-31 | Playtest report 2, farm and market construction

In sim/src/meadow.rs a district where households missed the latest meal can support one farm and one shop above the usual population targets when both kinds are present and all are staffed. Pending sites count toward the limit. Only baseline food deficits slow housing. Road, zoning, footprint and finance checks still apply.

Run `cargo test --locked -p observer-sim --lib food_zones_expand` for the long street in sim/src/meadow/food.rs. Before the change 160 residents missed 32 portions with five staffed farms and fourteen staffed shops and no demand for either. After the change both new sites opened on available frontage near the homes. The simulation library had 386 passes and 20 ignored tests. Strict library Clippy passed. No sibling content changes. The original 0.2.0-rc.3 town and the impact on later meal deliveries remain unverified.

## 2026-12-31 | Prosperity playtest

ECO A 3754de7 and sibling fantasysim-items 01bd254 update civic planning and fixtures. ECO B 2411274 adds statements and domestic balancing. ECO C c811ff3 settles matches, visitor sales and exchange orders. ECO D 239e7b4 adds Treasury and City Needs guidance. ECO E covers affordability, athletics, care, difficulty and replay. See [Paying for a village](../../Alder-Vale.md#paying-for-a-village). Sources are in sim/src/meadow, preview/src/ford/meadow, content/src/lib.rs and the sibling fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md.

Reproduce the controlled trials with `cargo test --locked -p observer-sim --lib prosperity_ -- --nocapture`. Seed 46 uses a new residential Free Play town at 10% with one clinic, one school and seven institutions. At day 17 it had 80 residents in 26 homes, 96 income and 76 expenses. Day 90 had 91 residents, no hardship and no arrears. This is a comparable layout, not a recovered player save. The matrix compares 7 layouts and 4 policy combinations at 30, 90 and 365 projected days including reloads. Projections do not advance demographics or tax resistance. Compare operating trends, since daily fractional assessments fluctuate.

The `balance` example now places the capital on buildable ground with current catchments. After 15 live days and projection to day 9,125, the 50-home capital at 75% requested funding had no arrears at 10–20% tax. At 25% and 30% the treasury ran dry despite zero household hardship. The expanded hiring replay also checks that twelve single-day projections give the same world as one twelve-day projection.

Independent play, testing the original player's save if available, multi-year live performance and release packaging remain open. Visitor spending is aggregated. Stipends adjust pay only. The current controls cover staffing, one classroom extension, clinic wings and one grandstand. Tiered institution art, individual tourist journeys, player-set ticket products, a full schedule of new taxes and a new trade treaty system are outside this implemented pass.

## 2026-12-31 | Generational wealth and estates

GE01 through GE12 are individual game commits from 2492515 through 7fbb069. The later replay and observer checks are 1c1fffd, 6b07c62 and f00002a. See [Watching a family build an estate](../../Alder-Vale.md#watching-a-family-build-an-estate). New Free Play towns activate the private market, development and rent aid. Guided settlements and loaded settings keep their previous behavior.

Game paths include sim/src/meadow/finance/residential, kin, parcel, population and society, plus preview/src/ford/meadow. The sibling fantasysim-items/2026/Requirements and docs/observer/CONTENT.md informed the work. No changes to authored assets or the sibling repo.

**Automated evidence**

- The same starter village on seeds 42, 46 and 57 reached a completed family house after 169 live days without extra savings. This checks one layout.
- A single home funded with 80,000 crowns and an unobstructed corner reached grade six on 25 squares within three years. The live century trial ran 25,920,000 ticks with 400 quarterly reloads. At year 100 public repairs had stopped with 44 crowns due. Unlimited public works restored occupancy after 8,400 more ticks. The original building and family did not persist throughout. Reproduce with `cargo test -p observer-sim --lib estate_century -- --ignored --nocapture`.
- The property map controls retained a selected home. Geometry tests checked the bounds of the large surface models. Rerun standard checks with `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked`.

**Playtest and follow-up**

Check visually at multiple zoom levels and review whether rent aid puts too much pressure on a new treasury. Try a corner block with a single street access, a dense street and a road cut. Review the incidence of unassisted manors and compounds across towns. Compounds link existing addresses, day work uses individual commissions and the street simulation handles improvements. Inheritance follows the existing household successor. Voluntary purchase of occupied land, family relocation for luxury, alternative probate rules, separately commissioned amenities and independent households inside a single lot remain open. No human acceptance claimed.

## 2026-12-31 | Five Civic sports and regional cups

See Alder-Vale.md for the calendar and fantasysim-items/docs/observer/Sports-Playtest.md (408784c) for PT10. Open Civic > Sports & recreation. In free play, F1 Guide > Sports lessons starts an optional text coach in the current town. Council > Neighborhood life finds each venue. The connected First Settlement route still features Skyball. The optional sports coach is session-local.

Each sport uses 15 scoring rounds. Clubs need road access and staff at kickoff. Missed rounds prevent a result. Daily trips account for late starts, work shifts, seating and discretionary purchases. Residents have a favourite sport, starts and wins. Club entries fill vacancies. Amateur, professional and coach designations use starts, with no separate coaching job or wage. Regional opponents use open corridors after a local debut. Guest entries are simulated at the event, with no visiting household migration. Three qualifiers lead to a final. The last result, league table and last champion persist.

Game verification in target/reviews/20261231-155903-158 includes the five live sports scenes, overlapping fixtures, late opening, save and restore, interrupted scoring, route eligibility and a regional final. Check venue balance, crowd movement, coach pacing and art at other resolutions during human play. No human acceptance claimed.

## 2026-12-31 | One settlement across sixteen chapters

Start First Settlement and continue through the journey board. Opening Night and The People's Voice can be taken early. Every chapter runs on the same city. Eleven separate practice scenarios remain available, and the old extended entry now starts the connected journey. Guided movement accepts pan, both zoom directions, rotation and reset throughout. Exercises retain credit while the player practices. The lower hint button reveals the current target. City needs checks live staffing and demand.

The full route adds workshops, housing, a mixed street, a second shop, a river crossing and branch practice, a choice of service and architecture, resident follow, a staffed arena and cup, emergency supplies and farming, budget and policy decisions, advisor and petition review, trade and diplomacy, an expedition, Keep patrol and a pledge. No forced shortages or unrest. Fast forward to a cup runs normal household and budget simulation. Menu > Save Game stores journey progress with the town. Opening restores at safe tool checkpoints. After graduation, use F1 Guide > Town tutorials to resume at chapter granularity. Future free-play construction can conflict with marked plots.

Review 20261231-152921-412 passed 595 active tests (21 ignored), replay and route checks. Automated walkthroughs covered normal and early match/politics order, different budgets and civic services, existing arena, late chapter branches, verified saves, backups, 29 opening checkpoints and free camera controls. Decoded 136 narration files and listened to samples. Package 20261231-153124-093 matched 272 captures and replayed 12,197 residents. Human Windows playthrough, perceived pacing, camera comfort and clean-machine acceptance are pending.

## 2026-12-31 | Player-built Skyball arena and tutorial practice

After the clinic and growth, practice pan, zoom in, zoom out and rotation as long as desired. Each requires a successful input followed by Continue or Enter. Reset and focus on the cottage to return to school. The next lesson button identifies its destination.

Politics offers a practice ballot using local savings and assumed trust of 50. Three questions allow retries without changing the town. Skyball guides construction of a 3 by 3 Civic arena (800 crowns, two jobs, four crowns daily), then opens Neighborhood life and locates the venue. Matches require a completed arena, road access and staff. Old Commerce arenas now function as markets. No Civic building is granted on load.

Review 20261231-144333-743 passed 588 tests with 21 ignored, replay and route checks. Automated coverage includes both tutorial orders, camera practice at three resolutions, ballot retries and unchanged town data, alternate placement on a partially occupied street, spectator attendance, reload and departure. Decoded all 14 revised clips and sampled Politics and Skyball. Reviewed rendered prompts, placement and completion. Package 20261231-144600-869 matched 269 captures and replayed 12,197 residents. Human Windows input, pacing and clean-machine acceptance are pending.

## 2026-12-31 | Continuous town tutorials

Choose New Game > First Settlement. The completion screen offers Politics, Skyball and Free play. Take both visits in either order and use Next tutorial for 11 more topics in the same town. Each ending offers Free play. F1 Guide > Town tutorials returns to the first unfinished topic during the session. The menu's standalone practice towns and extended tour retain separate starting conditions.

Review 20261231-123957-930 passed 588 tests (21 ignored), replay and route checks. Automated input covered both visit orders at 1280 by 720 and 3840 by 2054, all 89 follow-on steps, the Free play return path, original lots, the workshop, road extension, second market and clock continuity. Decoded 93 narration clips and listened to samples. Reviewed rendered choices, visits, chapter ending and Guide. Package 20261231-124213-335 matched 266 captures and replayed 12,197 residents. Native Windows input, pacing and clean-machine acceptance still need human playtesting.

## 2026-12-31 | Required camera practice after the clinic

Start with Dirt. After the clinic, the town runs for 36 ticks then pauses. Complete movement, zoom in and out, rotation, reset and cottage focus to reach Continue to school. Key taps move immediately. Automatic framing cannot complete the movement task. Focus uses the visible cottage west of the canopy. Exit tutorial leaves the entire walkthrough.

Review 20261231-121430-110 passed 586 tests (21 ignored), replay and route checks. Package 20261231-121636-696 matched 264 captures and replayed 12,197 residents. Reviewed the opening, camera and cottage images and listened to both new transition clips. Input was exercised in automated tests. Native Windows input and human pacing still need playtesting.

## 2026-12-31 | First Settlement camera lesson (superseded)

Explore your settlement teaches movement, zoom in and out, rotation and reset before the first street. The sixth prompt teaches focus once the cottage exists. Skip camera lesson preserves the 30 settlement steps and the original cottage inspection. Elevation stays with the hall and canopy visits. Free play adds keyboard zoom and Camera controls in the F1 guide.

Review 20261231-103818-301 passed 586 tests (21 ignored), replay and route targets. Checked six narration clips directly and reviewed vale_tutorial and vale_open_focus. Automated tests exercised gestures, skip, keyboard, buttons and cottage focus. Package 20261231-104049-758 reproduced 263 captures and the 12,197-resident replay. Human pacing and input comfort remain open for playtesting.

## 2026-12-31 | City Needs and playtest feedback

City and Civic now share 14 City Needs categories, shortcut actions and consistent zone names. Housing reports waiting families and missing beds. Initial families fit their plots. Temple and defence recommendations are advisory. The civic catalogue includes daylight building previews and thumbnails. Alerts and Decisions shows deadlines in full and keeps 32 entries per session. Four narration lines were rewritten and rendered again to avoid ambiguous pronunciation. Windows uses the golden eye for the executable, window and taskbar icon requests.

Full source review 20261231-102648-931 passed format, build, lint, 583 tests, replay, route targets and 262 captures. The default run skipped 21 tests. The separate muted Windows playback check passed and all 316 voice clips decoded. The extracted package 20261231-102951-439 matched all 262 images and replayed 12,197 residents. The larger population fixtures now provide enough homes without starting overcrowded.

Human checks remain open. The running title bar showed the golden eye. Check the Windows taskbar, pinned shortcut and window switcher on a clean machine. No public release or human acceptance recorded.

## 2026-12-31 | Eight-chapter First Settlement

New Game > First Settlement now runs 30 steps in a funded town. Time starts after six actions. The player picks a resident and school site. Both family visits wait for the matching occupied property. The first statement arrives at midnight. Keep playing continues the town. Optional Politics and Skyball visits return to the closing view. Tutorial chapters also offers the older 55-step Extended tour as a separate town. Preserve the existing 11 checkpointed exercises.

Keep tutorial/settlement.rs, tutorial/presentation.rs, tutorial/playtest.rs and voice/600.mp3 through 634.mp3. Render-Voice.py regenerates the new Kokoro lines using those IDs. See Alder-Vale.md and Playtest.md. The design discussion in First-Settlement-Review.md describes the previous route.

Source verification passed in target/reviews/20261231-092715-241 with 570 tests passed, 21 ignored, release replay, 260 captures and route performance. Windows muted playback passed separately. FFmpeg decoded 316 voice files. Review vale_open_roster, vale_open_journal, vale_open_hall, vale_open_canopy, vale_open_school, vale_open_accounts, vale_graduate, vale_open_politics and vale_open_skyball. Human acceptance remains open.

## 2026-12-31 | First Settlement verification

See [review](First-Settlement-Review.md) for the report navigation and scouted-site fixes, five new regression tests and proposed gameplay discussion. Keep tutorial/playtest.rs with this work. Verify.ps1 passed with 563 tests and 21 ignored. Evidence in target/reviews/20261231-080340-315. Owner acceptance remains open.

## 2026-12-31 | Second playtest pass

Resume from the second checklist in sibling fantasysim-items/2026/Requirements/Alder_Vale_Playtest.md and the opening steps of Alder-Vale.md. This revision supersedes the combined replay notes below. Owner acceptance is open. Keep the dedicated comparison tool deferred.

- Review the clinic card and paid wings, cultural overlay and group edit, household roster and resident history. Test clicking through empty canopy air and using Places & map. Check automatic work schedules, interactive Treasury and Goals steps, and both road drawing modes. Bookmarks and the pinned goal are session-only. The narration follow-up restores the eight missing cues and adds six optional report clips. Render-Voice.py uses the existing Kokoro voice. The muted Windows media test exercised Badges, Lower and the hall visit. All 62 main lesson and report MP3s decoded.
- Narration and label follow-up passed scripts/Verify.ps1 with 558 tests, 21 ignored, release replay, capture and route targets. See target/reviews/20261231-075358-344 and target/voice-hardware.log in the game repository.
- Earlier scripts/Verify.ps1 passed formatting, build, strict Clippy, 557 tests (21 ignored), release replay, 251 PNG captures and route targets. Evidence in game target/reviews/20261231-073802-385. Verified the updated goal review and roster in vale_goals_guide.png and vale_visit.png. Mouse graduation ran at three sizes including 3840 by 2054. Owner visual acceptance remains open.
- Preserve the new civic/care.rs and ribbon/residents.rs alongside the earlier new files. No commits or release packaging requested.

## 2026-12-31 | PT01 to PT10 | Combined First Settlement replay

Resume with sibling fantasysim-items/2026/Requirements/Alder_Vale_Playtest.md. Its delivery record distinguishes implemented features from proposals. This block supersedes the earlier review-only plan. Working copies started at game 23747cd and items 76e2c87. No owner verdict yet. Keep the comparison tool deferred.

- See Alder-Vale.md for one walkthrough covering inspection, Treasury, neighborhoods, families, cargo, goals, civic buildings, neighboring towns, exploration and Skyball. After graduation use Council > Neighborhood life > Find arena. Directory focus shows the score. Selecting Inspect again restores parcel controls.
- Main additions live in sim/src/meadow/venues.rs, preview/src/ford/meadow/view/social.rs and preview/src/ford/meadow/ribbon/desks.rs. Include these new files when preserving the working copy.
- Test changes include avoiding a fountain on the court, checking freight at its delivery time and allowing up to seven extra training days for changing academy staffing while still requiring the full 16 bonus. Recheck training cadence when tuning hospital employment.
- scripts/Verify.ps1 passed formatting, build, strict lint, 548 tests (21 ignored), replay, capture and route targets. Local game evidence in target/reviews/20261231-064916-060 contains report.json and 251 PNGs. Manually checked vale_skyball.png at 19:18 with 24 guests and a live 3-3 score after separating venue and zoning panels. Owner replay and 4K review pending.
- Next session should attach the owner's observations to PT IDs with day, time, step and property. Confirm 4K legibility, evening attendance, service balance and delivery interruption. Reopen specific rows as needed. FO-I and the long-run missed-meals issue remain separate.

## 2026-12-30 | FO-I | Verify the Windows candidate and prepare the player review

Source review 20261230-213134-626 passed 536 tests and all six checks. Final package 20261230-213446-611 matched 246 images and the funded metro replay. See FO-review.md for the open beta failure and human sign-off. Items b0afcf1 updates GDD and roadmap. Local walkthrough in target/Fantasy-Observer-Review.html.

## 2026-12-30 | FO-H | Reduce inspection work and expose emergency buying risk

Grouped district summary matches the earlier calculation. Both six-city checks passed after retrying compilation. Five-year beta failed the no-missed-meals gate for local response. Added late_response and full-order cost guidance. All six lantern filter tests passed.

## 2026-12-30 | FO-G | Keep recent town bells readable in the keyboard guide

F1 shows eight dated captions even with audio off. Clear captions between towns and show text toggle states. Fixed reverse tab order. 151 Meadow tests passed with three ignored.

## 2026-12-30 | FO-F | Open a named resident journal directly from the street

Inspect now shows the latest recorded memory at home. The selection test confirms the same named person opens in Journals.

## 2026-12-30 | FO-E | Let academy scholars reveal a possible ruin before paid scouting

The midnight rites test confirms the preview is read-only and points to the same site as immediate paid discovery. Four Breach tests passed.

## 2026-12-30 | FO-D | Offer two additional Free Play landscapes and river bearings

High ridges and low meadows retain the valley river and grade constraints. Landform persists per city. Two terrain tests passed including picking and reload.

## 2026-12-30 | FO-C | Distinguish surface cottages by traditional roof craft

Stepped slate and copper ridges and paired leaf finials follow the existing building origin and rotated roof. All seven architecture checks passed.

## 2026-12-30 | FO-B | Turn inspected frontage into a building choice

Open land now distinguishes road access and river crossings. Shortcuts select tools without spending funds. The frontage regression passed.

## 2026-12-30 | FO-A | Audit the opening and set player-facing acceptance checks

Reviewed six desktop captures and reran all 18 tutorial tests. See docs/observer/FO-review.md. Items main dc185d2 supplies current design guidance.

## 2026-12-30 | Housing relief 7 | Record housing relief outcomes and player guidance

Verify.ps1 passed with 528 tests, replay, capture and route targets. Additional Hearth regression and simulation lint passed. Eight-year trials reduced outdoor exposure to 58 and 65 person-days with mixed recovery. Design and technical documentation committed in items dc185d2.

## 2026-12-30 | Housing relief 6 | Measure shelter use and verify religious relief

Four focused tests passed including a real temple distribution. Four years with rent aid passed annual reload checks and 75 dashboard measures. The six-city harness now records camp leases, hosted nights, relief gifts and rent snapshots.

## 2026-12-30 | Housing relief 5 | Price housing shortages and prioritize scarce homes and rent aid

All nine residential tests passed after limiting extra rent pressure to waiting families beyond connected construction. Zoning takes precedence over consecutive nights outside. Equal reserves favor eviction risk and rotating ties.

## 2026-12-30 | Housing relief 4 | Prioritize emergency departures after a week outside

Tested six and seven nights, arrears and the existing sixty-day exception. Keep route and migration controls.

## 2026-12-30 | Housing relief 3 | Extend weekly household and Hearth charity to displaced families

Respect relief settings, religious access and the existing weekly Hearth budget. Gifts settle bills before adding to reserves. Focused tests passed.

## 2026-12-30 | Housing relief 2 | Lease temporary camp beds under sustained pressure

Two six-bed leases expire after thirty days. Both housing relief tests passed including the treasury boundary.

## 2026-12-30 | Housing relief 1 | Let established households shelter whole displaced families

Solvent households with spare beds can pay one crown per guest per night for up to 14 nights of overflow lodging. Guests stay in the permanent housing queue. Tested capacity, duration, accounting and reload.

## 2026-12-30 | Integration 4 | Record integration tradeoffs in two eight-year regional trials

Desktop verification 20261230-204715-731 passed 525 tests, replay, capture and route targets. Both eight-year trials passed reload comparisons. All 68 measures rendered. Fewer disaster arrivals and more local returns came with increased unsheltered exposure. See Civilization.md.

## 2026-12-30 | Integration 3 | Preserve household recovery histories through family succession

Families keep up to four resettlement episodes across local and intercity moves. Independent children copy completed history, and a child succeeding a parent advances the generation. Succession, branching, first lease and extended housing checks passed. Updated player guide and sibling design records in fantasysim-items 32daeba.

## 2026-12-30 | Integration 2 | Follow recovery through day 90 and model persistent local grievances

Record job coverage after priority, stable households and interrupted recoveries. A month waiting or two weeks without a job after resettlement can fuel protest pressure. Count sustained hardship regardless of birthplace. Focused reception and stability tests passed.

## 2026-12-30 | Integration 1 | Evaluate shelter and job capacity before disaster journeys

Prefer connected construction and affordable housing permits to temporary beds. Hiring towns require work before accepting an early arrival. After 60 days the job condition relaxes while shelter is still required. The reception check passed.

## 2026-12-30 | Refuge 6 | Record replicated six-city preparedness trials and desktop checks

Verification 20261230-203734-930 passed all 522 tests, replay, capture and route targets. Four eight-year runs completed. Paired policies reduced spending and food shortages while disaster arrivals held steady. All 59 metrics rendered across the two final dashboards. See Civilization.md.

## 2026-12-30 | Refuge 5 | Draw occupied tents and cabins and document preparedness choices

Roadside tents and cabins show temporary lodging without consuming land. The rendering test passed. Updated Alder-Vale.md and the requirements, design and technical references in fantasysim-items b0c699f.

## 2026-12-30 | Refuge 4 | Prioritize rehoused families for local jobs and count migration outcomes

Displaced households join hardship priority for one available job during 30 daily reviews after resettlement. Count bill balances at displaced addresses and track emergency housing, work and disaster arrivals. The return-to-work and restored flood accounting tests passed.

## 2026-12-30 | Refuge 3 | Mobilize local fire stations and maintain flood levees

Staffed connected fire stations contain local lightning without duplicate automatic dispatch. Optional levees cost 48 crowns for 360 days. The emergency panel controls renewals and lodging policy. All three refuge tests passed including fire prevention, flood protection and paid coverage after cancellation.

## 2026-12-30 | Refuge 2 | Stock emergency grain and ration real supplies

Store surplus protects local farm stocks and pending cart pickups. Disaster relief draws on finite stored meals for hungry homes and reduces costs for camps and unsheltered families. Staffed granaries double capacity. The grain conservation and shelter tests passed.

## 2026-12-30 | Refuge 1 | Shelter displaced families and preserve bills through rehousing

Fund up to 12 camp beds at one crown per person daily. After a week a 60-day six-bed cabin lease costs 90 crowns. Sheltered disaster families allow up to 30 days for local recovery. Unsheltered costs affect savings and capped debt. The camp, debt, lease, reload and return test passed.

## 2026-12-30 | Disasters 7 | Record eight-year disaster outcomes and recovery balance risks

Verification 20261230-201342-570 passed all 518 tests, replay, graphics and route targets. The final eight-year stress trial cleared 93 sites with 3 remaining. All 50 dashboard metrics rendered for each year. Follow up on migration and low employment. See Civilization.md.

## 2026-12-30 | Disasters 6 | Stagger destructive hazard forecasts across connected towns

The first trial exposed synchronized year-end lightning across identical maps. The new schedule uses seed and persistent membership offsets for fires, quakes and long droughts. The unchanged frontier_region and six disaster tests passed. Updated the player guide and sibling requirements in fantasysim-items 0fbad3d.

## 2026-12-30 | Disasters 5 | Show ruins and freight barricades with repair costs in city reports

Inspect damaged sites for remaining work. Added rubble, barricades, stalled repair notices and annual spending, clearance and backlog metrics. Unlimited funds incur no payments. Desktop build and lint passed and the first two years rendered across all 50 measures.

## 2026-12-30 | Disasters 4 | Fund disaster recovery across realms and verify displaced family journeys

Mutual aid accounts for reconstruction expenses and persistent missed meals when a financing gap exists. A grant resumed stalled work. A displaced family traveled to another map with its savings intact through reload. All six disaster tests passed.

## 2026-12-30 | Disasters 3 | Add prolonged drought and detect famine from missed meals

Drought cuts exposed farm yields for 30 or 60 days. Response and irrigation mitigate losses. Famine requires seven consecutive daily reviews with at least one in four residents missing meals. All four disaster tests passed.

## 2026-12-30 | Disasters 2 | Add lightning fires and earthquake damage above and below ground

Contiguous fire spread stops at gaps and roads. Earthquakes can collapse mine properties even if crews protect the surface. Protected foundations and reserved sites are excluded. Three disaster tests passed including mine reload.

## 2026-12-30 | Disasters 1 | Destroy flood sites and fund staged reconstruction

Physical flood damage takes homes and farms out of service and blocks road freight. A single public crew handles roads, housing and workplaces in order. The severe flood test passed displacement, reload and recovery. Manual starts now explicitly mark the first impact.

## 2026-12-30 | Opportunity 7 | Record two 25-year trials and the cost of emergencies

Desktop verification 20261230-195450-113 passed including 512 tests, replay, graphics and route targets. Both trials passed 25 annual checkpoints. Business reserves declined against Mobility but late accumulation and longer employment shortfalls merit follow-up. See Civilization.md.

## 2026-12-30 | Opportunity 6 | Verify flood exposure and explain household choices

A controlled flood now checks rotated exposure, unpaid bills at zero cash, crew protection and persistence. The targeted test passed. Updated the player guide and synchronized the requirements, design, roadmap and content notes in fantasysim-items feb9a4a.

## 2026-12-30 | Opportunity 5 | Keep district penalties within normal hiring markets

The full suite caught an unintended drop in property ratings with markets off. Gated block scoring, employer siting and the Wealth indicator consistently. The unchanged property upgrade test now passes. Both ongoing trials already use normal hiring markets.

## 2026-12-30 | Opportunity 4 | Track disaster costs and household risk in civilization reports

The annual dashboard and CSVs separate business expenses, immediate family losses, public dispatch fees, resolved floods, outstanding bills, vulnerability and mean town inequality. Checked the previous log and exercised all 47 metrics on the first three years.

## 2026-12-30 | Opportunity 3 | Model unequal starting savings and direct planned jobs toward struggling districts

New households in hiring markets retain cash based on earners and plot size. The Wealth view reports vulnerable homes by road network. Local pressure affects block scores and the choice among viable employer sites. The isolated street test passed through job loss, recovery and renewed hardship.

## 2026-12-30 | Opportunity 2 | Carry emergency expenses through succession and fund first moves from family reserves

Rotate the households exposed between emergencies. Unpaid costs stay on the home account up to 60 crowns, repaid after necessities. First leases protect money owed and allow family support for moving costs. Emergency, succession and first lease tests passed.

## 2026-12-30 | Opportunity 1 | Charge business premises and supply costs before tax and growth

Active market employers pay for space and consumables after payroll. Profit now informs tax, bidding, investment, banking, grants and expansion. The cash cap and profit test passed.

## 2026-12-30 | Mobility 6 | Record the 25-year housing and hardship comparisons

Both 25-year runs passed. Checked 40 dashboard measures over both full histories. Verify passed 508 tests, replay, capture and route targets. The extended relapse test passed separately. Updated design documents in fantasysim-items at 07f3837. See docs/observer/Civilization.md for findings and limits.

## 2026-12-30 | Mobility 5 | Verify a recovered neighborhood can fall back into poverty

Extended the employment test to remove local businesses and close outside sales after a recovery. A new poverty spell and downward tier movement occurred, and the ledger and reload checks passed.

## 2026-12-30 | Mobility 4 | Show poverty and class movements in the civilization dashboard

Five new annual measures track days below the threshold, spells, recoveries, rises and falls. Checked historical logs and 40 chart choices across nine interim years. Updated the player guide.

## 2026-12-30 | Mobility 3 | Price household essentials by family size and expose cottage work to export interruptions

Market households with hiring pay one quarter basket per additional resident. Cottage pay falls to a third when exports close. The isolated street test recorded poverty without jobs, save reload and recovery after reopening and building employers.

## 2026-12-30 | Mobility 2 | Plan first homes for working children on their local road network

Auto homes reviews local demand weekly after displaced families. Require funding, meals, available work and a compatible lot. The funded and unfunded move test passed with family background preserved.

## 2026-12-30 | Mobility 1 | Track sustained poverty, family origins and a path back into work

Track seven-day poverty spells and two weeks of secure reserves. Households in a spell receive priority for new vacancies after incumbents. First leases and succession retain the prior household tier and hardship status. Four wealth tests passed.

## 2026-12-30 | Generations 5 | Record ordinary and hardship trials and verification

Desktop verification passed with 506 tests, replay, capture and route targets met. Both twenty-year trials passed, and 35 dashboard metrics rendered for every year in both reports. See docs/observer/Civilization.md for limits. Design documents and content in fantasysim-items updated at 3557ab5.

## 2026-12-30 | Generations 4 | Measure household hardship during recurring export interruptions

Optional stress fixture mixes ancestries and closes outside trade for one season every fourth year beginning in year two. Track household exposure by resident-days plus first leases, renewal spending and stipends. Verified 35 report measures on interim data.

## 2026-12-30 | Generations 3 | Let employed adult children establish independent households

New local housing can go to an eligible working child after displacement claims. Move one meal, a share of family savings and the existing resident. Retain guests, parentage and address history. The funded and unfunded move regression including save reload passed.

## 2026-12-30 | Generations 2 | Isolate the endurance test stack and trace checkpoint boundaries

Six aid years completed in the original build directory before and after isolating the benchmark on a 16 MiB worker. All seven sampled states matched. Earlier Windows access violations did not reproduce and their cause is unknown.

## 2026-12-30 | Generations 1 | Invest private profits in maintenance and crew training

Two-week renewals require profit, two workers and retained expansion and payroll reserves. Workers share the cost as stipends, equipment is serviced and a buffered shift remains subject to sales and cash. Nine enterprise tests passed.

## 2026-12-30 | Local livelihoods 6 | Record employment gains, late population losses and trial stability

Desktop verification passed including replay and capture. Final workspace suite passed 504 tests. Two completed twenty-year runs matched, one weekly development year passed and all 32 dashboard options rendered across 20 years in a script check. Investigate two earlier Windows trial crashes. Design and content changes in fantasysim-items at f35cfdf. See docs/observer/Civilization.md.

## 2026-12-30 | Local livelihoods 5 | Prioritize new employers when weekly zoning sees unmet job demand

Food-secure towns with more job seekers than openings consider the less common commercial or industrial use first. All normal development checks apply. Strict simulation lint and eight planning tests passed. Updated Alder-Vale.md.

## 2026-12-30 | Local livelihoods 4 | Compare expansions and locally filled orders in civilization reports

Record completed expansions and local household purchases. Reject inconsistent domestic totals. Verified historical fiscal recovery and household prosperity reports.

## 2026-12-30 | Local livelihoods 3 | Give residents priority for jobs and revisit family growth each season

After year one, working homes with room and food get more opportunities while keeping the two-year birth interval. Seasonal recruitment excludes districts with idle workers. Eight population tests passed.

## 2026-12-30 | Local livelihoods 2 | Fill household orders with local crews before importing

Extra staff deliver made-to-order furnishings or shows through a shared daily capacity. Household panels report local spending. Both service order tests passed including closed borders and limited capacity.

## 2026-12-30 | Local livelihoods 1 | Accelerate expansion near job seekers and buffer funded positions

Private firms with spare cash earn faster expansion progress near available labor. Smoothed receipts can support crews with a week of payroll. Eight enterprise tests passed.

## 2026-12-30 | Household prosperity 7 | Record matched household trials and desktop verification

Both twenty-year runs passed. All 30 dashboard options rendered in the script check across 20 years. Verify passed 500 tests, replay and capture with route targets met. One additional recruitment regression passed separately. Design updates in the items repository are at dd95d5f.

## 2026-12-30 | Household prosperity 6 | Explain household rules and test recruitment limits

Updated the player guide. A targeted village regression passed for insufficient meals, no spare room and two requests for one opening.

## 2026-12-30 | Household prosperity 5 | Track household spending, investment and recruitment in the civilization trial

Added six dashboard measures. Read the prior 20-year log and new partial run, and checked all 30 chart options at the first checkpoint. Town event counters are cumulative and regional totals show each year.

## 2026-12-30 | Household prosperity 4 | Recruit adult settlers into food-secure homes near vacancies

Annual recruitment in hiring markets needs a willing household, space, food and an open job. Births have priority and prior deaths limit recruitment. Six population tests passed.

## 2026-12-30 | Household prosperity 3 | Let worker households invest in profitable expansions

Workers can fund half a fitout while protecting household savings. Returns depend on profits and payroll protection. Closure can wipe out the claim. Seven enterprise tests passed.

## 2026-12-30 | Household prosperity 2 | Add discretionary entertainment and furnishings to local orders

Homes with staffed sellers and open trade can spend excess savings on entertainment or furnishings. Protect a reserve of at least 1000 crowns. Book the outside supplier and report purchases and joy. Both service order tests passed.

## 2026-12-30 | Household prosperity 1 | Let households replace unavailable shoppers and resume interrupted deliveries

The market, pantry estimate and food status now account for a shopper in recovery or on duty. Returning baskets remain physical. Five food checks passed including the replacement scenario.

## 2026-12-30 | Fiscal recovery 7 | Record matched twenty-year trials and verification

Game fantasysim-game and design fantasysim-items through 7162e38. Verify 20261230-182048-881 passed with 498 tests, replay, captures and route targets. Checked settings_offscreen and both 24-measure dashboards. Employment improved, food gaps rose and savings accumulated. Neither trial triggered outside aid. See Civilization.md.

## 2026-12-30 | Fiscal recovery 6 | Update the player guide and design references

Documented local spending, assistance limits, risk estimates and alliance priority in Alder-Vale.md and the sibling fantasysim-items requirements, design and technical guides.

## 2026-12-30 | Fiscal recovery 5 | Track annual payroll and revenue alongside private cash and relief

Added daily statement totals and private balances to town and region tables. Exercised all 24 dashboard measures and regenerated an earlier log without the new fields.

## 2026-12-30 | Fiscal recovery 4 | Give eligible alliances twelve weeks of priority

Keep eligible new alliances ahead of challengers for 84 days even through changes of governor. Sanctions and other blockers still apply. Increased the incumbent preference after the initial term. Updated the forecast and passed seven alliance checks.

## 2026-12-30 | Fiscal recovery 3 | Base delegated attacks on fallible scouting at arrival

Estimate danger from route and date at first contact. Allied or experienced forces have narrower errors. A continuing attack resolves against true strength. Passed all 18 muster checks.

## 2026-12-30 | Fiscal recovery 2 | Fund local services from savings and retain profitable expansion progress

Staffed local shops and workshops can take discretionary orders when markets and hiring are active. Protect essentials and rotate capacity. A quiet day reduces expansion progress without erasing it. Market and cash conservation checks passed.

## 2026-12-30 | Fiscal recovery 1 | Use four-week treasury trends to protect elected town reserves

Net cash tracks debt and arrears. Elected towns reduce household distributions during drawdowns, hold dynamic donations, and protect essentials when distressed. Added a trend readout and validation. Seven planning checks passed.

## 2026-12-30 | Regional strategy 7 | Record four six-city strategy trials and final integration results

Game root fantasysim-game and sibling fantasysim-items through ef3d62d. Verify 20261230-175926-745 passed 494 tests, replay, capture and route targets. Checked the offscreen alliance panel, annual reloads, transfer totals and dashboard measures. See Civilization.md for remaining employment, treasury and campaign balance risks.

## 2026-12-30 | Regional strategy 6 | Direct dynamic relief to towns with a financing gap

Require an additional cash shortfall before requesting outside support during dynamic shocks. Covered an exhausted deposit in both solvent and underfunded towns. Workspace tests passed.

## 2026-12-30 | Regional strategy 5 | Protect donors against repeated relief costs during dynamic shocks

The first six-town aid trial ended with 3948 treasury crowns. Dynamic donors now cover a second reserve and monthly losses and release up to one ninetieth of surplus daily. All three aid checks passed, including the new donor threshold regression.

## 2026-12-30 | Regional strategy 4 | Measure grants and patrols in opt-in aid trials and explain player controls

The full-clock harness accepts OBSERVER_CIV_AID=on and checks balanced transfers at every annual reload. Verified the dashboard against two years and all 18 metrics. Strict simulation Clippy and formatting passed. Updated the guide and road cover label.

## 2026-12-30 | Regional strategy 3 | Rank regional allies by mandate and reciprocal council choices

Two picks per council or three for an Envoy. Both parties must select the other from the same weekly snapshot. Show forecasts separately from peace votes. Seven alliance tests passed.

## 2026-12-30 | Regional strategy 2 | Protect essential imports and extend opt-in recovery aid

Elected buyers protect food and tools in distress and prefer a low-reserve producer on equal terms. Weekly relief honors consent, sanctions and donor reserves. Passed 77 connected tests plus the new supplier preference check.

## 2026-12-30 | Regional strategy 1 | Divert outmatched elected campaigns to supplied road patrols

Count only columns at the pass. Allies extend patrol cover and past defeats encourage longer protection. Leave manual assaults and defense pacts intact. All 17 muster tests passed.

## 2026-12-30 | Civilization trial 5 | Record twenty years of six-city results and the growth stress test

See Civilization.md for the 20-year housing run, five-year pre-fix zoning comparison and reproduction steps. Verified all 16 dashboard measures across both samples. Full Verify passed with 488 tests, replay, captures and route checks in 20261230-174028-218. Generated reports stay in target.

## 2026-12-30 | Civilization trial 4 | Reconcile jobs when council grants fund new positions

Replayed year seven from the sixth annual checkpoint and isolated a stale job roster in Map 4 after a firm grant. The new grant regression passed and the corrected simulation cleared years seven and eight with full save validation.

## 2026-12-30 | Civilization trial 3 | Compare weekly zoning with housing assistance alone

OBSERVER_CIV_ZONING=off disables only weekly town development. The original default is on. Compared the initial samples for equality and checked the dashboard across three growth years and 16 measures. Formatting and strict simulation Clippy passed.

## 2026-12-30 | Civilization trial 2 | Generate an offline civilization dashboard and annual CSV tables

Checked the first two complete annual records and exercised all 16 dashboard views. Reporter checks clock continuity, six map IDs, alliance balances and paired deliveries. A partial report needs an explicit flag.

## 2026-12-30 | Civilization trial 1 | Run six linked economies on the full clock with annual reload checks

Added a release endurance test with day-level stress and timing samples, yearly government and pass snapshots, in-memory reloads and rotating active towns. The first year passed all six town checks. Longer run in progress.

## 2026-12-30 | Regional alliances 6 | Publish regional diplomacy guide and verification results

Game 4fd6737 through 53953bb in sim/src/meadow and preview/src/ford/meadow. Items 2b49982 through 8149601 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 486 tests, build, format, lint, replay, graphics and route targets. Six alliance checks and strict lint passed after added shipment and voting checks. See target/reviews/20261230-171434-543.zip and target/settings-review/connected_allies.png. Human review remains open for the 35 and 25 support thresholds. Next compare six-town diplomacy over decades for stable blocs and changing loyalties.

## 2026-12-30 | Regional alliances 5 | Check shared route protection and diplomatic voting thresholds

All six alliance tests and strict preview and sim lint passed. On identical crossings the common watch lost 7 grain compared with 9 after withdrawal. Threats, resentment, reconciliation and sanctions changed council consent as expected.

## 2026-12-30 | Regional alliances 4 | Show regional partners and renewal forecasts for both councils

Rendered a two-way trade run with both elected towns allied from day 14. Reviewed target/settings-review/connected_allies.png. Preview action and settings_offscreen checks passed.

## 2026-12-30 | Regional alliances 3 | Form regional alliances and share early warnings and supply concessions

Five focused checks passed. Three-town checks covered reciprocal ratification, common ally protection, map switching, invalid one-sided state and immediate withdrawal.

## 2026-12-30 | Regional alliances 2 | Require both elected councils to extend a peace treaty

Four focused checks passed. A map switch at expiry renewed peace for 28 days without repeating settlement payments. Manual rule let it lapse on the next review.

## 2026-12-30 | Regional alliances 1 | Remember reciprocal shipments and the cost of broken relations

Three focused checks passed. Completed two-way trade counts for 28 days. Past clashes and customs disputes decay over weeks and influence partner bids.

## 2026-12-30 | Peace accords 7 | Publish the peace guide and release verification results

Game 036fe56 through 8897ef4 in sim/src/meadow and preview/src/ford/meadow. Items 01de198 through 2b49982 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 482 tests, format, build, lint, replay, release graphics and route targets. All 16 focused checks and strict simulation lint passed including the added unequal treaty scenario. See target/reviews/20261230-170338-875.zip and target/settings-review/connected_peace.png. Human review of terms and thresholds remains open. Next explore treaty renewal and lasting peace through mutual trade.

## 2026-12-30 | Peace accords 6 | Validate agreement counters and exercise treaty expiry and payment limits

Sixteen focused checks and strict simulation lint passed. An unequal Watch and Levy pair honored all 28 days, transferred 32 crowns and issued 24 per town in household grants before renewed clashes. The limited cash scenario preserved the reserve and skipped relief during arrears.

## 2026-12-30 | Peace accords 5 | Show negotiations, war weariness and settlement payments on both maps

Preview action test and GPU settings_offscreen passed. Reviewed connected_peace.png after two clashes and the first relief payments.

## 2026-12-30 | Peace accords 4 | Fund four weekly rounds of reparations and civilian recovery

Fourteen muster checks passed, including balanced town ledgers and four payments across a save and map switch with duplicate review protection.

## 2026-12-30 | Peace accords 3 | Contest exposed outposts and preserve inhabited territory

Thirteen focused tests passed including saving a disrupted outpost and restoring its supply after seven days. A garrisoned victor has priority over rival claims during the short truce.

## 2026-12-30 | Peace accords 2 | Negotiate bilateral ceasefires and enforce shared use of passes

Twelve focused tests passed. Dual-map tests covered rejection, reopening, acceptance, timer validation and a month with two clashes followed by an agreement.

## 2026-12-30 | Peace accords 1 | Turn border weariness into household pressure for relief

Eleven muster checks passed. Each side records its own burden and the worst active front influences weekly council ballots without changing turnout.

## 2026-12-30 | Field campaigns 6 | Publish field campaign guide and verification results

Game 7767c3c through 344aab1 in sim/src/meadow and preview/src/ford/meadow. Items 121fefd through 01de198 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 476 tests, build, format, lint, replay, release graphics and route targets. Reran preview tests and lint after Locate troops, and all ten focused simulation tests and lint with the added month scenario. See target/reviews/20261230-165140-723.zip and target/settings-review/connected_muster.png. Wounds are nonfatal and approaches are physical up to the shared pass. Human balance review remains open. Next compare extended war weariness, diplomacy and peace terms across scarce and well supplied settlements.

## 2026-12-30 | Field campaigns 5 | Exercise recurring border conflict across thirty days

Ten focused tests and strict sim lint passed. A provisioned two-town fixture switched maps every five days. Three clashes produced three local wound events, consuming four tools and eight grain in the observed town.

## 2026-12-30 | Field campaigns 4 | Locate marching troops and inspect supply and casualty reports

Checked controls and GPU settings_offscreen. Locate troops centered the local company at 42 percent travel on the connected_muster capture. Final preview strict lint passed.

## 2026-12-30 | Field campaigns 3 | Resolve rival clashes and recover injured residents after a truce

Nine muster checks passed. Updated labor assignments immediately on injury and recovery so both save states restore. Closed trade gates halt departures and allow recall.

## 2026-12-30 | Field campaigns 2 | March companies along market roads and render returning troops

Preview builds. Seven muster checks passed including mid-road map switch, simultaneous arrivals and replay through battle.

## 2026-12-30 | Field campaigns 1 | Train levies and charge tools and grain to field operations

Seven muster checks passed including protected civilian supplies and two weekly training reviews.

## 2026-12-30 | Frontier defense 6 | Publish frontier defense guide and verification results

Game f924c0e through d055358 in sim/src/meadow and preview/src/ford/meadow. Items 4a68d03 through 121fefd in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 471 tests, format, build, lint, replay, graphics and route targets. Two extra regressions passed in the six focused checks with strict simulation lint. See target/reviews/20261230-163822-270.zip and target/settings-review/connected_muster.png. Human balance review remains open. Next evaluate logistics, readiness and campaign costs across several passes.

## 2026-12-30 | Frontier defense 5 | Verify campaign replay and scarce forces across three towns

All six muster tests and strict simulation lint passed. The extra two regressions compare campaign outcomes after a map switch, reject an invalid protection timer and check allocation under sanctions.

## 2026-12-30 | Frontier defense 4 | Show muster budgets, pass control and campaign progress

Preview action test and GPU settings_offscreen passed. Reviewed target/settings-review/connected_muster.png with two allied towns in a live campaign.

## 2026-12-30 | Frontier defense 3 | March on strongholds and secure cleared passes

Four muster tests passed including failed solo assault, recovery and combined victory. Cleared routes skip premiums and escorts for fourteen days.

## 2026-12-30 | Frontier defense 2 | Resolve contested trade passes and mutual defense

Two muster tests passed including switching towns during a dispute. Added a regression for persistent settlement of competing claims for the next run.

## 2026-12-30 | Frontier defense 1 | Fund weekly volunteer militia

Weekly muster test passed including reserve floor, save restore and stand down. Home watch supports wilderness patrols.

## 2026-12-30 | Route security 6 | Publish route security guide and verification results

Game 5c79a2c through b81b146 in sim/src/meadow and preview/src/ford/meadow. Items d4b7426 through 4a68d03 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 466 tests, format, build, lint, replay, graphics and route targets. The additional two-way claim test passed with all six focused checks and strict lint. See target/reviews/20261230-162527-405.zip and target/settings-review/connected_security.png. Camps are between maps. Player review remains open for danger thresholds and first-processed claim priority. Next compare insurance pool sustainability across multiple corridors.

## 2026-12-30 | Route security 5 | Reconcile simultaneous two-way theft and competing claims

All six focused route checks and strict simulation lint passed. Grain and tools shared one camp and drew no more than ten crowns combined. The test switches towns after the claims, checks both deliveries and verifies camp decay.

## 2026-12-30 | Route security 4 | Expose route security and insurance in Frontiers

Focused controls and GPU tests passed. Inspected target/settings-review/connected_security.png showing the Mist Wolves raid, cargo remaining, treasury insurance payment, bid history and patrol status.

## 2026-12-30 | Route security 3 | Coordinate bilateral patrols and award competing freight guard bids

Five tests passed covering theft, limited insurance, weaker and stronger routes, bilateral contributions, sanctions and peaceful buyers. Protected dispatches skip insurance premiums.

## 2026-12-30 | Route security 2 | Insure physical imports from a shared premium fund

Two security tests passed. Premiums are buyer treasury expenses with a 50 crown floor. A partial claim survived reload and the pool rejected excess claims.

## 2026-12-30 | Route security 1 | Persist faction camps and resolve highway raids at the crossing

A physical corridor shares pressure across both directions when both towns enable threats. The raid test reloads before and after the crossing and checks one theft, exact delivery and original payment.

## 2026-12-30 | Road wardens 5 | Publish bounty guide and integrated verification

Game 7acbb3e through 5ef4d44 in sim/src/meadow and preview/src/ford/meadow. Items 3aadffa through d4b7426 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 461 tests, format, build, lint, replay, graphics and route targets. See target/reviews/20261230-161153-312.zip and target/settings-review/vale_bounty.png. Rechecked preview lint and all 176 preview tests after adjusting hunter placement. Human acceptance remains open for expedition spending and townwide road cover. Next stress simultaneous freight and guild budgets.

## 2026-12-30 | Road wardens 4 | Display bounty work, traveling wardens and guarded carts

Frontiers presents funding, wages, assignments, road cover and visitor locations. Focused controls and GPU checks passed. Inspected target/settings-review/vale_bounty.png after moving both hunters outside the cave entrance.

## 2026-12-30 | Road wardens 3 | Regrow unattended dens and let visitors take return freight

Active threats expose physical departures to 90 to 180 ticks of delay. Patrol clearance or a paid warden avoids the wait. Replay tests cover a return hire, a malformed rider reservation and clearing the delay.

## 2026-12-30 | Road wardens 2 | Hire traveling wardens for Connected Realms freight

Physical freight retains its escort across blocked roads, map switches and save round trips. Local funding reserves three crowns at dispatch. Both warden tests passed.

## 2026-12-30 | Road wardens 1 | Pay repeat surveys and hunts along previously explored trails

Opt-in bounties spend four crowns through associations and pay two volunteers once on return. The extended check reached seven sites, ten surveys and nine hunts with blocked trail recovery and reload equality.

## 2026-12-30 | Guild board 5 | Publish contract guide and compare annual rescue outcomes

Game 2c48295 through 00ccca3 in sim/src/meadow and preview/src/ford/meadow. Items 256a781 through 3aadffa in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 459 tests, format, build, lint, replay, graphics and route targets. See target/reviews/20261230-160035-896.zip and target/settings-review/vale_cave.png. PLAN records ten extended annual comparisons. Human acceptance remains open for rescue policy, rare benefits and the pacing of job selection. Next evaluate recurring trade route work after scouting fills local sites.

## 2026-12-30 | Guild board 4 | Show cave forks, sponsor pay, couriers and rescue controls

Resolved the conflicting Job type name. The partial armory lock and rescue now agree on depth two. Focused UI and offscreen GPU checks passed. Inspected target/settings-review/vale_cave.png.

## 2026-12-30 | Guild board 3 | Choose rescue priorities and close risky commissions after evacuation

Twelve focused tests including the ten annual trials passed. Default policy completed 58 of 68 commissions and recovered 15 casualties. Recall ends work on evacuation, Retry permits a second attempt.

## 2026-12-30 | Guild board 2 | Generate cave forks and carry rare equipment home

Ten focused tests passed. The seed and site define two or three routes. The armory exposes explorers to extra danger and awards a permanent role bonus on return.

## 2026-12-30 | Guild board 1 | Let merchants and artisans bid for patrols, escorts and relic hunts

Ten focused checks passed. A developed town supports both sponsors and rejects altered commissions. Patrols reduce local pressure and support nearby expeditions for fourteen days. Couriers slow the return trip.

## 2026-12-30 | Underways 6 | Publish career and rescue guide with annual comparison

Game 11af3a0 through 2659b53 in sim/src/meadow and preview/src/ford/meadow. Items bba0821 through 256a781 in 2026/Requirements and docs/observer/CONTENT.md. Verify.ps1 passed 457 tests, format, build, lint, replay, graphics and route targets. Evidence in target/reviews/20261230-153936-694.zip and target/settings-review/vale_cave.png. See PLAN for the ten additional annual trials. Human review remains open for linear cave exploration, rescue difficulty and funding competition. Next compare rival groups in larger towns.

## 2026-12-30 | Underways 5 | Reveal cave rooms and display rescue parties and equipment

Frontiers displays mapped chambers, party location, missing volunteers and gear. Wildlife travels on clear ground. Checked focused UI and settings_offscreen, including target/settings-review/vale_cave.png.

## 2026-12-30 | Underways 4 | Exercise blocked rescues and compare dues against grants

Ten focused tests passed with ignored annual runs included. Ten 365-day trials delivered 62 relics and 15 rescues. Dues alone on seed 97 delivered 3 versus 7 with grants, ending at 5 versus 140 crowns.

## 2026-12-30 | Underways 3 | Move displaced monsters between dens and compare annual guild outcomes

Eight focused checks and one ignored annual comparison passed. Seeds 46 through 48 completed 42 contracts across six 365-day runs with nine rescues. Migrants seek a matching den for up to 24 moves.

## 2026-12-30 | Underways 2 | Explore three cave chambers and retrieve stranded volunteers

Guild parties chart the shaft, gallery and vault. Rescuers retrace mapped chambers and carry the casualty back before another relic attempt. Seven focused tests passed including save continuity underground and after injury.

## 2026-12-30 | Underways 1 | Train returning volunteers and equip them from earnings

Six wilderness tests passed. Two returns fund permanent role equipment and four grant mastery. Purse validation includes the purchase.

## 2026-12-30 | Wilderness 5 | Publish frontier guide and integrated verification

Game e1bdbed through e9b7f3b and items 8b10982 through bba0821. Verify.ps1 passed 453 tests, format, build, lint, replay, graphics and route targets. See target/reviews/20261230-152805-239.zip and separate settings_offscreen capture target/settings-review/vale_guild.png. Surface sites and independent adventurers only. One outstanding contract and fixed rewards are tuning choices. Human acceptance remains open. Next test blocked trails, repeated expeditions and competing uses of guild funds.

## 2026-12-30 | Wilderness 4 | Show frontier contracts, adventurers and cave encounters

C > Frontiers gains Contracts and Volunteers. Focused UI and GPU tests passed. Inspected target/settings-review/vale_guild.png showing two drakes and a warden and scout on approach.

## 2026-12-30 | Wilderness 3 | Grow wilderness packs and mobilize escorts after casualties

Optional threats grow to four beasts even without a company. Linked watch houses and wardens help expeditions. Five wilderness tests passed including a hostile rescue replay from an injury.

## 2026-12-30 | Wilderness 2 | Recruit specialist pairs and settle bounties on return

Independent volunteers choose roles, recover from injuries and earn purse and renown once on return. Four focused wilderness tests passed including save continuity.

## 2026-12-30 | Wilderness 1 | Post funded guild contracts on connected frontier roads

Three frontier tests passed, including single funding, eligibility and save replay. Opt-in weekly scouting uses association funds and preserves player undo.

## 2026-12-30 | Civic associations 5 | Publish the festival guide and integrated review

Game bd85208 through 4ca03a1 and items a746e0f through 8b10982. START-HERE, Alder-Vale, PLAN and Road-to-1 updated. Verify.ps1 passed 450 tests, format, build, lint, replay, graphics and route targets. See target/reviews/20261230-151523-300.zip and separate settings_offscreen capture target/settings-review/vale_associations.png. Funding limits and festival thresholds are tuning choices. Player acceptance remains open. Next measure grant concentration in mixed towns.

## 2026-12-30 | Civic associations 4 | Show funding decisions and dress active festival sites

Community controls and settings_offscreen tests passed. Verified day 31 merchant fair, grants and attendance in vale_associations.png.

## 2026-12-30 | Civic associations 3 | Celebrate living traditions and support households through Hearth relief

A 90-day test covers festival progression, joy, charity and replay. Shared established traditions improve affinity and weekly pact trust.

## 2026-12-30 | Civic associations 2 | Apply private sponsorship to civic construction

Kitchen sponsorship test passed for quoted costs, failed placement, save and undo. Player still controls service siting.

## 2026-12-30 | Civic associations 1 | Track civic influence and fund competing associations

Weekly contribution, protected reserve, save replay and invalid account checks passed. Both revenue policies default off.

## 2026-12-30 | Political life 5 | Document council decisions and integrated verification

Game afd6cd9 through e476c87 and items 65db260 through a746e0f. Player guide, PLAN, START-HERE and Road-to-1 reflect the new rules. Verify.ps1 passed 446 standard tests, format, build, lint, replay, capture and route targets. Review target/reviews/20261230-145548-206.zip and settings_offscreen output target/settings-review/connected_cabinet.png. Voting thresholds, personality effects and treaty terms are tuning choices. Independent observation remains open. Next measure exclusion, coalition stability and household outcomes over longer runs.

## 2026-12-30 | Political life 4 | Show governors, faction surveys and diplomatic records in the Atlas

Menu journey and GPU review passed. Inspected six rows on Government and five counterparties on Council and relations at 1280 by 720.

## 2026-12-30 | Political life 3 | Negotiate aid limits and remember alliances and sanctions

Verified alliance formation, customs rupture, recovery and reload. A separate trade test confirms the alliance discount, rejected new business and completion of prior cargo.

## 2026-12-30 | Political life 2 | Connect faction support to worship and local traditions

Household survey test passed for hardship, competing customs and library exchange. Ancestry informs diplomatic affinity and attendance determines civic preferences.

## 2026-12-30 | Political life 1 | Elect resident governors and hold early confidence votes

43 connected tests passed. Governors use resident passports, ambitions and temperaments. Weekly review handles vacancies and two successive weeks of opposition.

## 2026-12-30 | Civic life 4 | Publish government guide and record integrated results

Game c0fc889 through 756ef62 and items 27b6544 through 65db260. Updated Alder-Vale, START-HERE, PLAN and Road-to-1. Verify.ps1 passed 442 tests, format, build, lint, release replay, capture and route targets. Evidence in target/reviews/20261230-144059-407.zip and separate settings_offscreen output target/settings-review/connected_government.png. Election timing, grants and pact rules are initial tuning choices. Human review and long-run balance remain open. Next measure recurring partner exclusion and fiscal effects.

## 2026-12-30 | Civic life 3 | Expose council records and validate ballots and pacts

Atlas menu journey and offscreen settings review passed. Government shows delegation, elections, partner eligibility and local decisions. Reject contradictory election data and one-sided pacts.

## 2026-12-30 | Civic life 2 | Negotiate reciprocal relief pacts on shared weeks

Three-town replay across a member switch matched histories and cash. Reserve cap and closed customs tests passed.

## 2026-12-30 | Civic life 1 | Elect household mandates and fund weekly local grants

Ballot, budget and frontier government tests passed. Government is disabled until the player delegates.

## 2026-12-30 | Audit 2 | Cross-check fourteen design chapters and CR01-08

See Road-to-1.md for working paths, acceptance checks and remaining release risks. Historical implementation snapshots retained.

## 2026-12-30 | Business districts 5 | Document business districts and record the release review

Game aefe164 through 68c4b76, items 27b6544 unchanged. Updated Alder-Vale, START-HERE and PLAN. Verify.ps1 passed format, build, strict lint, 439 tests, replay and capture with route targets met. See target/reviews/20261230-135522-593.zip and separate settings_offscreen test captures in target/settings-review/vale_trades_*.png. The six-tile radius, 20 crown discount and day 14 takeover are tuning choices. Human review pending. Next check long-run co-op survival across connected towns.

## 2026-12-30 | Business districts 4 | Preserve built floors and chimneys through closure and reuse

Retain the physical shell separately from funded jobs. Verified the same street through closure and reopening with the offscreen graphics test.

## 2026-12-30 | Business districts 3 | Render growing shops and workshops within plot boundaries

Geometry test passed after trimming the eaves on shallow lots. Offscreen views show growth, closure and cooperative reuse.

## 2026-12-30 | Business districts 2 | Reward nearby merchants and workshop clusters

Six simulation tests passed. Nearby profitable peers reduce fitting costs. Enterprises reports wear, districts and reuse.

## 2026-12-30 | Business districts 1 | Track wear and let cooperatives reuse failed premises

Five enterprise tests passed including a 14-day local takeover and save round trip. Ordinary refinancing still takes priority.

## 2026-12-31 | RC3 playtest | Owner feedback and next session

Read sibling fantasysim-items/2026/Requirements/Alder_Vale_Playtest.md for PT01–PT10, status, decisions and the session log. Keep implementation evidence here in fantasysim-game/docs/observer/TASKS.md and update the corresponding items row. Review documented only. No game implementation or new tests. FO-I acceptance and the five-year missed-meals issue remain open.

Historical plan superseded by the combined PT01-PT10 replay above. Defer a dedicated comparison tool. Venue ownership, naming rules and tuning remain open.

## 2026-12-30 | Neighborhood evolution 4 | Report repairs and enforce property boundaries

437 standard tests passed. Fixed rear posts and hedge overhangs, checked the exact footprint for a one by two home through both grades, vacancy and scaffolding, and documented surface presentation and repair costs.

## 2026-12-30 | Neighborhood evolution 3 | Landscape upgraded frontages and stage autonomous refits

Five offscreen scenes cover the same camera through growth and a separate controlled hardship case. Verified new planting, lamps, dressed paving, boarded homes, scaffolds and preserved hillside terraces.

## 2026-12-30 | Neighborhood evolution 2 | Show upgraded homes, balconies and boarded windows

Five architecture tests passed. Detailed and distant surface models respect grades and deterioration while retaining the original standard cottages.

## 2026-12-30 | Neighborhood evolution 1 | Track deterioration, repairs and redevelopment of vacant homes

Verified rent-aid recovery, vacancy, renovation and reopening. Serializing each stage preserved the housing and finance ledgers.

## 2026-12-30 | Property development 5 | Run a connected year and document development policies

435 standard tests passed. Four focused release trials covered mortgages, local rentals, upgrades and a 360-day three-town run with monthly reloads. 21 financed purchases, three investments, three resales, 38 upgrades, 842 crowns in local rent and six arrivals. All purchases used credit in this scenario. Check long-term rental availability across larger and more diverse towns before tuning.

## 2026-12-30 | Property development 4 | Show financing, investment and resale controls in Treasury

Rendered the Real estate view at 1280 by 720 and checked a selected homeowner with an upgraded unit, occupied rental and net resale offer.

## 2026-12-30 | Property development 3 | Evolve neighborhoods and expand owner-occupied homes

Three focused checks passed, including two owner-funded upgrades, increased room, improved block score, a reload and cleanup after demolition.

## 2026-12-30 | Property development 2 | Match rental investors and transfer resale proceeds

Two focused tests passed including rental income, local tenant buyout, municipal lease exclusion and voluntary sales.

## 2026-12-30 | Property development 1 | Finance owner occupation and settle distressed sales

Verified mortgage equity, a mid-loan save, full payoff and a seven-payment default with balanced cash.

## 2026-12-30 | Housing markets 5 | Verify housing outcomes under growth and hardship

All 432 standard tests and seven focused release tests passed. Across three towns and 360 days the trial recorded 18 purchases, 6453 crowns of private rent, three arrivals, no evictions and 12 monthly reloads. A jobless street with 11 households and no savings saw all 11 displaced without aid and none with 451 crowns of aid. Preserved the original wealth panel row count for towns without housing accounts. Updated player and technical guides.

## 2026-12-30 | Housing markets 4 | Expose private housing controls and household accounts in Treasury

Inspected the rendered 1280 by 720 Home market panel with rent aid enabled and a selected owner. Ground leases retain their existing entry.

## 2026-12-30 | Housing markets 3 | Count home equity in social mobility and compare living costs

Five housing checks passed, including a move to cheaper lodging between equally prosperous towns. Cash poverty stays distinct from asset wealth.

## 2026-12-30 | Housing markets 2 | Rehouse displaced renters through existing family queues

Three tests passed, including removal after seven unpaid settlements, reload while homeless and rehousing after turnover.

## 2026-12-30 | Housing markets 1 | Price private rentals and settle purchases and rent support

Purchase and subsidy tests passed with reconciled accounts. Municipal leases remain separate and deeds survive saves.

## 2026-12-30 | Dynamic economy 5 | Limit repeated shortage shocks and exercise a year of migration

In three connected villages over 360 days, limiting repeat shocks cut severe input shortage town-days from 209 to 56. Other severe town-days included 14 drought, 22 hard frost, 21 storm and 84 weak orders. Three arrivals, 4080 crowns in balanced grants, peak Gini 31, 12 monthly reloads. Four focused release tests and 426 workspace tests passed. Retried the final suite with 24 codegen units for observer-sim after a compiler access violation. Updated player and technical guides.

## 2026-12-30 | Dynamic economy 4 | Show dynamic events and household inequality in the Atlas

Four standard Atlas tests and offscreen rendering passed. Inspected six-town view with weather, cause, opportunity, poverty, Gini and migration totals.

## 2026-12-30 | Dynamic economy 3 | Route volunteer migration toward better local prospects

Three focused checks passed. Equal towns retained residents. A volunteer chose the more prosperous map and arrived after a checkpoint switch.

## 2026-12-30 | Dynamic economy 2 | Measure wealth gaps and prioritize persistent household poverty

Verified empty, equal and unequal cash distributions. Dynamic crisis aid considers three days of poverty and pays longest hardship first.

## 2026-12-30 | Dynamic economy 1 | Tie harvest failures and industrial slumps to local conditions

Added optional weather exposure, funded farm protection, workshop input tracking and recovery. The focused 720-day event test passed.

## 2026-12-30 | Regional crises 5 | Refresh jobs after cart payments and test two full crisis cycles

Three delegated villages ran 360 days with 12 monthly save and switch checks. Scores ranged from 36 to 100. Grants totaled 4848 crowns and balanced daily across the realm. Covered 42 town-days of failed harvests and 84 of crashed demand. Fixed a day 210 reload mismatch from newly affordable jobs after regional payment. All six focused release tests and 423 standard workspace tests passed. Updated player and technical guides.

## 2026-12-30 | Regional crises 4 | Show prosperity and local policy in the World Atlas

All four standard Atlas tests and the offscreen graphics test passed. Inspected the six-town panel at 1280 by 720.

## 2026-12-30 | Regional crises 3 | Fund regional relief from healthy towns

Four focused release tests passed, including aid conservation and protected donor reserves.

## 2026-12-30 | Regional crises 2 | Suspend loss-making firms and measure prosperity

During the workshop demand test two private businesses suspended operations and reopened in recovery after a reload. Added food, formal employment, operating business and household payment measures.

## 2026-12-30 | Regional crises 1 | Model failed harvests, depleted deposits and price shocks

Optional live town cycles constrain physical harvests, market supply and orders. Extraction consumes a site allowance. Release tests cover harvest recovery across save and reload, and deposit exhaustion.

## 2026-12-30 | Supply resilience 4 | Verify alternate suppliers and document delegated trade

418 regular tests, lint, replay, release graphics, six-town and ten-year checks passed. In a separate three-town year, the backup dispatched 61 tools during a sixty-day closure. No new deals used the closed supplier. See PLAN.md for test details.

## 2026-12-30 | Supply resilience 3 | Add town supply controls and show reserve shortfalls

Manual, Reserves and Delegate are available per loaded town in World Atlas. Trade shows negotiated terms, moving cargo and delayed loads. All four regular Atlas tests passed.

## 2026-12-30 | Supply resilience 2 | Negotiate single shipments and recover from interrupted routes

Participating buyers compare surplus, routes, prices and funds after existing orders. A blocked shipment survived handoff while a second supplier delivered. Reopening customs completed the original trip without another debit.

## 2026-12-30 | Supply resilience 1 | Protect export reserves and detect interrupted supply

Per-town stock reviews distinguish moving and stranded consignments. Reserve checks protect local needs before loading. Release tests passed for tool reserves, stalled loads and policy persistence.

## 2026-12-30 | Adaptive commerce 4 | Exercise all cargo routes and document replenishment

414 regular tests passed along with strict lint, replay, release graphics, the six-city simulation and a decade of trade. Expanded coverage for all three materials and all seven menu choices. See PLAN.md for results and forecast assumptions.

## 2026-12-30 | Adaptive commerce 3 | Expose inventory targets and prioritize uncovered demand

All seven cargo types use separate inbound totals, inventory diagnostics and shortage priority. Concurrent material and wares contracts survived handoff and delivery. All 15 regular connected trade tests and strict lint passed.

## 2026-12-30 | Adaptive commerce 2 | Ship raw materials, coats and wares through connected markets

Added separate contracts and physical inventory for stone, ore, resin, coats and wares. Receiving markets feed local workshops and retailers. Atlas and release cargo tests passed including old key decoding, settlement, inventory transfer and save round trips.

## 2026-12-30 | Adaptive commerce 1 | Forecast tool demand and limit production and dispatch

Optional Auto tools protects seller use and covers buyer needs through the next shipment. The decade with monthly handoffs ended with 1 and 22 tools versus 992 and 995 under fixed orders. Both partners shipped every year.

## 2026-12-30 | Regional industry 4 | Verify component production and ten years of reciprocal trade

409 regular tests, lint, replay, graphics and release checks passed. The decade trial delivered 5150 grain and 4585 tools with monthly reloads. The isolated six-city Markets and Crews run measured 22.61 ms p95 frame time at 12x. See PLAN.md for trial scope and tool saturation.

## 2026-12-30 | Regional industry 3 | Reuse funded staffing counts and preserve stable job order

Six towns over 2160 ticks took a median 11.965 seconds versus 14.860 previously. All six runs agreed on population, treasury, spare tools and sector sales. Town state survived reloads.

## 2026-12-30 | Regional industry 2 | Provision workshop shifts from grain and crafted components

Workshop towns with Markets feed reachable shifts from surplus grain and turn local components into extra tools. Added diagnostics, reciprocal grain and tool tests, and a three-day six-town benchmark. Forge, planning UI and release trials passed.

## 2026-12-30 | Regional industry 1 | Shift buyer orders toward each connected town focus

The eight-day release trial now distinguishes all three labour markets. Farms sold 256 batches in Agriculture and 112 in Workshops. The order shift conserves total customers.

## 2026-12-30 | Regional markets 5 | Benchmark market towns and document regional trade

Added market-enabled metropolitan, decade and six-city trials. All passed alongside 406 regular tests, replay and graphics checks. Public balances fell 45 percent against the prior Crews trial but continue to grow. See PLAN.md for limitations.

## 2026-12-30 | Regional markets 4 | Compete for local crews with funded wage offers

Realized margins and reserves drive wage premiums. Sales limit extra positions and better offers win scarce extra labour in each district. Four targeted tests passed including payroll and reload.

## 2026-12-30 | Regional markets 3 | Quote regional carts and settle producer receipts

When both partners enable Markets, grain and tools respond to inventory and orders. The dispatch price survives edits and eligible producers share payment at arrival. Contract and replay tests passed.

## 2026-12-30 | Regional markets 2 | Limit export orders and adapt sector prices

Optional Markets clears finite daily orders across staffed producers. Unsold batches earn nothing. Price and save replay tests passed.

## 2026-12-30 | Regional markets 1 | Reuse plot entrances and simplify workplace matching

Large towns share entrance lookups during resident passes. Single-post allocation skips the extra crew capacity map. Repeated six-city benchmarks passed including synchronized clocks and saved-world replay.

## 2026-12-30 | Labor market 5 | Return remaining surplus aid to working households within tax limits

Priority aid remains first. Crew rebates respect town tax shares and operating reserves. All 402 regular tests, graphics, release replay, specialized towns, decade and six-city checks passed. Documented higher public balances and slower 12x frame times in PLAN.md.

## 2026-12-30 | Labor market 4 | Expose vacancies in Town planning and measure the employment change

Menu and metro tests passed. With crews each large map ended at 420 adults without a formal post compared with 985 before. The ongoing decade trial showed faster tax accumulation, reaching 260343 crowns by year two.

## 2026-12-30 | Labor market 3 | Invest retained earnings in two expansion stages and downsize after losses

Firms with expanding payrolls keep operating reserves. An 80-day growth and 16-day contraction test passed with reload parity. All four enterprise checks passed.

## 2026-12-30 | Labor market 2 | Link sector wages and output to staffed crews

Added sector pay, skill premiums, funded jobs, farm yields, market service and workshop production. Three enterprise tests passed including wage reconciliation and contraction after losing exports.

## 2026-12-30 | Labor market 1 | Hire multiple local workers at funded private firms

Optional crew hiring preserves first posts and existing employees and excludes guards, civic staff and children. Roster, toggle, save and bankruptcy checks passed.

## 2026-12-30 | Town planning 4 | Exercise metropolitan growth and compare ten years of surplus aid

All 398 regular tests, release replay, capture, offscreen menus, two planning trials and six-city benchmark passed. Results and limitations are recorded in PLAN.md. Limited formal job capacity is the main open concern.

## 2026-12-30 | Town planning 3 | Specialize settlements and prioritize competing grain shortages

Agriculture and workshops trade off equipment and grain output. Equal-time adaptive orders prioritize relative shortfall. Four policy tests passed including limited stock competition and a tool shortage.

## 2026-12-30 | Town planning 2 | Share operating surpluses and account for food insecurity in migration

Optional daily household transfers protect arrears, debt and 30 days of spending. Hungry families receive priority and households short of food no longer host voluntary migrants. All 19 regular connected-world tests passed.

## 2026-12-30 | Town planning 1 | Scale town growth to local demand and working-age employment

Opt-in weekly zoning prioritizes farm, shop and workshop shortages and pauses residential growth under stress. Added Town planning and adult labour counts. Growth and treasury floor test passed.

## 2026-12-30 | Regional balance 3 | Verify housing recovery and grain demand over ten years

All 394 standard tests, release verification, offscreen menus and the ten-year regional run passed. Both queues cleared before the next daily sample. Recorded trial assumptions and remaining limitations in PLAN.md.

## 2026-12-30 | Regional balance 2 | Balance grain shipments against pantry needs and treasury reserves

Independent buyer and seller switches respect signed terms, inbound grain, arrears and housing funds. Five trade tests passed including shortage caps, low cash and saving committed cargo.

## 2026-12-30 | Regional balance 1 | Fund automatic roadside homes for waiting households

Opt-in daily infill uses normal construction and protects settlements, already zoned land and town reserves. Recovery test passed with an unfunded check, reload and resident identity verification.

## 2026-12-30 | LFX-5 | Exercise a decade of regional trade and population change

Added annual reloads, a one-year regression, menu coverage, player guidance and ten-year results in PLAN.md. Workspace verification, offscreen controls and release trial passed. One family remained in the annual housing queue.

## 2026-12-30 | LFX-4 | Give independent councils rotating leadership and mutual aid pacts

Independent land is protected from town zoning. Councils choose growth, leadership succession and reciprocal aid with the parent town. Simulation and preview frontier tests passed on the serial retry.

## 2026-12-30 | LFX-3 | Grow village territory through funded weekly reviews

Add up to two contiguous blocks with real roads and zoning, local taxes, validated claims and boundary flags. Nine simulation checks passed.

## 2026-12-30 | LFX-2 | Let adults seek work and lodging across consenting maps

Weekly optional moves compare employment, available space and services. Protect household heads and partners and carry passports, savings, kin and training. Volunteer and displaced crossing tests passed.

## 2026-12-30 | LFX-1 | Support multiple village councils and sites per map

Separate sites, treasuries, selection, save migration and boundary checks. Nine focused tests passed including two villages on one map.

## 2026-12-30 | LF-F | Delegate village government and grant fiscal independence

Living Frontiers is in World Atlas for active members. Six phase commits in the game repo. Verified 387 workspace tests, release replay, offscreen council and village, and full graphics review 20261230-092530-426 with route targets met. Current scope is displaced families, one roadside tract per map and fiscal self-rule inside the shared map. Review mixed-age family moves, long supply closures and governor decisions in play. The sibling items repository remains unchanged.

## 2026-12-30 | LF-E | Let households found villages at chartered outposts

A supplied outpost can authorize a paid access street and privately developed homes, farmland, commerce and industry. Tested first occupancy, founder records, protection from abandonment and reload.

## 2026-12-30 | LF-D | Survey the frontier and establish supplied outposts

Survey requires 180 live ticks, road access and residents. Tested mid-survey reload, claim eligibility and one-time charges. Watchposts cost 180 plus two crowns per day.

## 2026-12-30 | LF-C | Preview and claim clear roadside territory

One 15 by 5 surface site per member. View boundary targets the camera. Tested a funded claim, duplicate charge prevention, persistence and release.

## 2026-12-30 | LF-B | Move displaced families between consenting towns on live roads

World Atlas > Living Frontiers enables migration. One family at a time per map. A gate and road to the east exit are required on both sides. Tested closure, switching, arrival, rehousing and identity recovery.

## 2026-12-30 | LF-A | Preserve citizen identity and household savings through rehousing

Passport keys scope a person to the original world and map. Local rehousing carries identity, savings and existing family ties. Tested ID collisions across two towns, relocation and save verification.

## 2026-12-30 | Connected Realms commerce playtest and six-city performance

See [the benchmark and reproduction steps](Connected-Realms-Review.md). Automated commerce, stale switch recovery and opposite-view replay passed. The six-city run used 68,256 residents. Median switches fell from 2,341 to 446.5 ms. Integrated review 20261230-090600-625 passed format, build, lint, tests, replay and capture. Route targets met. Workspace 381 passed. Release executable rebuilt. Next review should measure autosave interruptions in longer sessions with different city layouts and observe a new player setting up a trade.

## 2026-12-30 | CR-E | Hand off connected freight between gated road networks

One load owns both road legs and the timed crossing. Follow a local cart from Trade. Restore a broken road to release the hold. No gates on one side means a timed journey. Verified switch, repair, reload, one settlement and independent tool orders. Integrated review 20261230-083003-994 passed all six checks and met route targets. Workspace 379 passed. Separate offscreen and ten-year trials passed. Review six mature maps for frame and checkpoint cost, and play both road legs before acceptance.

## 2026-12-30 | CR-D | Show partner status and paged receipts in the World Atlas

Trade opens the relevant order from either side. Keyboard list, checkpoint indicators, confirmation warnings and dated history. Tested switching, changing each side and restoring terms. Reviewed 1280x720 Atlas and order captures.

## 2026-12-30 | CR-C | Advance linked economies together and reconcile competing buyers

Shared live ticks run each full city once. Daily staffed workshops make tools and staffed farms use them. Outbound carrying capacity is 100 per seller. Verified equal city snapshots from two viewpoints, contention and recovery, plus a separate 3600-day release trial with annual serialization and switching.

## 2026-12-30 | CR-B | Add bilateral grain and tool orders with shared escrow and history

Choose Trade beside a partner. Buyer sets quantity, ceiling, budget and interval. Seller sets cap, ask and reserve. A funded load keeps its revision through a switch. Verified 70 grain for 210 crowns with future cap 40. Transport fee zero.

## 2026-12-30 | CR-A | Link and switch maps with verified world checkpoints

One local world per profile, six compatible members. Link, switch and export test preserved three independent slots. Core tests cover stale writes and corrupt checkpoint recovery.

## 2026-12-30 | Connected Realms design review

Documentation only. In fantasysim-items, docs/observer/CONTENT.md indexes the eight live documents in 2026/Requirements. The GDD §8.3 and CR01–CR03 record the requested two-map workflow. CR04–CR08, data, technical, simulation, interface, feasibility and roadmap sections propose how to deliver and verify it. In fantasysim-game, docs/observer/PLAN.md records the implementation entry point. No runtime or historical baseline changes for this review.

Check the 70-grain dispatch at 210 crowns followed by a 40-grain cap. The buyer and seller see one agreement. Resolve background autonomy, calendar alignment, member limits and release scope before implementation. Cross-map trading is unimplemented.

## 2026-12-30 | North Road and Copper Road

Use the rebuilt fantasy-observer.exe with a fresh game. See [North Road and Copper Road](../../Alder-Vale.md#north-road-and-copper-road). Pan from the Vale to both capitals and the northern bridge. The continuous terrain extends outside the editable grid. The regional routes are authored, with seeded settlement latitudes. No changes to the items repository.

Haven and Copperdeep reserve outgoing goods at dispatch. A two-day exchange runs on street ticks and both drivers stop while trade is blocked. Cargo and progress survive a reload. The paid Copperdeep order optionally saves its surface path from the market through the trade gate to the eastern exit. Restore a cut in that path to move again. The existing border handoff remains available for towns without a complete road. Costs and settlement times of the paid order are unchanged.

The workspace suite passed 373 tests. Strict workspace Clippy and the separate settings_offscreen test passed. Reviewed target/settings-review/north_freight.png, freight_map.png and copper_exit.png. Tests cover the two lanes and deck height, waiting through another weekly council, reloading in transit, delivery once and repairing the paid route. Four ten-year endurance runs of the intercity exchange passed with 160 quarterly replays and no Vale arrears or missed meals. Each pair exchanged 17,151 tools for 68,604 grain. See target/road-ten.jsonl. The optional paid approach was tested separately. Human play acceptance and lower-end hardware testing remain open.

Two release metro-check runs at 11,376 residents matched the reference at all speeds. Offscreen 1080p frame p95 measured 12.8 to 13.5 ms at normal speed and 25.5 to 29.0 ms at 12x. Paused timings varied from 2.0 to 7.8 ms. See target/road-release-0.json and road-release-1.json.

## 2026-12-30 | Windows app icon

The standalone MSVC release embeds preview/observer.ico in ten sizes from 16 to 256 px, converted from the Windmill Extras icon_256.png. The main window loads resource 101 for its title bar and taskbar. The locked release build passed, all ten frames were present in the executable and the running game returned both icon handles. No changes to the items repository.

## 2026-12-30 | Haven and Copperdeep

Start fresh. See [Crossing the border](../../Alder-Vale.md#crossing-the-border). Both neighbors now save named family members, ages, parental links, family occupations, hunger, weekly output and stores. The councils hire crews and build farms and smithies with tools and money. The grain and tool exchange clears weekly while both borders are open. Vale migration and river events reconcile to the household roster. A follow camera reads the same records and routes used in the visit view. The citywide economy uses family labor and a regional treasury. Plots follow fixed street plans. Cross-border migration adjusts headcounts without transferring a complete personal history. The existing 600-person regional limit remains. No change to the items repository.

The first endurance pass exposed a tool shortage that stopped farm construction. Preserve two tools before routine wear and check that crowded wards grow food again. Regression coverage also checks barter conservation, interrupted supplies, reopening, damaged family data, migration-day reloads and high versus low detail livestock. Run cargo test --workspace --locked (370 passed, four ignored), strict all-target workspace Clippy and the separate settings_offscreen test. The latter exercises both Next member controls without advancing time. See target/settings-review/neighbor_haven.png and neighbor_copperdeep.png. These use a separate dense review town with food warnings in Alder Vale.

Four funded ten-year campaigns completed with 160 quarterly reload and replay checks and no missed meals or arrears in the Vale. Both neighbors reached 600 people by year six, with 12 farms and four smithies in Haven and seven farms and 12 smithies in Copperdeep. Each campaign exchanged 17,194 tools for 68,776 grain. See target/cities-final.jsonl from the endurance example. All four runs converged on very similar economies. More variation across seeds and stronger long-term pressures merit playtesting.

At 11,376 people, windmill sails and pastures dominated animation cost. Skip off-camera meshes and use simpler geometry at distance. The 1080p metro-check matched simulation at all speeds. Median p95 across three isolated runs compared with one same-session baseline was 12.4 vs 34.9 ms at 1x, 25.0 vs 47.3 ms at 12x and 8.2 vs 1.6 ms paused. Investigate paused variability on other hardware. See target/metro-before-dec30.json and target/metro-isolated-1.json through -3.json. Offscreen results exclude presentation. Desktop play acceptance and distribution review remain open.

## 2026-12-29 | F9 reporting

Game base 41115cd and items 7a45710. Items unchanged. The requested public game library and standalone entry point are in preview/src/lib.rs and main.rs. Platform adapters stay outside the game. The report module captures the game before displaying the form, submits asynchronously through fantasyobserver.com, and retains the retry ID on uncertain responses. Insert replaces the old binding, including saved preferences, with Ctrl+L also available during normal Alder Vale play. See Alder-Vale.md.

Verified with cargo build --release --locked -p observer-preview, cargo test --locked -p observer-preview (169 passed), the separate Windows feedback_offscreen test and strict package Clippy. The hidden window test saves target/f9-review.jpg locally. Other ignored GPU tests and full distribution verification remain outside this check. Next verify real submissions and optional account verification against the configured service. Human UX acceptance remains open.

## Civic road frontage

School and clinic previews and placement prefer a connected entrance while retaining the clicked tile. On load and road edits, unstarted disconnected reservations can reorient on their existing footprint without a new charge. Sites without a valid entrance still wait. Verified 183 simulation tests, three civic preview tests, strict Clippy and a local release build. Manual review of the reported town remains open.

## First Settlement road practice

Steps 41 and 42 restore a wide street view and allow pan, orbit, zoom and reset. The optional drag uses real Freehand placement and bills the town. Snap to grid keeps the original 55-step progression. The lesson reuses the Roads and trade introduction to Freehand and the existing gold-line drag narration. The first_settlement_freehand_practice test covers retry, projected markers and billing. settings_offscreen captures both steps.

## Desktop settings and window restoration

See [Settings](../../Alder-Vale.md#settings). The Meadow-v16 profile stores normal window bounds in window.json separately from options.json. Windowed Remember last restores the monitor, DPI-adjusted position, client size and maximized flag. Monitor bounds limit restoration. The six settings pages share Apply and Cancel. The optional autosave has a separate directory.

Background verification includes placement fixtures, menu input and persistence tests, silent mixer checks and two GPU tests. Run `cargo test -p observer-preview offscreen -- --ignored --test-threads=1` for offscreen renders. Native monitor switching, taskbar clearance and listening on physical devices remain manual checks.

## Independent tutorials and optional advisor

Eight directly selectable chapters have 124 narrated steps. Each rebuilds a dedicated practice city from a fixed start, accepted strokes, step and simulation time. Checkpoints live in lessons/1.json through lessons/8.json under the profile. Starting over confirms replacement of that chapter alone. Active towns stay in memory until the player returns or quits. The original continuous First Settlement remains available. Advisor settings, per-topic mute flags and encounter history live in advice.json. See [player controls](../../Alder-Vale.md#tutorial-chapters).

All eight chapters now include revised narration, replay, independent voice controls, progress, a recap and optional mastery. Added Continue learning, versioned checkpoints, owner and clinic comparisons, household and trade stories, road assistance, cart receipts, guard risk and family succession. Stabilized food and staffing for defense and generations. The advisor has 24 topics, three modes, speed-sensitive priorities, acknowledgment and recovery tracking, and a 20-second settling period for move-ins.

Automated mouse walkthroughs covered all eight chapters, reverse order, skip, resume, replay, challenges and preservation of the active town. Verified 342 workspace tests plus the ignored Windows audio check, strict Clippy and formatting. Reviewed release captures in target/reviews/eleven-priorities and sampled one voice line per chapter. Live desktop checks covered road help after three misses, voice controls, Continue learning and advisor resolution. A premature vacancy tip prompted the final settling timer and regression test. Duration estimates and novice difficulty still need first-time player feedback.

## Eight priorities after the GDD v0.2 review

Implemented in fantasysim-game with the live fantasysim-items GDD, requirements and roadmap as references. The sibling repository was left unchanged. See [Alder Vale](../../Alder-Vale.md) for controls. Start fresh under AV11.

- Chapters 4–7. Live age thresholds now depend on ancestry, including mixed families. Journals explain goals. Workers can swap mutually preferred jobs on a connected network. Family records retain a memorial. Existing Ledger projections remain estimates.
- Chapters 2, 8 and 10. Seeded borders contain Haven and Copperdeep. Visit, follow a household, track the Copperdeep leg of a caravan or fund a mill or forge. Weekly population, reserve and diplomacy decisions drive growth. Regional accounts remain aggregate. One walker represents each visible household.
- Chapter 3. Straight and freehand surface streets share a preview and commit calculation. The tile graph still determines crossings, frontage and cost. Rides and freight use the drawn offsets. Upper and lower streets retain snapped construction.
- Chapters 11 and 12. Three companies recover relics from up to twelve surveyed sites and former castles. Patrols, threats, road access and history entries use the live town. Broader warfare, independent monster ecosystems, successor civilizations and a continuous continental world remain open.
- Chapters 13–14. First Settlement now has 55 steps and 56 offline clips including the reminder. Test the new final sequence with a newcomer. Review the length, the 40-crown survey and how readily players understand household goals and foreign trade.

Four normal-funded ten-year campaigns passed with 160 quarterly replays, no missed portions and no arrears. See target/beta/20261229-122706-607/report.json. The 11,376-person stacked benchmark now opts into sharing on both deeds. Simulation matched the reference at all three speeds. On this machine the offscreen 1080p frame p95 was 2.5 ms paused, 42.0 ms at 1x and 53.3 ms at 12x after reducing distant crowd detail and skipping concealed underground actors. This remains slower than the earlier candidate. Check lower-end hardware, clean installation and player balance separately. Release captures live under target/reviews/eight-priorities. No new package or release sign-off.

## One camera from the halls to the canopy

Alder Vale now draws the underground, street, loft and treetop buildings together. Hold F to descend and R to rise. Home returns to street height. F7 and F8 fly to family sites. Construction keeps its own target. See [Alder Vale](../../Alder-Vale.md) for controls and [Three Neighborhoods](../../Three-Neighborhoods.md) for funded walks. First Settlement has 40 steps and offline narration. Close views show representative furnished cutaways with residents where available. The prepared district stays separate.

Verified 316 workspace tests plus the muted audio check and strict Clippy. Release review images under target/reviews/flight-final include vale_descent, vale_mine_lesson, vale_inside, vale_ascent and vale_canopy_lesson. Human review remains open for motion comfort, cutaway readability and performance in large towns.

## Civic specialties, surroundings and signature institutions

Civic designs now affect staffing benefits, local service, research, food reserves, emergency response and castle operations. Inspect a site for design, majority, environment, rate and staffing status. Service bonuses need a staffed and connected site. See [Alder Vale](../../Alder-Vale.md) for thresholds and rates and [The Breach](../../The-Breach.md) for castles. The signature catalogue has 15 sites with fixed designs and separate access settings. First Settlement now runs 38 steps with 39 offline clips including the reminder. The clinic inspection precedes the home inspection.

Verified with 310 workspace tests plus the muted audio test, strict Clippy and release captures. All 15 signatures have funded construction, road closure, reconnection and reload tests. See vale_clinic_bonus and vale_signatures under target/reviews/civic-bonuses-final. The new balances await human play acceptance. The sibling fantasysim-items content and requirements were consulted and remain unchanged. No existing player saves were modified.

## Previous exclusive properties and civic architecture

New properties reserve their footprint across the three main levels. Both parcels must opt into vertical sharing. Existing overlaps from earlier saves can remain until cleared. Automatic residential projects use vacant frontage for a furnished dwarven hall or a rooted elven great tree. Larger homes still use one household account. See [Alder Vale](../../Alder-Vale.md) for footprints and exceptions.

Civic placement includes automatic, human, dwarven, elven and multicultural designs. Access defaults to everyone. Castles keep surface placement and use the crew control. Architecture adds no numerical bonuses. First Settlement now has 37 steps and 38 offline clips including the reminder. The lesson shows adjacent homes, the elven public clinic, a market and a forge.

Workspace tests, Clippy with warnings denied and the separate muted device check passed. The save compatibility check uses a synthetic older town. Review vale_civic_style, vale_visit, vale_skyline, vale_mine_lesson and vale_canopy_lesson under target/reviews/plots-r38-final. Human play acceptance remains open.

## Previous First Settlement community lesson

First Settlement now runs 33 steps with the Free Play zoning controls, normal zoning commits and 34 offline voice clips including the paused reminder. The player paints shared dwarf and elf homes, an open farm, an elven market and a dwarven forge. Inspect shows community tags before the visit to the two housing levels. The funded mouse replay checks ownership, home eligibility, access and 30 more days at three window sizes. Review vale_choose_races, vale_lesson, vale_elf_market, vale_dwarf_forge and vale_visit in target/reviews/tutorial-zoning-final.

## Community zoning and specialized sites

Local changes in the game repository implement P05 and the community and habitat controls from the sibling items repository. The requirements remain unchanged. See [Alder Vale](../../Alder-Vale.md) for use and examples. Active peoples are human, dwarf and elf. Group names identify the seven possible nonempty memberships. District defaults follow the connected road network. Changing permission does not evict families or owners. Extraction has independent site demand and shares industrial accounting. Merchandise moves in batches over freight networks. No existing player saves were edited.

Verification covers relocation, repainting, mixed eligibility, district inheritance, construction limits, save replay, active freight chains, UI selection and geometry. Review the community, stoneworks and woodcraft captures in the local zone-review-37-final set. Human play acceptance remains open.

## Previous handoff | 21 December 2026

- **Owner priority** Put simulation ahead of construction detail throughout normal play. Let people and institutions handle routine work. Give the player sites, priorities, observation and meaningful intervention. See AV07 and AV14–16 in the live requirements. This supersedes the earlier modular editor direction.
- **Playable** Play.cmd opens Home. Choose New Game for First Settlement or Free Play. Both start empty and paused. Follow the gold controls or press Esc to skip into unrestricted play. F1 offers a village start and accessibility settings. J opens [Creator](../../Creator.md), H opens [Generations](../../Generations.md), C defense, L street and F4 levels. Use L > Food for market relief. Press F for Treasury, O for Goals and P for Council. Use Civic > More services for institutions. Start fresh in Meadow-v16 with FO-LANDG. Read Production.md for P6 through P66. Open P > Peoples for culture, magic, festivals, neighbors, seasons, crises and politics. O > Living goals tracks achievements. H defaults to Living for all systems. Ledger keeps the street clock held. P > Diplomacy includes Alliances and Frontier. War starts off. Open P > Households for Population, Families, Housing, Careers, Wealth and Justice. Try P > Journals and Hearings, then F > Economy for Production, Regional trade, Enterprises, Departments, Economic cycles and Competition and O > Civilization. Use F1 for a quick start. See Alder-Vale.md for the funded campaign and how promotions work. P37 supersedes 30-day finance batching. P38 supersedes flat wonder costs.
- **Evidence** 291 tests passed. See vale_planting under target/reviews/20261221-105849-148. The package matched 213 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-110058-748/candidate.json.
- **Next** Check planting on riverfront gardens and vacant land in player towns. Preserve the empty start and normal treasury. Keep human acceptance separate. No pushes.

## 21 December 2026 | R36 Plant trees across vacant zones and residential gardens

Started on game 059c2a9 and items 53dd66c on main. Plant trees by click or drag on open land, vacant zones and finished home gardens. Skip blocked tiles, preserve underlying paint and allow construction after removal. Use varied woodland models and fit garden trees to the raised plot surface.

291 tests passed. See vale_planting under target/reviews/20261221-105849-148. The package matched 213 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-110058-748/candidate.json.

## 21 December 2026 | R35 Give idle residents daytime visits along nearby streets

Started on game bb9c7de and items bf926cc on main. Stagger neighbor visits between connected homes during daylight and rotate doorstep gatherings. Reserve household shoppers and staff. Use existing trip and save state. The 42-home morning test had 24 of 148 residents walking at 10:30.

290 tests passed. Compare vale_neighbors_walk and vale_neighbors_later at 4x under target/reviews/20261221-104103-848. The package matched 212 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-104450-793/candidate.json.

## 21 December 2026 | R34 Line developed riverbanks with stone retaining walls

Started on game ae1c715 and items 43f7f65 on main. Homes and shops now get curved bridge masonry, a paved edge and coping where their private landings clear foliage. Other banks retain the natural treatment. No save format or simulation changes.

289 tests passed. See target/reviews/20261221-102551-006/vale_quay.png. The verified package matched 210 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-102747-575/candidate.json.

## 21 December 2026 | R33 Open Alder Vale on Home with local save slots and settings

Started on game 891b718 and items fb33ae6 on main. Home shows a preview village, Continue for the newest verified save, two new game choices and six local slots. Slot one keeps the original save. Confirm replacement and quit. Settings persist display, audio, gameplay and eight shortcut assignments. Cloud saves remain deferred.

288 tests and the muted device check passed, including a new menu round trip with damaged primary recovery. See target/reviews/20261221-101320-908.zip. The extracted package matched 209 captures, passed SHA256 verification and replayed 11,376 residents. See target/packages/20261221-101451-269/candidate.json.

## 21 December 2026 | R32 Bundle neural tutorial narration and remove ambient hiss

Started on game 0dba289 and items 4625034 on main. Ship 27 offline English tutorial clips rendered with Kokoro v1.0 af_heart. Use scripts/Render-Voice.py for regeneration. Preserve F12 replay and cancellation. Remove continuous filtered noise from town, forest and mine loops while retaining individual events and the original music.

287 tests and a separate muted Windows playback check passed. All 27 MP3s decoded. Above 5 kHz ambient energy fell by 46 to 57 dB across the three loops. See target/reviews/20261221-095459-480.zip. The extracted package matched 207 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-095614-495/candidate.json.

## 21 December 2026 | R31 Pulse lesson targets, narrate steps and score the town

Started on game 0ba55ba and items fed2af4 on main. Tutorial controls and remaining tiles pulse while paused. Backtick toggles steady outlines. F11 cycles audio levels and F12 toggles Windows tutorial narration. An original instrumental loop accompanies forest, town and mine ambience. Selection and placement have distinct sounds. Covered knees stay inside gowns with tucked boots and a shorter lift.

286 automated tests passed including funded graduation, steady and pulsing hit targets, audio transitions and gown clearance across 128 phases. The separate muted Windows device test passed. See target/reviews/20261221-091005-924.zip. The extracted package matched 207 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-091122-873/candidate.json.

## 21 December 2026 | R30 Visit tree homes and mine entrances from the street

Started on game d663a0c and items 7aff9a2 on main. Surface shows the real elven homes, walks and residents above the street. With Inspect active, scroll over a tree home or click it to rise to the gallery. Pan and orbit there or scroll out to descend. Canopy remains available for editing. Click a mine entrance to visit its underground landing. Each lift adds a copper wheel.

282 tests passed including funded graduation, treetop zoom from a raised camera, descent and direct mine entry with unchanged city state. See target/reviews/20261221-071623-914.zip and vale_skyline.png, vale_treetop.png and vale_headframe.png. The extracted package matched all 205 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-071743-224/candidate.json.

## 21 December 2026 | R29 Carved halls and living canopy galleries

Started on game 12c0581 and items c7bce25 on main. Mine homes have recessed arches, glowing windows and basalt chambers. Rock galleries follow the excavated edges. Canopy homes wrap lit galleries around living trees with plank walks to the landing. First settlement and Free Build share the landing view. Refresh the mine as projects grow and show survey marks during construction. Existing simulation rules and costs remain in effect.

281 tests passed including parcel bounds, landing visibility and funded 30-day continuation. See target/reviews/20261221-065809-617.zip and vale_digs.png and vale_grove.png. The extracted package matched all 202 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-065925-160/candidate.json.

## 21 December 2026 | R28 Teach Free Build drags with visible controls

Started on game d5c47d0 and items 8b41f9e on main. First settlement keeps the normal toolbar, prices and icons visible. Only the outlined gameplay action and Skip are enabled. Roads and zones use the Free Build mouse handler, brush preview and actual endpoints. Hold the left button, drag and release inside the outline. Partial drags leave unfinished tiles marked. Overlap painted cells to finish a gap. A click or Enter cannot paint a road or zone. The clinic and inspection use a single target square.

279 tests passed, including short, reversed, overlapping, interrupted and out-of-bounds strokes and the funded 30-day continuation at three window sizes. See target/reviews/20261221-063312-883.zip and vale_farm_drag.png for step 8. The extracted package matched all 202 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-063432-394/candidate.json.

## 21 December 2026 | R27 Funded tutorial and family neighborhood playtest

Started on game 72a3349 and items 9411f3e on main. The original strip attracted no dwarves and the clinic was partly blocked at 1024 by 768. The revised 26-step route includes an extra frontage tile, responsive framing and guided Mine, Canopy and Surface visits. Family projects can use planted trees, respect reserved street sites and report interrupted access under Land. Stars remain for repairs until a site is cleared.

278 tests passed. Mouse hit tests at 1280 by 720, 3840 by 2054 and 1024 by 768 reached 38 residents with 19,662 crowns. Both occupied levels had passenger and freight access. After save and reload, 30 more days passed without missed meals or arrears. Focus loss, skip, low funds, protected trees, outages and demolition were tested. See target/reviews/20261221-062552-366.zip and target/packages/20261221-062706-827/candidate.json. All 201 extracted captures matched byte for byte. SHA256 and the 11,376-resident replay passed.

## 21 December 2026 | R26 First settlement and landscape

Started on game 45fbb08 and items e0fbf56 on main. Start Play.cmd on 0.2.0-rc.3 with a fresh 124 by 124 valley. Follow 23 gold prompts or skip with Esc. Zoning leaves the river open between bridges. Clear waterfront homes and shops can gain scenic piers and boats. Hills keep their grade beneath roads, walkers and stepped lots. Dwarf and elf households develop the mine and canopy automatically. Select a starred level to visit or pause growth under Land. Manual tools remain available.

274 tests passed. See target/reviews/20261221-061353-927.zip and target/packages/20261221-061536-238/candidate.json. SHA256 verified and all 194 extracted captures matched byte for byte. The 11,376-resident replay passed with p95 frames of 30.8 ms at 1x and 41.9 ms at 12x. See target/beta/20261221-061122-251 for four funded three-year campaigns, 48 quarterly replays, zero missed meals and no arrears.

## 21 December 2026 | R25 Alder Vale Windows candidate 0.2.0-rc.2

Started on game 385cf6d and items 16785b7 on main. Extract the local ZIP and start Play.cmd. Start fresh with FO-LANDF in Meadow-v15. Review docs/observer/Road-to-1.md and items Roadmap section 16 for R14 through R25. The release remains on hold. Regional simulation covers a moving chart and one watershed. Three animated archive events are reconstructions. Counselors give advice only.

269 tests passed. See target/reviews/20261221-054849-610.zip and target/packages/20261221-055057-230/candidate.json. SHA256 verified. All 189 extracted captures matched byte for byte. The offscreen 11,699-resident trial matched headless play with p95 frames of 35.1 ms at 1x and 39.2 ms at 12x. See target/beta/20261221-054548-942 for four ten-year campaigns, 160 quarterly replays, zero missed meals and no arrears. Final label and capture adjustments passed full source verification.

## 21 December 2026 | R24 Protect saves during Windows file contention

Started on game 8d9dd6f and items 3662b63 on main. Saving stops if an existing primary cannot be read for backup. Close the application holding the slot and retry. A readable corrupt primary can still be replaced while retaining a good backup.

Held real Windows locks separately on the primary and backup and checked exact save bytes, staging cleanup and retry. Disk-full tests still use injected errors.

## 21 December 2026 | R23 Parallel road network rebuilds

Started on game 3202c7c and items d1f5d2c on main. When pedestrian and freight routes differ, cities with at least 2,048 lots can rebuild both networks concurrently. Each reads the same map and publishes its result after both walks finish. The city falls back to serial routing if the operating system cannot create the worker.

Compared serial and parallel route maps and serialized state after four changes to stairs and freight lifts. This check covers the two network walks only.

## 21 December 2026 | R22 River Lark reservoir and navigation

Started on game 011eb6f and items 658eeda on main. P > Peoples > Neighbors manages River Lark storage for 160 crowns. Balance snowmelt, rain and drought against irrigation at Haven. Keep flow at five for cargo above four crates. Slow filling or release water to move a stranded ship. Short irrigation can cost Haven residents. The model covers one watershed.

Tested full and gradual filling, a held manifest across reload, resumed navigation after release and rejection of invalid stored volumes.

## 21 December 2026 | R21 Resident council offices

Started on game 513735f and items 1afb205 on main. P > Households > Advisors lists skilled candidates from the selected home or workplace. City list widens the search. Appoint or replace working adults in agriculture, markets, workshops, health and education. Each officer reports local staffing, site gaps and change since appointment. These are unpaid advisory seats with no power to spend or change policy. Loss of a home vacates the office. Rehoused candidates keep their training.

Funded schooling, eligibility, multiple-seat prevention, treasury isolation, save and dismissal tests passed.

## 21 December 2026 | R20 Animated archive scenes

Started on game 1c34159 and items dbf814a on main. Open the exported history book and choose the miner, departure or return. Pause, scrub and replay scenes. Switch between follow and overview. The book reconstructs dated events schematically. It cannot recover exact movement from an unrecorded past.

Funded 3,650-day archive and chronology tests passed. Headless Chrome exercised the three scenes and controls. Real-time WebM export of 111 pages produced 211 distinct decoded frames.

## 21 December 2026 | R19 Inherited ancestry in living families

Started on game 4ec0510 and items dccb9e9 on main. Look in Population and Families for inherited human, dwarf and elf roots. Children retain both parents’ backgrounds after relocation. Mixed heritage supports story sharing at libraries. Neighborhood headcounts continue to track settlement origins. Projected history remains separate.

A live mixed loft family had a child. After eviction and reload both branches rehoused the child with inherited roots intact and matching finance.

## 21 December 2026 | R18 Independent stacked household leases

Started on game b5f7308 and items be861cb on main. Inspect a settled home. F > Leases sets an optional municipal rent of one to three crowns daily after food and tax. Change floors at the same address to manage each lease. Inaccessible homes and households short of cash owe no back rent. Freight lifts cannot replace foot access.

Compared six crowns of rent with a control. Closed canopy stairs with an active lift. Checked reload, reopening, demolition and undo.

## 21 December 2026 | R17 Expedition heir and revival deadline

Started on game 5c09ff0 and items 794e0ad on main. C > Expedition > Name heir home identifies a resident before sponsorship. Pay 60 crowns initially and 20 on repeat. Return the relic for eight research. Revival requires a recovered body and eight essence before the third day expires. Probate transfers the purse once to the chosen household or guild fallback. See The-Breach.md.

Compared peaceful and risky play. Reloaded immediately before expiry and exercised revival and inheritance. One party and one seam per city remain the scope.

## 21 December 2026 | R16 Gate recovery and emergency lift reserve

Started on game d666f57 and items 536ceef on main. Managed freight lifts charge five crowns to start and hold five mana for a safe descent separate from ten drive mana. After an outage check L > Utilities for the landing and rearm status. A closed market can be bypassed or repaired and allowed to pack down.

Exercised eight gate fault branches, alternative buyers, both road remedies, empty treasury and loan recovery, single emergency descent and restoration. Freight safety is simulated without passenger animation.

## 21 December 2026 | R15 Regional merchant circuit and river voyages

Started on game 0a1b738 and items d04697f on main. P > Peoples > Neighbors shows a moving regional chart of seeded terrain and growing towns. Set a trade gate and connect a staffed shop. Weekly orders pay it 12 crowns. Copperdeep sets aside 18 until delivery. The train crosses the wrap and waits out closures. River Lark records voyages with drought limits. Only the rolling chart unloads sectors. Foreign cities remain aggregate simulations.

Checked wrap, border interruption, reload, payment and drought limits.

## 21 December 2026 | R14 Street works and forge access

Started on game 61b440a and items 54e7b7f on main. L > Street > Phase paving upgrades a straight dirt road every 12 ticks. Reserve one mined stone per tile plus a spare. Crew fees of three crowns per tile are final. Sell the spare once or recover it on completion. Cancellation returns unused stone and preserves finished tiles. Inspect a short-staffed forge for cut stair access.

The first reload rejected a booked dirt road. Corrected the reservation check. Four concurrent copies of the funded trial match serial save bytes. Tested cancellation, completion and restored forge staffing.

## 20 December 2026 | R13 Windows candidate 0.2.0-rc.1 and release hold

Started on game 01823f4 and items 52715c2 on main. Extract the complete Alder-Vale-0.2.0-rc.1.zip and launch Play.cmd. This candidate uses FO-LANDE and Meadow-v14 to isolate the new controls and saved state. Public 1.0 remains on hold. See Playtest.md for independent evaluation. Certification needs human onboarding, extended play, accessibility and audio feedback, a second recipient, clean installation and representative hardware. Review remaining design commitments in docs/observer/Road-to-1.md before a final release decision.

257 tests, strict Clippy, replay, route targets, four funded growth runs and a live village year passed. See target/reviews/20261220-214027-312.zip and target/packages/20261220-214212-493/candidate.json. The extracted executable reproduced 187 PNGs byte for byte and matched headless play with 11,699 residents in the offscreen 1080p trial. Frame p95 including updates was 28.8 ms at 1x and 39.5 ms at 12x. SHA256 verified. The ten-year beta evidence is in target/beta/20261220-213322-086.

## 20 December 2026 | R12 Extended beta and large city rendering

Started on game 8f3906a and items 54ed1f4 on main. Four ten-year villages completed 160 quarterly replay checks. Both rapid cities had no missed portions across 30 live days. The 11,699-resident rendering trial caught a 512 MiB allocation exceeding the 256 MiB device limit. Dynamic meshes now split at triangle boundaries. Large cities simplify distant buildings and skip offscreen figures while keeping all residents active. The 1080p offscreen benchmark matched headless state at pause, 1x and 12x. At 12x the 95th percentile update plus frame took 50.7 ms on this PC. This excludes display latency.

257 tests passed. Run scripts/Beta.ps1 -Years 10 and observer-preview with terrain.json followed by --metro-check. See target/beta/20261220-213322-086 and target/metro-final.json. These are automated trials.

## 20 December 2026 | R11 Optional bells and captions

Started on game f146568 and items f62cf9e on main. F1 > Bell cues cycles off, soft and clear on Windows. Captions announce arrivals, market delivery, missed meals, recovery and achievements even when silent. Static captions removes the animated timer. The optional playback thread uses generated sounds and a bounded queue. Device trouble leaves visual cues available.

257 tests passed including funded silent play and waveform checks. A muted Windows media probe loaded the sound. Listening and device variation need human review. See target/pr11-test.log.

## 20 December 2026 | R10 Contextual first steps

Started on game d6345f9 and items bb5128c on main. F1 now changes its English or German advice as the city develops. It shows the next step from first housing to staffed farms and shops, incoming food, treasury arrears and goals. Missing meals take priority and lead directly to the Last shortage control. The guide updates after repairs.

255 tests passed including the funded disruption guide, localized widths and keyboard grayscale opening. Independent human observation remains open. See target/pr10-test.log.

## 20 December 2026 | R9 Cultural patronage

Started on game a8fd243 and items 37e1107 on main. P > Peoples tracks each tradition through 90 live days of actual attendance. Pay 300 crowns to back one tradition. Guild fairs add one crown per export job, Forge craft recovers two more portions per successful repair and Grove tending raises the minimum outdoor harvest to 85%. Attendance must continue for the benefit to apply. Changing sponsors costs another 300.

254 tests passed. A funded 95-day mixed town rejected early spending, compared export income with the Forge alternative, switched sponsors and replayed after reload. See target/pr9-test.log.

## 20 December 2026 | R8 Metropolitan scale

Started on game 671de4c and items 28af80a on main. Work allocation checks age, duty and district once per resident. Run cargo run --locked --release -p observer-sim --example metro with 2 or 19 rows per level. The funded seven-day city reached 11,700 residents in 3,344 homes across 76 districts with 9,219 crowns minimum, no arrears, imports or missed portions. The final day replayed exactly. Headless median tick time was 5.34 ms versus 0.48 ms for 1,241 people. The weekly review took 22.17 ms. The 10 MB save restored in 46 ms. Peak process memory including two copies was 80.4 MB. Interactive performance at this size remains unverified.

253 tests passed. See target/pr8-test.log and target/r8-2.log and target/r8-19.log.

## 20 December 2026 | R7 Reroute market shoppers

Started on game bf7aa59 and items 1b1cf9a on main. Shoppers already walking to market now reconsider when a cart arrives. They switch only for a shorter trip with sufficient unclaimed food. The same two rapid builds that missed 8 and 9 portions now missed zero across seven days with no extra starter food. Existing lift disruption and recovery checks passed.

253 tests passed. See target/pr7-test.log and target/scale-r7.txt.

## 20 December 2026 | R6 Graduated city administration

Started on game f85b60d and items 81da961 on main. F > Economy > Departments shows daily administration. Each home beyond 64 adds one crown per day. Each beyond 160 adds another. Difficulty toggles Demanding for two additional crowns per home daily. Returning to Standard stops the surcharge on the next bill without canceling debt. Two matched Ledger years verified the exact cash difference and live recovery after restoring normal difficulty.

252 tests passed including funded difficulty and save checks. See target/pr6-test.log.

## 20 December 2026 | R5 Council response to tax pressure

Started on game aa2a3b6 and items a1bae17 on main. P > Peoples > Politics > Change policy cycles manual control, automatic aid and tax reform. At pressure 7 the council can share 60 crowns with the poorest homes while keeping 500 in reserve, or permanently lower high taxes to 10%. Aid buys 14 days. Late bills block automatic payments. A matched 30% tax trial produced a strike, a paid truce or a peaceful rate cut depending on the policy.

251 tests passed including funded policy comparison and restored replay. See target/pr5-test.log.

## 20 December 2026 | R4 Design and release audit

Started on game a559e9a and items 3684653 on main. Roadmap section 15 defines R4–R13. The design audit in docs/observer/Road-to-1.md maps every A–F review and V01–15 trial to existing controls, evidence and gaps. Standalone playtesting remains available while release gates are open.

250 tests and four funded growth runs passed. See target/pr4-test.log and target/paidr4.txt.

## 20 December 2026 | R3 Windows playtest readiness

Started on game c274cea and items c81e30b on main. Unzip the entire Windows playtest and run Play.cmd. Saves and world packages use FO-LANDD, with fresh local storage in Meadow-v13. Pinned history and the source timeline now use verified staged writes and separate previous-good backups. Recovery reports when a backup was used. Forking and returning clear the temporary rewind point.

Strict Clippy and 250 tests passed including keyboard grayscale startup, injected storage failures and history recovery. Day 89 restart and cycle isolation, replay and route checks passed. Four funded growth trials and the 360-day village had no missed growth or village meals. See target/paid69.txt, target/life69.txt and target/reviews/20261220-211104-817.zip. The extracted executable in target/packages/20261220-211232-699 reproduced all 187 PNGs byte for byte. ZIP checksum verified on this Windows host.

## 20 December 2026 | R2 Extended seasonal balance

Started on game a618ca3 and items cc0c112 on main. Seasons now charges three crowns per outdoor field on adverse days. Underground farms already produce at full rate and are exempt. Four matched five-year live runs on seeds 46 and 91 compared autonomous villages with farm aid and automatic crews. No meals were missed, cash stayed at or above 19,946 and all 80 quarterly reload checks matched the following day. In the severe, frequent trial, 42 crew dispatches cost 2,520 crowns and prevented 5,304 crowns of household losses. Farm aid cost another 2,520 without changing missed meals in this well-supplied village. The previous large-city opening risk remains.

249 tests passed. See target/p68-test.log, endurance-final.txt and paid68.txt under target. Four growth replays had no missed growth meals. Run cargo run --release --locked -p observer-sim --example endurance -- 5.

## 20 December 2026 | R1 Independent food supply review

Started on game 7651ffe and items de2d8dd on main. L > Food > Last shortage cycles through affected addresses from the most recent missed meal, even after a delivery or reload. Next short home checks current stock. The report now identifies incoming carts and disconnected farms after workers lose access. In an independent automated start on seed 73, cutting the road left seven homes short. Restoring one road tile restarted local delivery without imports and replayed identically from a save.

248 tests passed in target/p67-test.log. See sim/tests/independent.rs.

## 20 December 2026 | P66 Scale and balance

Started on main at game 4151b38 and items b485f97. The simulation now skips redundant registry cleanup on live ticks, checks unfinished plots in one pass and uses packed route visitation flags. Freight favors a shorter estimated trip when district urgency and stall inventory including inbound loads are tied. Two funded six-district towns at 10% and 15% tax saw seven-day median costs after opening fall from 523 to 423 and 528 to 401 ms per live day. Opening missed portions changed from 4 to 8 and 34 to 9, all at tick 192. Waiting at home and weighting distance ahead of reserves both performed worse overall.

Run cargo run --release --locked -p observer-sim --example scale66 -- 60 25. Each city ran 60 live days, 25 Ledger years and a live day after restore. Seeds 46 and 91 peaked at 1,193 and 1,197 residents with 19,184 and 17,984 crown floors and no further misses during those 60 days. Both matched after replay. Archived saves were under 1.12 MB, restores under 8 ms and peak process working set under 16 MB for the headless example. Ledger extrapolated 6.42 and 9.41 million crowns with street conditions held. Treat those surpluses as projections. Longer live trials and human review remain open.

The full 360-day village run held at least 19,946 crowns with 12 reloads and no missed meals. Four growth campaigns replayed with no missed growth meals and a projected floor of 11,301 crowns. Unlimited funds stayed off. See target/scale-gaps.txt, scale-after.txt, scale-long.txt, paid66.txt and life66.txt in target. Capture coverage adds Seasons, Crises, Politics and Living goals. Inspected these four captures and history_family. Route targets passed. Seasonal weather affects agriculture while terrain art remains unchanged.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 246 tests, replay and 187 PNG captures passed. Verified target/reviews/20261220-185746-756.zip and its report. Human acceptance remains open.

## 20 December 2026 | P65 Living history and rewind

H defaults to Living. Advance a day, month, year, decade or to a wedding. Each jump runs every street tick, including births, meals, succession, work and regional responses. Stop between ticks, compare cash and population or rewind the most recent jump before leaving H. Pin today for a durable save. Switch Mode to Ledger for fast long projections with street activity held. Living can take much longer in large cities. A funded year matched ordinary play exactly, including save restoration and rewind.

Strict Clippy and 246 locked workspace tests passed. See target/p65-test.log. Full replay and capture follow at P66.

## 20 December 2026 | P64 Living goals and achievements

O > Living goals unlocks six parallel challenges as the town grows, diversifies, enters winter or faces crises, regional competition and tax unrest. Streaks reset after setbacks. Each achievement keeps its date and adds ten fame. Enabling unlimited funds disqualifies the treasury challenge only. Tested funded emergency recovery, replay and a full import-free winter through the first morning of spring.

Strict Clippy and 245 locked workspace tests passed. See target/p64b-test.log. Full replay and capture follow at P66.

## 20 December 2026 | P63 Council factions and rebellion

P > Peoples > Politics shows the household and guild ballot, current chair and tax resistance. Sustained heavy levies can unseat the chair and halt household tax receipts. Concessions divide 60 crowns among up to six poor households for fourteen days of calm. Lower taxes to address the cause. Tested elections, strike, aid, reform and replay with a normal treasury.

Strict Clippy and 243 locked workspace tests passed. See target/p63-test.log. Full replay and capture follow at P66.

## 20 December 2026 | P62 District emergencies

P > Peoples > Crises tracks river fever, flash floods and mana storms separately. Set severity, frequency and automatic dispatch for each hazard. A crew costs 60 crowns. Clinics and hospitals, shelters and academies reduce local harm. Untreated households spend savings on the emergency. The funded trial compared containment, untreated losses and recovery across a reload.

Strict Clippy and 242 locked workspace tests passed. See target/p62-test.log. Full replay and capture follow at P66.

## 20 December 2026 | P61 Seasonal agriculture

F > Economy > Seasons or P > Peoples > Seasons forecasts weather in five-day periods. Four 90-day seasons align aging, anniversaries and annual reviews to the 360-day design calendar. Surface harvests respond to rain, drought, autumn yields and frost. Underground farms keep normal output. Authorize covers and irrigation at three crowns per farm on adverse live days to restore field output to at least 95%. Tested winter payments, replay, birth, inheritance and food conservation.

Strict Clippy and 241 locked workspace tests passed. See target/p61-test.log. Full replay and capture follow at P66.

## 20 December 2026 | P60 Optional conflict and reconstruction

Started on main at game e9307fc and items 5db65ba. P > Diplomacy > Frontier controls a seven-day campaign against Copperdeep. War starts off and requires both enabling war and ordering a march. Staffed castles, citadel supplies and a Haven alliance support commanders. A ceasefire preserves the current frontier. A victory can secure a crossing if Claim land was selected. Defeat risks losing one. Peaceful purchase needs 65 goodwill, open trade and 420 crowns. Control affects tolls on the regional road. Sieges and four or more points of damage block customs and textile trade. Repairs cost 20 crowns per point per live day. This is strategic control of the ford and pass. Homes and property on the 96x96 map stay intact.

The funded trial compared peace, purchase, siege defeat, early ceasefire and a supplied citadel victory, including save replay and paid reconstruction. Reviewed six captures from vale_peoples to vale_frontier. Growth seeds 46, 7, 23 and 91 replayed with zero missed growth meals and projected cash at least 11,301. Seed 46 ran 365 live days with 12 save checks, no missed portions and a 19,946 crown floor. See target/paid60.txt and target/life60.txt. Regional towns and crossing ownership are modeled through reports. Live household, faith and frontier developments remain separate from historical projection pending P65.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 240 tests, replay and 183 PNG captures passed. Verified target/reviews/20261220-172300-448.zip and its report. Human acceptance remains open.

## 20 December 2026 | P59 Alliances and rival claims

P > Diplomacy > Alliances offers an 84-day exclusive charter for 90 crowns with Haven or Copperdeep at 55 goodwill and an open route. Returns depend on towns, reserves and access. An excluded rival loses goodwill and suspends regional exchange. Mediate for 45 crowns to reopen access. The funded test checked exclusion, settlement, mediation, expiration and identical replay. Distant powers retain their existing treaties.

Strict Clippy and 238 locked workspace tests passed. See target/p59-test.log. Full replay and capture follow at P60.

## 20 December 2026 | P58 Neighboring governments

P > Peoples > Neighbors tracks Haven and Copperdeep as regional populations, towns and reserves. Councils meet weekly and leadership changes after 84 live days. Builders invest sooner and stewards extend aid sooner. Exports, river agreements and the freight gate affect prosperity. Closing the pass halted Copperdeep growth while Haven continued. Restoring access and replaying recovered growth. Neighboring towns are simulated in the report, without additional editable maps.

Strict Clippy and 237 locked workspace tests passed. See target/p58-test.log. Full replay and capture follow at P60.

## 20 December 2026 | P57 Hearth faith and annual vigil

P > Peoples > Festivals sponsors a temple vigil for 60 crowns every 365 live days. Attending households gain two joy. Adults teach children the lantern custom, raising their seven-day festival bonus from six to eight. The funded test compared annual and paused observance and replayed a second vigil. Another restored road access to a temple.

Strict Clippy and 236 locked workspace tests passed. See target/p57-test.log. Full replay and capture follow at P60.

## 20 December 2026 | P56 Magical professions and mana

P > Peoples > Magic cycles personal casting, powered healers and powered scholars. Hospitals and groves boost health, academies research. Casters recover one personal mana per live midnight and spend two, or use six from L > Utilities after critical loads. Seven rites double skill. A funded two-academy trial saturated a main, widened it and removed the source with matching save replay.

Strict Clippy and 234 locked workspace tests passed. See target/p56-test.log. Full replay and capture follow at P60.

## 20 December 2026 | P55 Peoples and shared traditions

P > Peoples reports human guild fairs, dwarven forge craft and elven grove tending. Local staffed seats add up to six household joy. Libraries add up to four through shared stories in mixed districts. Select a home for attendance. The paid test cut and restored library access and replayed the recovery.

Strict Clippy and 233 locked workspace tests passed. See target/p55-test.log. Full replay and capture follow at P60.

## 20 December 2026 | P54 Economic cycles and bridge funding

Started on main at game 49ba1f6 and items 9941453. F > Economy > Economic cycles shows the live demand score, household hardship, idle firms, trade access and debt pressure. Prosperity at +35 raises cottage pay by one crown per home. Recession at -8 cuts it by one. At -12 with at least 4,000 debt, arrears or receivership, private credit freezes and cottage pay falls by two. A 200-crown bridge payment goes to up to ten firms with the least cash. It supports demand and unfreezes private credit for ten live days. Wait 30 live days between payments. Restore exports and reduce debt for lasting recovery. The historical projection uses the current rate and does not advance the live cycle.

Compared funded crisis and recovery paths with save replay. Reviewed the five new economy captures and both service views. Seed 46 ran 365 live days with zero missed portions, a 19,946 crown floor and 12 save checks. Growth seeds 46, 7, 23 and 91 replayed with no missed growth meals and projected cash at least 11,301. See target/life54.txt and target/paid54.txt. Start a fresh town. P55 Cultures follows.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 232 tests, replay and 177 PNG captures passed. Verified target/reviews/20261220-164847-768.zip and its report. Human acceptance remains open.

## 20 December 2026 | P53 Department budgets and repairs

F > Economy > Departments cycles roads, care, schools and safety through 100%, 50% and 150% of the city rate. Cuts reduce costs and coverage. Road maintenance arrears slow farm carts to 75% or 50%. Restore full city funding and set roads to 150% to clear arrears. The paid trial saved 12 crowns in six days, delayed a shipment, then matched baseline costs and delivery time after repairs.

Strict Clippy and 229 locked workspace tests passed. See target/p53-test.log. Full replay and capture follow at P54.

## 20 December 2026 | P52 District relief institutions

Civic > More services offers two new 2x2 sites. Soup kitchens ration uncommitted farm meals to hungry homes on the same road network after granary relief. Night shelters lend up to 12 beds to overcrowded local households during live reviews. The funded trial checked bed use, meal conservation, disconnection and recovery after save and reload.

Strict Clippy and 227 locked workspace tests passed. See target/p52-test.log. Full replay and capture follow at P54.

## 20 December 2026 | P51 Enterprise lifecycles

Select a business and open F > Economy > Enterprises. Profitable firms can reinvest 120 crowns after 35 days to attract customers or earn an industry premium. Repeated payroll shortfalls close the firm. Recapitalization or restored export access can reopen it. A funded workshop expanded, failed, saved and restarted on both replay paths.

Strict Clippy and 226 locked workspace tests passed. See target/p51-test.log. Full replay and capture follow at P54.

## 20 December 2026 | P50 Regional markets

F > Economy > Regional trade shares the Copperdeep road gate and border. Enable imports for mills missing flax or export surplus coats after local orders. Private accounts settle at changing quotes. Tested purchases, sales, border closure, price recovery and deterministic reopening on regular funds.

Strict Clippy and 225 locked workspace tests passed. See target/p50-test.log. Full replay and capture follow at P54.

## 20 December 2026 | P49 Textile production across districts

F > Economy shows flax from staffed farms, cloth woven by industry and coats finished at markets. Each stage handles one family batch per live midnight across connected freight routes. Stores hold twelve batches. Oldest unfilled orders take priority. A household gains five joy for fourteen live days. Select a firm to diagnose missing inputs. Transfers use district connectivity, without separate visible wagons. A funded village test interrupted the farm road, observed stalled weaving and recovered after reconnection with matching save replay.

Strict Clippy and 224 locked workspace tests passed. See target/p49-test.log. Full replay and capture follow at P54.

## 20 December 2026 | P48 Public safety and household reports

Started on main at game 66ab867 and items 9d0e639. P > Households opens Town life. Keep the inspected home visible while switching between the six reports. Live property theft removes six crowns. A connected funded watch house reduces exposure and gathers evidence. A town hall accelerates hearings. Successful claims recover the stolen amount. Expired and reassigned claims close unpaid. This first justice model covers property cases without individual offender trials. The funded test compares a broken and restored watch route against an unguarded branch and replays a pending case.

Run cargo run --release --locked -p observer-sim --example life for a full street year without historical jumps. Seed 46 initially logged 77 thefts and no births. A first annual birth window and 120–210 days of precautions after a case now yield four births, two deaths, seven marriages, 21 unguarded thefts and 35 residents in that village. Minimum treasury 19,946 crowns, no missed meals, 12 save checks. This is one starting layout. P43–48 are live systems. Full historical continuity remains P65. After demolition, waiting groups retain household ties and ages but receive fresh street IDs upon placement. See the six vale_population through vale_justice captures. P49 is next.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 223 tests, replay and 172 PNG captures passed. Verified target/reviews/20261220-161401-044.zip and its report. Human acceptance remains open.

## 20 December 2026 | P47 Household wealth and social mobility

P > Households > Wealth shows last live midnight cash per resident, class changes and the cash share of the richest fifth of homes. The bands start at 0, 8, 30 and 100 crowns. These describe cash reserves and exclude property and debt. With Mutual aid on, affluent homes can share up to eight crowns of daily surplus with a household after two poor days. A funded test redistributed existing household cash to simulate concentrated wealth, verified movement both ways, conserved the total and checked the disabled policy and save replay.

Strict Clippy and 221 locked workspace tests passed. See target/p47-test.log. Full replay and capture follow at P48.

## 20 December 2026 | P46 Education and skilled careers

P > Households > Careers tracks five occupations. Staffed schools and educational institutions distribute lessons within reach. Skilled work takes 70 employed days or 35 days plus 14 lessons. Mastery needs 70 days and 35 lessons. A skilled or master worker earns one or two extra crowns when selling exports and adds twice that to sales. Public pay reflects skill and funding. Historical jumps freeze lessons and practice. A funded village comparison measured 11 vs 12 crowns per day at day 39, then 13 for a master farmer at day 74 and identical replay.

Strict Clippy and 220 locked workspace tests passed. See target/p46-test.log. Full replay and capture follow at P48.

## 20 December 2026 | P45 Housing demand and rehousing

P > Households > Housing reports appeal, overcrowding, unmet beds and waiting families. Missing beds reduce joy and host preference. Families displaced by demolition wait off map and take priority when homes finish. Staffed services and space rank simultaneous openings. Builders skip the normal shortage delay while families wait. Rehousing preserves ages and household ties with new street IDs. Accounts, job history and journals remain tied to the former address or IDs. The funded test saved after demolition and confirmed identical moves to the served neighborhood on reload.

Strict Clippy and 219 locked workspace tests passed. See target/p45-test.log. Full replay and capture follow at P48.

## 20 December 2026 | P44 Live families and inheritance

P > Households > Families shows the current head, spouse, children and inherited balance for the selected home. Adults in the same home can marry after seven live midnights. Births require a willing household, a couple with at least one partner under 46 and space. Adult children inherit first, then a spouse or another adult. Cash stays in the shared household account. A living deed follows succession when the street head still owns it. Historical jumps retain their independent title history. The funded test followed a birth and accelerated adulthood and old age to verify the heir, savings and save restore.

Strict Clippy and 218 locked workspace tests passed. See target/p44-test.log. Full replay and capture follow at P48.

## 20 December 2026 | P43 Aging and population in Free Build

Roadmap section 14 adds P43–66. Open P > Households > Population. Live midnights age residents. Children consume food and join the workforce at 18. Initial adults have staggered ages. The starting lifespan is 80 years with active duty delaying removal. A new adult takes over a home without an adult. Historical jumps still freeze the street. Funded tests covered a natural birth on the 32nd midnight, replay, food conservation and an accelerated old-age death.

Strict Clippy and 217 locked workspace tests passed. See target/p43-test.log. Full replay and capture follow at P48.

## 20 December 2026 | P42 Recover deliveries during lift outages

Started on main at game 26167eb and items 4550d40. Before this change a canopy lift closure after crossing held the cart on the destination level. A closure before crossing could stall the entire farm. Carts now route from their actual tiles, divert to a reachable staffed market with room or hold picked cargo. Unpicked reservations release when disconnected. L > Food distinguishes a broken freight connection from a local shortage.

Tested underground and canopy lift closures at reservation, pickup and after crossing. All six save and restore comparisons agreed with uninterrupted play. During a separate six-meal isolation starting before the first delivery, missed portions without imports fell from 445 to 290 in the canopy trial, all in the isolated district. Underground isolation missed 235. Emergency orders brought both to zero for 696 and 564 crowns respectively, including the order for the upcoming meal. Restoring the lift or adding passenger stairs separately returned the final meal to zero misses without imports. Regular treasury throughout. Repeat with cargo test --locked -p observer-sim --test supply -- --nocapture.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 215 tests, replay and 166 PNG captures passed. Verified target/reviews/20261220-154554-477.zip and its report. Human acceptance remains open.

## 20 December 2026 | P41 Feed neighborhoods across freight lifts

Lifts move farm carts between levels. Each separate walking district needs a staffed market. Dispatch now ranks next-meal shortages ahead of reserves and accounts for pantries, shoppers and inbound loads. Households share first servings before collecting reserves. In nine seed 46 layouts the first twelve meals went from 102 missed portions in total to zero. All 36 combinations of farm level, largest neighborhood and seed (46, 7, 23, 91) passed with no imports, borrowing, arrears or unlimited funds. Run cargo test --locked -p observer-sim --test supply -- --nocapture.

Strict Clippy and 213 locked workspace tests passed. See target/p41-test.log. Full replay and capture follow at P42.

## 20 December 2026 | P40 Faster daily settlement in Generations

Started on main at game 30faaf1 and items f3a63da. A Generations jump reuses the street layout, job list and supplier assignments while quotes stay fixed. The first projected day handles any remaining live changes. Stock, quotes, wages, interest, taxes, institutions and civilization still settle daily. No state is shared across jumps. The UI now shortens the 730-day batch above 123 households to keep Stop responsive. Archive and save limits are unchanged.

Repeat with cargo run --release --locked -p observer-sim --example projection. Median of three local release runs per case, timing only City::project with regular funds. One home over 1,000 years took 641.4 ms before and 114.2 ms after. The 54-home neighborhood over 100 years went from 570.5 to 77.3 ms. With 288 homes over ten years it went from 480.3 to 61.5 ms. Saved CRCs matched in all three cases. Six successive 370-day jumps with policy changes matched one-day saves byte for byte. The four paid growth reports also matched P39. These are historical projection timings. Live simulation and rendering run separately.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 212 tests, replay and 166 PNG captures passed. Verified target/reviews/20261220-140702-559.zip and its report. Human acceptance remains open.

## 20 December 2026 | P39 Get groceries home before the meal

Shoppers account for baskets already headed to a stall, prefer enough stock for the family, include the return distance and can stop on their way home or retry at another stall. Arrivals at serving time count once. Stock still changes hands only on pickup and delivery. Seed 46 missed 24 portions in rapid expansion and 19 with staged housing before this change. The regular treasury village grew from seven to 58 homes with zero missed portions during days 8–30 in both openings on seeds 46, 7, 23 and 91. Repeat with cargo run --release -p observer-sim --example growth. Genuine shortfalls and disconnected roads still need supply or relief.

Strict Clippy and 211 locked workspace tests passed. See target/p39-test.log. Full replay and capture follow at P40.

## 20 December 2026 | P38 Paid wonders and a regular treasury campaign

Started on main at game ebf58f6 and items da5f332. Start with F1 > Start village and follow the route in Alder-Vale.md. O > Wonders offers Regular, Rush and Paused. After the 800-crown commission each staffed crew costs 10 per day and an optional second shift costs 30 more. Crews leave 1000 in reserve. From Chartered city onward at most a quarter of households may be at financial risk. Both normal and rush playthroughs used seed 46, 20,000 starting crowns, full service funding, a Free Borough pledge and 20% tax after day 100. In campaign-check.json the 58-home town cleared Civilization on day 4131 at regular pace or day 2671 with rush, spending respectively 29,200 and 58,400 on crews. Projected reserves stayed at or above 11,303 without borrowing or arrears. Rapid expansion missed 24 portions and a two-day housing delay missed 19. Both recovered by day 31. The 30% tax stress branch put 53 homes at risk. The campaign runs live to day 31, projects history, checks deterministic restore and resumes one live day. This measures a specific strategy, not general balance across seeds. See vale_campaign.png and the small mine timing in the review. In generations-check.json the 1000-year mine run took 528155 microseconds versus 80437 in the P36 review. This is a single small-settlement comparison. Large projected cities may take longer.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 211 tests, replay and 166 PNG captures passed. Verified target/reviews/20261220-133848-265.zip and its report. Human acceptance remains open.

## 20 December 2026 | P37 Daily accounts and a working village

F1 > Start village now connects seven homes, a farm, a market and a workshop on the same street. Residents prefer nearby stocked markets. The seed 46 starter reached Borough on day 8 and missed no portions over the first fortnight. The previous layout had no suppliers and all seven homes were in hardship by day 120. Projections now post every day and carry fractional taxes forward. F shows the thirty-day operating trend, including the effect of tax above 15% on cottage income. Repaying a private account blocks another draw until tomorrow. The regular-funds trials replace the unlimited overrides. Run cargo run --locked --release -p observer-sim --example balance for the tax comparison with live streets through day 15. The larger layout at 75% funding stayed solvent at 15% and 20% tax, but 25% put 43 homes in hardship by day 365. These are layout-specific results.

Strict Clippy and 209 locked workspace tests passed. See target/p37-test.log. Full replay and capture follow at P38.

## 20 December 2026 | P36 Civilization and lasting traditions

Started on main at game 7c7410a and items a5a864f. Open O > Civilization. Maintain a working settlement to become a Borough, Chartered city, Regional capital and Civilization. Each new stage retains earlier conditions. Earn 7, 30, 180 and 730 days of progress respectively. A bad day costs one day of progress. Choose Stewardship, Guilds or Learning before promotion. Each permanent award adds 20 prestige and increases capacity at the relevant staffed sites. Promotions appear in history exports. The latest household review now contributes a quarter of the base city happiness score before hearing effects. Historical projection uses the latest live household review. Balance and long-session pacing remain open. Reviewed vale_journals, vale_households, vale_competition, vale_hearings and vale_ages. The legacy trial with later unlimited funds recorded promotions on days 8, 38, 383 and 4131. See legacy-check.json.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 206 tests, replay and 165 PNG captures passed. Verified target/reviews/20261220-131840-397.zip and its report. Human acceptance remains open.

## 20 December 2026 | P35 Council hearings and civic decisions

P > Hearings or an alert opens cases about bread, medical access, industry, schooling and welcoming neighbors. From day two the council gives three days to choose, then resolves the issue without spending public funds. The next case can open 14 days after a ruling. Decisions affect happiness and prosperity for ten days. Some fund study or transfer money to poorer homes. Family grants cannot create food. Historical projections use the latest street conditions.

Strict Clippy and 204 locked workspace tests passed. See target/p35-test.log. Full replay and capture follow at P36.

## 20 December 2026 | P34 Competing farms and shops

F > Competition lets you inspect household invoices, business offers, orders and revenue. Staffed firms in the same road district compete on price and queues. Scarcity and rival counts affect the next offers. Toggle fixed rates to charge two crowns per local supplier. An absent supplier costs four outside. Cash settlement affects profits and taxes independently of physical food collection. A projected finance batch uses one price review.

Strict Clippy and 201 locked workspace tests passed. See target/p34-test.log. Full replay and capture follow at P36.

## 20 December 2026 | P33 Household needs and migration

P > Households shows the latest live midnight review. Actual meals, road access, savings, a staffed local clinic and school, and evenings out affect happiness and weekly confidence. Willing households can welcome a newcomer. Host grants pay 40 crowns on successful arrival. After three strained reviews an unemployed guest can leave at weekly review. Check Migration and Mutual aid to adjust existing policies. Historical projection holds household needs still.

Strict Clippy and 199 locked workspace tests passed. See target/p33-test.log. Full replay and capture follow at P36.

## 20 December 2026 | P32 Work shifts and evenings out

In P > Journals follow a resident or change the city between six and eight hour shifts. Starts rotate between 06:00, 08:00 and 10:00. Farm attendance earns extra meals every four ticks while storage permits. Baseline production and services still run on assigned staffing. Shopping takes priority. Fed residents can visit a connected market from 16:00 on short shifts or 18:00 on regular shifts and head home at 21:00. Inspect shows their current activity. Projection holds street time.

Strict Clippy and 197 locked workspace tests passed. See target/p32-test.log. Full replay and capture follow at P36.

## 20 December 2026 | P31 Food supply and market relief

Started on main at game 7cbb33e and items 284acc4. In Alder Vale open L > Food or click a missed meals alert. Visit short homes and inspect supply, routes and baskets. Leave local supply in charge or authorize up to 24 or 96 meals after each serving. Orders use the treasury and staffed markets. During a relief round shoppers take only what their families need for the next meal. The paired village test saw missed meals with local supply alone and none with relief. It checked deterministic restore, food conservation and midnight posting. A separate test covers a severed road, a five-crown budget and paused synchronization. See lantern_food.png and Alder-Vale.md. Prices and caps are initial tuning. Imports enter market stock directly without foreign wagons. Historical projection holds street meals still. Start fresh with this build.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 196 tests, replay and 161 PNG captures passed. Verified target/reviews/20261220-125448-178.zip and its report. Human acceptance remains open.

## 20 December 2026 | P30 Retiling after inheritance

Started on main at game 95fa598 and items 74b3343. The PDF page 13 variation check uses the P29 cottage after 31 projected years. The first patch hid behind the dormer. The revised courses appear on the outer slope. Surface cottage parcels with an ID divisible by three show fresh tiles after a deed passes to an heir. H > Households reports the acquisition day. This is cosmetic and adds no cost or new management task. The 24 added vertices leave the original cottage intact. Replayed the camera control logic with a test harness. Run scripts/Compare-Art.ps1 -Review 20261220-122106-439 -Baseline 20261220-112653-431 for twenty comparisons with all ten original plates and the village sequence. Verified all 77 embedded images byte for byte. See the village review sheet above for remaining work.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 193 tests, replay and 160 PNG captures passed. Verified target/reviews/20261220-122106-439.zip and its report. Human acceptance remains open.

## 20 December 2026 | P29 The garden cottage journey

Started on main at game 06f4e8d and items 8ebc750. Pages 4 and 13 ask for a repeatable village journey. Compare vale_hill, vale_walk00 through vale_walk19 and vale_return. The first close framing cropped the roof and path. After two revisions the final approach includes the chimney cap and front gate. Verified a route from the crossing and the same entrance after restoring the city. The 20-frame gallery sequence moves the camera with the simulation held. Dusk changes lighting only.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 191 tests, replay and 159 PNG captures passed. Verified target/reviews/20261220-121329-057.zip and its report. Human acceptance remains open.

## 20 December 2026 | P28 Lantern light and living faces

Started on main at game 783f3d3 and items fe467c5. Compared vale_lanterns with the previous build and page 10. Amber spill reaches the opposite curb, people pick up nearby light and paving reflects the lamps at grazing angles. Window light stays local. Check diamond panes in vale_faces with the painted market on page 7. Residents blink on individual cycles and shift gaze and expression. Widened the stronghold view for more clearance above the flag.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 190 tests, replay and 137 PNG captures passed. Verified target/reviews/20261220-120401-616.zip and its report. Human acceptance remains open.

## 20 December 2026 | P27 Citadel cliffs and country lanes

Started on main at game a9ee407 and items 9b083a9. Compared vale_spires and vale_capital with pages 9 and 3, then lantern_cargo against P26. The inner citadel stands above the moat on a stone terrace. Stairs meet the street-level gate. Guards have crested helms, grips and shields. Ruts follow the 16 possible dirt lane connections. The simulation still routes on cells. The painted cliff extends beyond the site and the painted roads have longer curves.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 188 tests, replay and 137 PNG captures passed. Verified target/reviews/20261220-120100-887.zip and its report. Human acceptance remains open.

## 20 December 2026 | P26 Customs at street level

Started on main at game 312c24f and items 47f5fef. Compare lantern_cargo with page 7. A porter carrying a bound pack stands by a spoked cart at the actual depot. The wagon follows the cargo ledger and sheds its sacks on unloading. Customs gates turn to span the road. Lanterns and baskets follow the relaxed hand on stationary residents. The cast moves between simulation stops and does not yet mime individual exchanges.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 186 tests, replay and 137 PNG captures passed. Verified target/reviews/20261220-115617-635.zip and its report. Human acceptance remains open.

## 20 December 2026 | P25 Blossoms and working wharves

Started on main at game e7f43cd and items 0f32d24. Compared free_boughs, creator_quay and vale_court against pages 6 to 8. Five-petal flowers replace cones on canopy parcels. Ferry foam follows speed and settles at the landings. Stacked cargo, cloth rolls and customs flags use free dock rows. Individual fruit uses rounded normals. The navigable channel remains narrow compared with the painted harbor.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 184 tests, replay and 136 PNG captures passed. Verified target/reviews/20261220-115156-598.zip and its report. Human acceptance remains open.

## 20 December 2026 | P24 High gardens and foundry walks

Started on main at game 66b1b29 and items bf8afd4. Compared free_copperdeep and free_boughs with pages 5 and 6. Copperdeep has a lit foundry gallery above its northern arcade. Tall trees carry lookout rings in clear areas, with smaller branching trees in deep home gardens. Removed duplicate rear planters to keep the original vertex ceiling. The paired garden beds still showed repeated cones. Grass highlights are softer in vale_pasture.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 182 tests, replay and 136 PNG captures passed. Verified target/reviews/20261220-114740-905.zip and its report. Human acceptance remains open.

## 20 December 2026 | P23 Village faces and painted stone

Started on main at game 3f0bfbe and items dbeb6fc. Compared vale_faces, vale_gables, vale_capital and vale_pasture with P22 and pages 3, 4 and 7. Added rounded stone courses, reflected daylight, glazed roof details, curved caps and chimneys, varied eye and brow shapes, hair, tailoring and individual crop heads. Close grass highlights looked too strong in the first review.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 181 tests, replay and 136 PNG captures passed. Verified target/reviews/20261220-114343-111.zip and its report. Human acceptance remains open.

## 20 December 2026 | P22 Grazing fields in Alder Vale

Started on main at game ce1db8d and items a54ac43. Y visits the closest developed surface farm measuring at least 3 by 3. Cattle and sheep graze beside crops. This is visual detail with no effect on food or staffing. The first screenshot exposed a hidden farm, so the camera now keeps the targeted field visible. The regression test uses actual renderer occlusion. Compare vale_pasture with page 4 and vale_faces with page 7. Open target/reviews/20261220-112653-431-art-review.html or run scripts/Compare-Art.ps1 -Review 20261220-112653-431 -Baseline 20261220-110449-525. Checked all 39 embedded images against the originals. Further review should focus on rigid crop rows, building spacing, painterly material detail, facial expression, crowd variety and rolling streets.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 179 tests, replay and 136 PNG captures passed. Verified target/reviews/20261220-112653-431.zip and its report. Human acceptance remains open.

## 20 December 2026 | P21 Soft light and orchard detail

Started on main at game 9996844 and items fde1fe3. Compare vale_faces and vale_gables with the previous milestone. Smooth surface directions now shade faces, clothing and orchard foliage. Packing directions into tagged color channels preserves the six-float mesh format. Verify both the rotated and mirrored cases before changing vertex decoding. Compare-Art now includes 13 views. Checked all 37 gallery images against the source artwork, current captures and P17.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 177 tests, replay and 135 PNG captures passed. Verified target/reviews/20261220-112146-770.zip and its report. Human acceptance remains open.

## 20 December 2026 | P20 Residents at street level

Started on main at game d42b519 and items c16b15a. Press U near a street to frame an actual resident in their current position. The city clock keeps running if already playing. Zoom in for faces and clothing. The first still frame caught a raised boot on a stationary resident. Idle poses now keep both feet grounded and animate separate gestures. Compare vale_faces and vale_ride with pages 7 and 11.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 176 tests, replay and 135 PNG captures passed. Verified target/reviews/20261220-111802-157.zip and its report. Human acceptance remains open.

## 20 December 2026 | P19 Gabled streets and orchard courts

Started on main at game c5fa90f and items fbaf5fc. Compare vale_gables, vale_mill and vale_market against pages 3, 4 and 7. Street homes use offset wings, dormers, swept eaves, entrance arches and flower boxes. Orchard trees carry layered sprays. The home test now covers 96 variants within the existing vertex limit.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 173 tests, replay and 134 PNG captures passed. Verified target/reviews/20261220-111403-440.zip and its report. Human acceptance remains open.

## 20 December 2026 | P18 Rolling terrain and branching woodland

Started on main at game d111cbe and items ae12284. Compare vale_capital, vale_plan and vale_overlook with P17 and pages 3, 4 and 12. Slopes now reach into the playable map. Building and planting level their sites without new tools. The surface camera and picking ray sample the same triangle heights as the land. Fewer hidden flower faces and simpler outer tree crowns kept the original woodland budget.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 173 tests, replay and 133 PNG captures passed. Verified target/reviews/20261220-111125-324.zip and its report. Human acceptance remains open.

## 20 December 2026 | P17 River vegetation and light

Started on main at game a70becc and items 80fbb81. Compared the final landscape, gate flowers, sky, lantern court and neighborhood captures against the previous build. The first foliage pass failed the 1,250,000 vertex limit. Concentrating folded foliage along the river restored the existing budget. Open target/reviews/20261220-110449-525-art-review.html for ten pairs and four earlier views. Verified all 24 embedded images byte for byte. The native orbit median was 2.8403 ms over 64 synchronized samples on this machine. Review performance during live play separately.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 171 tests, replay and 133 PNG captures passed. Verified target/reviews/20261220-110449-525.zip and its report. Human acceptance remains open.

## 20 December 2026 | P16 Mounted streets and the ferry quay

Started on main at game 98175a1 and items 10124e8. Use N on a connected surface road. Left and right request turns, up cancels, Space stops or starts the horse, and Esc returns. The simulation keeps its previous clock setting. Stone crossings add a gate when clear. The Last Ferry adds the working cargo boat, crane and lighthouse when there is room. Compare vale_ride and creator_quay against pages 11 and 8. Run scripts/Compare-Art.ps1 -Review 20261220-110044-271 -Baseline 20261220-101747-679 to recreate the local gallery. Omit -Baseline on machines without P10. Confirmed all 24 embedded PNGs match their source bytes.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 171 tests, replay and 133 PNG captures passed. Verified target/reviews/20261220-110044-271.zip and its report. Human acceptance remains open.

## 20 December 2026 | P15 Copperdeep and the elven canopy

Started on main at game f4b2313 and items 7043217. Compare free_copperdeep and free_boughs with pages 5 and 6. Use F7 and F8 in the same Free Build city. Mine lifts gain a copper wheel. Decks have branching supports and gold vine rails. Homes change architecture with their level. The reference has more vertical streets and varied platforms. Fixed an overhanging lift trim and reduced hidden flower vertices before verification.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 167 tests, replay and 131 PNG captures passed. Verified target/reviews/20261220-105453-532.zip and its report. Human acceptance remains open.

## 20 December 2026 | P14 Blue spires and the farming village

Started on main at game fcb31e2 and items 2c88372. Compare vale_capital, vale_moonbridge, vale_spires and vale_mill with pages 3 and 4. New town views use real estate placements and the immersive camera. Amber lamps replaced bright cyan markers on bridges after the first review. M visits a mill. The terrain remains flatter than the painted capital.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 163 tests, replay and 129 PNG captures passed. Verified target/reviews/20261220-105024-311.zip and its report. Human acceptance remains open.

## 20 December 2026 | P13 Illustrated tools and road planning

Started on main at game 226c8a1 and items f5c3df8. Compare vale_plan against PDF page 12. The road tray previews both buildable surfaces. Drag to see dashed frontage, route edges, endpoints and the actual tile count and crown quote beside the cursor. The base bar retains the total and cancellation hints. Road construction still follows the tile grid.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 161 tests, replay and 125 PNG captures passed. Verified target/reviews/20261220-104600-433.zip and its report. Human acceptance remains open.

## 20 December 2026 | P12 Market square and lantern light

Started on main at game 75214ae and items 52eb9c8. Develop a second commercial property with at least 2x2 cells on the same road network to create a fountain court. Press Z to visit the nearest square on your level. V hides controls and R resets. Compare vale_court and vale_festival with pages 7 and 10. I moved hanging lamps to the rear of the court and refined the approach after a post obscured the fountain. The jets, pennants and light cast by buildings are part of live play.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 161 tests, replay and 125 PNG captures passed. Verified target/reviews/20261220-104256-429.zip and its report. Human acceptance remains open.

## 20 December 2026 | P11 Street life and river valley

Started on main at game ddc99f3 and items 724d6e5. Against Art Direction pages 3, 4 and 7 the first capture showed a rigid row of idle people, bare banks and white peaks obscuring the sky. The second pass grouped actual residents by frontage, lowered the ridge and planted both banks. Compare vale_market, vale_banks and vale_lane. Middle drag now allows an eye-level street angle. Occlusion at corners uses scene depth. Soft geometry and painterly detail still need comparison in play.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 156 tests, replay and 123 PNG captures passed. Verified target/reviews/20261220-103511-357.zip and its report. Human acceptance remains open.

## 20 December 2026 | P10 Resident histories and regional diplomacy

Started on main at game d2daa83 and items 4b2f346. Open P > Journals after midnight to inspect individual memories, food sharing and friendships or follow a resident. P > Diplomacy offers simultaneous agreements, counteroffers, disputes and arbitration with three states. FO-LANDC sessions use Meadow-v12. The 10,000-person trial saved and replayed 10,000 journal pages at midnight in a 5,060,888-byte save. The measured midnight tick took 15.25 ms. The separate 96-tick movement benchmark recorded a 4.90 ms median and 5.52 ms p95 after indexing staffed jobs. The RTX 4090 native 4K offscreen orbit recorded 1.20 ms median and 3.24 ms p95. Gameplay balance, player acceptance of the art and live display pacing remain open.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 154 tests, replay and 120 PNG captures passed. Verified target/reviews/20261220-101747-679.zip and its report. Human acceptance remains open.

## 20 December 2026 | P9 Studies wonders and city records

Started on main at game f3e1d05 and items afeaf6e. O > Further study adds six fields. Pledges can run concurrently and grant titles. A temple hosts the Hanging Gardens, a guild the Hall of Guilds and an academy the Moon Observatory. Studies and wonders change service capacity and record honors in history. Compare the last twelve manually saved snapshots in City records across local cities. See vale_legacy.png and legacy-check.json.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 148 tests, replay and 117 PNG captures passed. Verified target/reviews/20261220-101419-239.zip and its report. Human acceptance remains open.

## 20 December 2026 | P8 Civic landmarks and service coverage

Started on main at game f4c063e and items 27be8c6. See vale_landmarks.png for the full set of staffed civic sites. A separate 1,252-resident trial measures each specialty against eligible demand and available staffing. Operating costs fell from 55 to 42 crowns per day when funding fell to 75 percent. The library lost service after road removal and recovered when reconnected. See services-check.json.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 142 tests, replay and 116 PNG captures passed. Verified target/reviews/20261220-101130-553.zip and its report. Human acceptance remains open.

## 20 December 2026 | P7 Banking and financial recovery

Started on main at game dc68573 and items a19d781. Open F > Bank & property and select a home or firm. Switch lenders, take out or settle credit, buy a private firm or sell to a household. Watch the flow of profits and losses. The 30-day forecast extrapolates current net income less arrears. Restructure at 1500 unpaid crowns, request aid and restore credit. See banking-check.json and vale_banking.png.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 140 tests, replay and 115 PNG captures passed. Verified target/reviews/20261220-100644-245.zip and its report. Human acceptance remains open.

## 20 December 2026 | P6 Illustrated streets and native rendering

Started on main at game bf00f89 and items 05248d1. Compare vale_overlook, vale_plan, vale_lane, vale_evening and vale_dusk. The channel is recessed, the build plane stays level and new landmarks include arched crossings, trees, dormers and shutters. Residents, carts, icons, stone paving, clay courses, sky shading and lamp spill have richer detail. Set OBSERVER_NATIVE=1 before launching to bypass scene scaling. Native orbit rendered 64 measured frames at 3840 x 2160 on RTX 4090 with median 1.04 ms and p95 2.49 ms. This synchronized offscreen test excludes presentation, input, and simulation time. Live performance and comparison to the illustrated PDF remain human checks.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 137 tests, replay and 114 PNG captures passed. Verified target/reviews/20261220-100432-244.zip and its report. Human acceptance remains open.

## 20 December 2026 | P5 Households and civic life

Started on main at game c4686c4 and items 29499b3. Open Council with P and click a home after the first week. Change charter, vote, offer training, toggle mutual aid or regulate migration. Workers can change jobs, strike or move from Haven. Opt-in disputes affect trade and migration. Skills and friendships belong to households. Historical projection holds street movement and jobs fixed and batches household reviews annually after day 120. See society-check.json and vale_society.png. Start fresh with FO-LANDB and Meadow-v11.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 135 tests, replay and 113 PNG captures passed. Verified target/reviews/20261220-093550-899.zip and its report. Human acceptance remains open.

## 20 December 2026 | P4 Goals and civilization progression

Started on main at game bb3c37f and items a93c976. Open Goals with O. Optional petitions offer advice and rewards. Direct study, fund discoveries and sponsor the Great Forge. Honors tracks happiness, prestige and dated achievements. Rankings compares district coverage and lets you record one local score for future cities. The replay completed a petition on day 5 and finished the wonder in historical projection. See vale_ambitions.png and ambitions-check.json.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 131 tests, replay and 112 PNG captures passed. Verified target/reviews/20261220-093220-162.zip and its report. Human acceptance remains open.

## 20 December 2026 | P3 Specialized buildings and services

Started on main at game b393e93 and items e729deb. Civic > More services opens thirteen individually sited facilities with construction costs and upkeep. Placement reserves only the footprint on open or unclaimed land. An adjacent road enables autonomous construction and hiring. Inspect a facility for served demand, local access and staffing. The services trial disconnects and restores a library and checks reserve food conservation separately. The automated report passed. Opening a screenshot during compression locked the PNG, so the ZIP was repacked from the completed review directory and checked separately.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 128 tests, replay and 111 PNG captures passed. Verified target/reviews/20261220-092722-521.zip and its report. Human acceptance remains open.

## 20 December 2026 | P2 Treasury and city management

Started on main at game 7209621 and items b66e51a. Open Treasury with F or click the balance. Start with 20,000 crowns or select unlimited funds. Road drags quote the changed cells. Public site costs, taxes, funding, borrowing, bonds, wages, private property accounts, hardship and relief run in Free Build. Click a home or firm with Treasury open to inspect its accounts after midnight. Daily postings include customs. Projections batch up to 30 days after day 120. See finance-check.json and vale_finance.png. Fresh FO-LANDD sessions use Meadow-v10. Pricing and fiscal policy are initial tuning.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 122 tests, replay and 110 PNG captures passed. Verified target/reviews/20261220-092423-204.zip and its report. Human acceptance remains open.

## 20 December 2026 | P1 Graphics and interface

Started on main at game a7802b9 and items f88f938. Use the bottom tool belt in Free Build. City opens L streets, C defense, H history and J creator. Select Inspect and click a site for details. The new preview render path adds varied architecture, roads, lighting, river crossings and seasonal foliage colors. The 4K path composites a native interface over a scene capped at 1440p equivalent. See vale_overlook, vale_lane, vale_dusk and vale_plan. The river yields to construction, hills surround the flat placement grid and the art remains stylized. Static captures do not measure interactive FPS or establish full PDF parity.

Ran cargo fmt, locked release builds and scripts/Verify.ps1. Strict Clippy, 119 tests, replay and 109 PNG captures passed. Verified target/reviews/20261220-092046-150.zip and its report. Human acceptance remains open.

## 19 December 2026 | Creator and release readiness F01 through F06

Started from game main f3d8331 and items main 737ce9a. Game changes cover sim/src/meadow.rs and meadow/{creator,exchange,book,generations}, preview/src/ford/meadow/{mod,studio,access,panel,view}, GPU and shader, runner, Play.cmd, scripts/Verify.ps1 and player guides. Updated items docs/observer/CONTENT.md. Integrated Ferry into Alder Vale. Default rule uses two bank districts, a three-day reserve and 90 consecutive days. The template shows a crossing over clear space. Custom banks show markers. The water is a visual representation of the link. The rule editor is limited to the supply, timer and title chain. Local packages use a generic credit and a single bundled asset kit. The guide alone has a German layout. History uses projections as described in Generations.md.

Ran cargo fmt --all, cargo build --release --locked -p observer-preview -p observer-runner and scripts/Verify.ps1. Final review 20261219-141302-993 passed strict Clippy, 115 tests, replay, 105 PNG captures and route targets. Inspected the new panels and checked ZIP CRCs for E and F. A 43,200-tick trial with 12 verified reloads ran in 1,179 ms. V12 injected interruptions and storage exhaustion before replacement. V13 rejected a cycle and retired a day-89 interval before awarding on the replacement interval. V15 used the silent keyboard opening, grayscale and immersive return. Checked a second local city importing the package, earning the title and producing Chronicle.html. Chrome virtual time yielded only a header. A real-time headless Chrome check exercised page seeking and playback and decoded a five-page 960 by 360 WebM of 23,819 bytes. No external sharing. Local review build only. Outstanding human and hardware checks above.

## 19 December 2026 | Generations E01 through E06

Resumed game main 4446994 and items main 8f70d6b. The owner now requests tested milestone commits on main without pushing. Added lineage, realms, evidence, generations and independent mine excavation in sim/src/meadow, H panels in preview/src/ford/meadow, GPU captures, runner, verification and guides. Updated sibling CONTENT. Ran cargo fmt, locked release build and scripts/Verify.ps1 including strict Clippy, 105 tests, replay and graphics. All passed and route targets met. Checked the household view. The mine archive stopped at the day 9 wedding and excluded later facts on fork. See the evidence above. Projections use historical records and a frozen local scene. Human gameplay review remains open.

## 19 December 2026 | Specialty castles and simulation priority

Continued the uncommitted Breach work directly on main. Game D:/data/github/fantasysim-game at b36787348df954fe632c79e7634f2b9481619237 was one commit ahead. Items D:/data/github/fantasysim-items at 0fb9836382e20cee594606bafd44572668ab9c96. Preserved existing changes. Unrelated prompts edits in items were left alone. No branching, commits or pushes.

Game changes in this pass cover sim/src/meadow.rs and meadow/{estates,castle,customs,defense,breach_trial}.rs, preview/src/ford/meadow/{mod,view,keep_view,breach,panel}.rs, scripts/Verify.ps1, README, START-HERE, Alder-Vale, Lantern-Street, Three-Neighborhoods, The-Breach and docs/observer/{PLAN,TASKS}. Items changes cover docs/observer/CONTENT.md and the live Requirements, GDD, Development Roadmap, Simulation Design, Data Architecture, TDD, User Interface Design and Procedural Asset Generation under 2026/Requirements. The feasibility snapshot and archives remain historical.

Ran cargo fmt --all, cargo build --release --locked -p observer-preview -p observer-runner and powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/Verify.ps1. Full run 20261219-132737-109 passed build, formatting, strict Clippy, 98 tests, replay, 99 screenshots and ZIP integrity. Route targets met. No skipped stages. Reviewed the new palette, cutaway, three castle profiles, staffing and response. One-click sites replace unclaimed zoning, wait for roads and start automatically. Erase and undo include the whole property. Tests cover six distinct workers, offscreen patrol parity, staffing after a road cut and recovery, automatic response selection, shelter and stock consumption.

Trial choices include 3×3, 5×5 and 7×7 surface sites. Gates are entrances to complete properties. Internal pieces remain in the engine for geometry, materials and isolated regression checks. Only the specialty catalog is player-facing. Workers come from the connected district after existing jobs. A staffed castle can select drill locations automatically when the player starts a response without waypoints. Threats stay off by default. AV15–16 guide future features and do not claim all existing tools already run automatically.

## 19 December 2026 | D01–D06 The Breach

Both main working trees began clean. Game D:/data/github/fantasysim-game at b36787348df954fe632c79e7634f2b9481619237 was already one commit ahead. Items D:/data/github/fantasysim-items at 0fb9836382e20cee594606bafd44572668ab9c96. No branches, commits or pushes created.

Game changes cover README, START-HERE, Alder-Vale, Three-Neighborhoods, Lantern-Street, The-Breach, docs/observer/PLAN and TASKS, Play.cmd, scripts/Verify.ps1, sim/src/meadow.rs and meadow/{castle,expedition,defense,breach_trial,strata,street,utilities,customs,economy}.rs, preview/src/gpu.rs and ford/meadow/{mod,panel,view,breach,keep_view}.rs and runner/src/main.rs. Items changes cover docs/observer/CONTENT.md and 2026/Requirements/Fantasy_City_Builder_Requirements_v0.1.md.

Ran cargo fmt --all, cargo build --release --locked -p observer-preview -p observer-runner and powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/Verify.ps1. Full run 20261219-073553-620 passed format, build, strict Clippy, 92 tests, replay, 99 captures and ZIP integrity. No verification stages skipped. Route result was route targets met. Reviewed the castle exterior, blueprint, upper floor cutaway, party and evacuation.

The gate test links four mined stone to a new wall, stops a supply cart at a closed gate, reloads and reopens. V08 compares an on-camera party to restored offscreen play at 4x while building on the surface. Peaceful and armed variants use the same site. V09 covers revival on the last eligible tick, the alternative 40-crown estate, and reload during probate. The response uses a local roster, two arrivals per tile each tick, a dedicated cart and commander priorities.

Trial scope includes four-tick parallel construction with local fallback material, two castle floors, one survey and guild, one habitat, optional threats off by default and a local strategic pressure model. Rooms provide access and shelter. Supply stock is a dedicated quartermaster account. Keep the existing clock and city authoritative. Do not treat automated checks as player acceptance.

## 19 December 2026 | C01–C08 Lantern Street

Both main working trees started clean. Game D:/data/github/fantasysim-game at 160738389bed68bd82e7f27c2be8903a5d12207e. Items D:/data/github/fantasysim-items at 6c84df6ddacca2deb797009c28266b4fdc90ae51. No branch changes, commits or pushes.

Changed game Play.cmd, README, START-HERE, Alder-Vale, Three-Neighborhoods, Lantern-Street, docs/observer/PLAN and TASKS, sim/src/meadow.rs and meadow/{street,customs,utilities,lantern_trial,economy,strata}.rs, preview/src/{main,gpu}.rs, preview/src/ford/meadow/{mod,view,panel,lantern,street_view}.rs, runner/src/main.rs and scripts/Verify.ps1. Items changed 2026/Requirements/Fantasy_City_Builder_Requirements_v0.1.md and docs/observer/CONTENT.md.

Ran cargo fmt --all, cargo build --release --locked -p observer-preview -p observer-runner and powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/Verify.ps1. Full build, formatting, strict Clippy, 80 tests, replay, 94 screenshots and ZIP integrity passed in 20261219-071109-660. Route performance result was route targets met. No verification stages skipped. Review the four Lantern Street captures alongside the guide.

V05 paid once, with 2 crowns to the guild and 9 to the treasury. The detour delivered eight crates and left four at the depot. Four replay boundaries cover assessment, payment, unload and partial sale including camera and speed changes. Separate tests exercise interruption, border closure, lost shop, forge transfer and repeat entry. V07 reconciled water, funded lift descent and exercised three stored intervals against the 7-unit shortfall. Storms default off. Simulation p95 per tick in milliseconds was 0.715 at 256 residents, 1.338 at 1,000 and 16.963 at 10,000. All matched after reloading. The benchmark uses local streets and a Copperdeep contract over 96 ticks. It does not measure rendering or establish a supported city limit.

Trial decisions include a single shared market schedule, one disabled flour wagon per city, whole-tile verge reservations, one active merchant wagon, one forge contract, pedestrian district mains and fixed optional storm windows. Copperdeep is represented by shipment and financial records. The on-map route starts at the player gate. Trade tools and flour use different ledgers. Keep tuning and human acceptance separate from replay success.

## 19 December 2026 | One layered Free Build city

Both main trees began clean. Game D:/data/github/fantasysim-game at 44182d0ad2dfe931f1b99fa63e54cb130c43ec55. Items D:/data/github/fantasysim-items at 9778ecac5479107af43adf2ad4b4606aa4091c56. No branching, commits or pushes. Changed game docs README, START-HERE, Three-Neighborhoods, Alder-Vale and docs/observer/{PLAN,TASKS}, sim/src/heights/land.rs, meadow.rs and meadow/{strata,parcel,economy,free_trial}.rs, preview/src/{main,gpu}.rs, ford/meadow/{grounds,heights_view,mod,panel,view}.rs, runner/src/main.rs and scripts/Verify.ps1. Items changed docs/observer/CONTENT.md and 2026/Requirements/Fantasy_City_Builder_Requirements_v0.1.md.

Ran locked release build and full scripts/Verify.ps1 per START-HERE. Format, build, strict Clippy, 70 tests, replay, 90 captures and ZIP integrity passed. Reviewed all four level views. Seed 46 trial grew 38 surface, 30 mine, 44 canopy and 36 loft residents. Received 262 meals. Tests cover mixed-level travel, independent stairs and lifts, held freight, single recovery receipt, undo, protected foundations, tree naming, ore accounting, level picking and current save replay.

The same 96 by 96 addresses exist on each level. Horizontal coordinates use id modulo PLANE, while SIZE is now the four-level sentinel. Planning, household policy, service demand, clock and ledger live in the meadow world. Timber supports and deck anchors are automatic. Lower levels use simplified context scenery. Prepared caravan streaming, ride tour and worn shortcut checks remain fixture-only. Rates, policy defaults and visuals are trial choices. No backward save conversion.

## 19 December 2026 | Three Neighborhoods

Both main trees started clean. Game D:/data/github/fantasysim-game at 59c874c6dd8f34a37d0b62659bf88a9f3d5475b0. Items D:/data/github/fantasysim-items at c267288731fac77856028f50649f72b7db06977e. Edits remain local. Game paths include sim/src/{lib,heights}.rs, heights/{land,travel}.rs, preview/src/{main,gpu}.rs, view.wgsl, ford/meadow/{mod,panel,district,heights_view}.rs, runner/src/main.rs, scripts/Verify.ps1, Play.cmd, README, START-HERE, Alder-Vale, Three-Neighborhoods and docs/observer/{PLAN,TASKS}.md. Items docs/observer/CONTENT.md documents the scenario. No fixture schema, lockfile or design requirements changed.

Release build and full scripts/Verify.ps1 per START-HERE passed format, build, strict lint, 58 tests, replay and 86 images with no skipped steps. RTX 4090 Vulkan. Existing route targets met. V02 wrapped the caravan with one admission and evicted the departure cell. V03 isolated canopy access while preserving leases and freight. The independent lift returned four held crates. B06 compared 24 and 1,000 people after a stair outage and reload. Respectively 73 and 437 microseconds to load, 43 and 5,122 microseconds for 256 simulation ticks. Both completed seven worker circuits, four caravan crossings and 148 delivered crates. Larger run counted 30,338 local walks. These are headless timings, not frame latency.

The F4 scenario uses fixed worker and cargo lines, a repeating ore source, two household bids and one policy per level. Only the caravan corridor uses a rolling streamed window. The broader map stays resident. Local errands are short and at most four local figures draw per tile. Tree input is limited to 18 ASCII letters, digits, spaces, apostrophes and hyphens. Further Free Build integration, general routing, tuning and policy expansion require design review.

## 19 December 2026 | Civic placement playtest

Owner requested clinics and schools over existing marked layouts. AV07 now permits direct replacement across mixed unclaimed zones. Planning before roads is allowed, with construction waiting for a road at the highlighted gate. Protect claimed yards, projects, buildings and roads. Undo restores the exact prior zoning. Next observation is to try the paused residential block from the playtest. Gate A remains open.

Updated game sim/src/meadow/{parcel,trial}.rs, preview/src/ford/meadow/{mod,panel,view}.rs, Alder-Vale.md, PLAN and TASKS plus items Requirements v0.1 AV07 and CONTENT. Same roots and revisions as below. Rebuilt release and repeated Verify.ps1. All 50 tests, strict lint, replay and 80 captures passed. Inspected working_plan.png after placing both services on residential paint. See target/reviews/20261219-055513-573.zip. The previous running binary was renamed under ignored target/release to avoid closing the player's game.

## 19 December 2026 | Working Neighborhood implementation

Both roots began clean on main. Game D:/data/github/fantasysim-game at fa231260cafd2f4e9c3d6b59700aede2a0f10e51. Items D:/data/github/fantasysim-items at 03bd9dc35cb4f60c1472882839d5b8d7644f41b8. Local edits remain uncommitted. No branch or publication. Rustup installed via WinGet with stable Rust and Cargo 1.100.1 and existing MSVC tools.

Game changes cover Play.cmd, Alder-Vale.md, docs/observer/{PLAN,TASKS}.md, content/src/lib.rs, sim/src/meadow.rs and meadow/{parcel,economy,trial}.rs, runner/src/main.rs, preview/src/gpu.rs and ford/meadow/{mod,panel,view,grounds,review}.rs and scripts/Verify.ps1. Items changes cover fixtures/observer/v1/terrain.json and docs/observer/CONTENT.md. Existing live requirements still govern. The current loader validates the supported specialty bindings. Keep the matching fixture with the viewer. No changes to manifests, lockfile or protected source assets.

Ran cargo build --release --locked -p observer-preview -p observer-runner and powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\Verify.ps1. Source format, build, strict Clippy, 48 tests, runner and graphics passed with no skipped steps. 80 PNGs. Reviewed working_plan, worker, shopping, freight, closure and supplied. Adjusted framing, shopper pickup, idle crowds and local shortage explanations after the first run. HUD distinguishes staffing, pending work, capacity and additional demand. Retain human review of overlap at crossings, selection and close-up cutaway.

Seed 46, 194 residents including 28 isolated. A 12-meal consignment stayed on the cart for 100 ticks, survived restore in 194 microseconds and arrived exactly once after 12 ticks (351 microseconds of recovery simulation including reconnection). At tick 346 the ledger conserved 194 starter meals plus 427 produced, with 300 received, 289 eaten and 39 harvester repairs. Replay CRC 1489774712. Tests compare paused and rotating 1×, 4× and 12× crossing runs with headless simulation, reload 125 consecutive states and check occupied-property undo and redo. Canceling an unpicked reservation releases it. Demolition of a loaded endpoint records a loss.

AV10 ran 24 samples per condition at 1920×1080 on RTX 4090 Vulkan driver 610.88. The source-built Properties baseline is instrumented separately under target/properties-source/av10. Times below are p95 microseconds in frame / preview / commit / simulation order. See raw JSON for slow samples. Run-to-run variation prevents attributing all differences to this change.

| Residents | Speed | Properties | Working Neighborhood |
| --- | --- | --- | --- |
| 0 | paused | 875 / 1222 / 9016 / 0 | 462 / 361 / 5129 / 0 |
| 0 | 1× | 2099 / 1057 / 8097 / 0 | 1674 / 316 / 4895 / 1 |
| 0 | 12× | 2481 / 869 / 8289 / 0 | 1449 / 258 / 5166 / 3 |
| 194 | paused | 813 / 1194 / 12298 / 0 | 522 / 407 / 7787 / 0 |
| 194 | 1× | 2250 / 605 / 12283 / 24 | 1606 / 289 / 8110 / 63 |
| 194 | 12× | 2588 / 883 / 14499 / 50 | 1941 / 690 / 8321 / 164 |

Worst populated frame, preview and commit across these samples were 2078, 711 and 9032 microseconds. The older Living Village route also met its targets. East Ford A01–08 retained separate pending action, optional expedition, junction, claims, custody, A06 sale/cancellation, tracking and 100-resident recovery checks (city.json, 30 imported, 90 meals, 1707 microseconds load). V01 independent replay, V04 split and sale and V06 single stair remain scoped fixtures. X01 captures, X02 replay, X03 storage, X04 permissions and X05 scale trials remain separate from full-city acceptance. No general multi-layer city, parallel world writer or large-city throughput claim. Keep G12 conditional.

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

## Windows standalone launch

fantasysim-game builds fantasy-observer.exe with the default terrain embedded from
../fantasysim-items/fixtures/observer/v1/terrain.json. The sibling repository was unchanged.
Run the executable directly with no arguments.
Explicit terrain paths remain available for development. The Windows release opened from
a separate working directory with only the EXE staged. Four content tests passed and
--metro-check matched at 11,376 residents. Clean-machine testing remains open.
