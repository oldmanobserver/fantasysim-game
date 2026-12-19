# Phase 0 tracker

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
