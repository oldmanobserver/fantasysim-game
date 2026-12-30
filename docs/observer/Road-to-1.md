# Alder Vale release audit

Compared GDD v0.2 sections 1–14, current Requirements section 2, the simulation validation scenarios and Roadmap sections 13–15 with the December 20 main build a559e9a. AV14–16 supersede manual castles. Fresh starts follow AV11. This audit distinguishes a working path from proof of every design detail.

## Desktop implementation audit | 30 December 2026

Game c0fc889 and design 27b6544 before synchronization. The following comparison supersedes the older snapshots below. Each row identifies a working path and the next acceptance check. No percentage or release sign-off follows from feature presence. Follow AV11 for current-build saves and AV14-16 for simulation priorities.

| GDD | Implemented path and evidence | Remaining review |
| --- | --- | --- |
| 1 Vision | Paused funded Alder Vale, resident-led work and optional strategic policies in [First session](../../Playtest.md) | Observe an unaided player reach a first local meal and explain it |
| 2 World | Layered plots, Haven and Copperdeep, connected registry and frontier sites in sim/src/meadow/connected | Switching maps still uses the Atlas. Test more terrain and continuous routes across regions |
| 3 Roads | Cart access, works and repairs in sim/tests/roadworks.rs | Diagnose a closure without coaching and reroute freight |
| 4 Zoning | Multi-cell frontage and land rules in meadow/zoning.rs and parcel.rs | Test dense competing land uses and stacked entrances |
| 5 Development | Residential wear and reuse, shop investment and district discounts in finance/residential.rs and enterprises.rs | Observe repeated turnover under scarce frontage, including regional styles |
| 6 People | Household wealth, housing, careers, inheritance and migration in society and connected/migration.rs | Track multigeneration moves and affordability under heavy demand |
| 7 Economy | Wages, industry, prices, crisis relief and cooperatives in finance and connected/mutual.rs | Stress fiscal reserves and cooperative survival across multiple crises |
| 8 Logistics | Seven goods, market gates and standing orders in connected/trade.rs and [commerce review](Connected-Realms-Review.md) | Reconcile the return report with receipts across six diverse towns |
| 9 Services | Lift reserve, mana, water and repairs in Lantern Street and R16 | Verify independent diagnosis of a multi-service outage |
| 10 Government | Civic associations compete for grants, sponsor construction and establish festival traditions alongside local governors and connected household mandates. The three-town replay in connected/diplomacy.rs checks reciprocal pacts and switched-map cash | Resident succession, aid caps and sanctions have focused tests. Observe long-term exclusion and faction turnover, then consider additional treaty clauses |
| 11 Adventure | Regional alliances, peace renewal, war weariness, ceasefires, contested outposts, reparations, household relief, trained militia, road marches, field supplies, injuries, armed pass claims, defensive pacts, stronghold campaigns, route raids, joint patrols, insurance, recurring hunts, regional guards, rival sponsors, patrols, escorts, careers, branching caves, migration and rescue policies in wilds.rs plus patrols, peaceful study, revival and succession in breach_trial.rs and R17 | Compare repeat expeditions and peaceful play with players |
| 12 History | [Generations](../../Generations.md), artifact evidence, branches and creator export | Separate projected years from lived events and test archive loss and recovery |
| 13 Presentation | Atlas, street views, optional bells, captions and enterprise inspection | Test keyboard discovery, text scale, listening and visual clarity independently |
| 14 Validation | 439 standard tests, route targets and replay in review 20261230-135522-593 | Repeat long runs on slower machines, clean PC install, low storage and independent sharing |

### Connected Realms acceptance

- CR01-03. The Atlas menu playtest links copies, edits both ends and switches towns. Standalone slots are independent. Check whether a new player understands that boundary.
- CR04-06. Competition and two-way tests cover local terms and stock. The commerce trial closes customs in transit, reloads and checks one payment. Verify equivalent results across speeds with additional competing partners.
- CR07. Realm detachment blocks travelling households and loaded lines. Checkpoint tests cover competing writes. Repeat forced low-disk and duplicate-member cases on a disposable profile.
- CR08. The Atlas reports absence and keeps 256 events. Compare receipts, constraints and reports after history rolls over. A bounded journal cannot serve as a permanent archive.

## Historical audit after R14 through R25

The December 20 comparison is retained below as the baseline. The follow-up covers normal-funded Free Build. Use Playtest.md to collect independent evidence. Keep 1.0 on hold.

| Row | Repeatable checks in this build | Still open |
| --- | --- | --- |
| A | R14 street order, cancellation with a sold spare, stair diagnosis and four identical replays. R23 compares serial and parallel pedestrian and freight walks. | Unaided first ten minutes. Scheduling evidence covers the implemented two-way route split. |
| B | R15 moving chart, wrapped paid circuit, voyage history and seeded terrain. R18 separately billed homes. R22 snow, storage, irrigation and navigation in the Haven watershed. | Seamless movement through physical regions, other generated playable terrain, broader catchments and ship traffic. The rolling chart regenerates visual sectors and retains aggregate towns. |
| C | R16 eight gate interruptions, two remedies, emergency lift power and recovery. R25 repeats the offscreen city workload. | Human fault diagnosis, passenger animation and slower hardware. |
| D | R17 real expiry, a named heir and a peaceful research reward. | Mid-encounter comprehension and relative enjoyment. One seam and party. |
| E | R19 parental roots persist through moves. R20 animates three dated events in the book. R21 trained residents hold five advice-only offices. | Direct observation of long-term play, deeper advisor consent, governance and history, continuous neighboring settlement growth, additional ancestry and full in-world reconstruction. Projected years remain estimates. |
| F | R24 locks save files on Windows and checks retry. R25 repeats source and extracted play. | Real low-storage quota, second recipient and clean PC, listening, accessibility and independent onboarding. Owner deferred exact visual parity. |

## December 20 baseline

| Design and review | What can be exercised | What still needs demonstration |
| --- | --- | --- |
| A · GDD 1, 3–6 · AV01–10 · V01,04,06 | Paused bare 96-square map, automatic parcels, inspectors, undo, sim/tests/independent.rs and preview review replay | Ten-minute unaided opening, cross-worker determinism, phased road refund after a stone sale, missing forge worker explained at the stair |
| B · GDD 2, 8 · AV12 · V02,03 | F4, mine and canopy construction, real lift disruptions in sim/tests/supply.rs | Wrapped caravan with origin shift and unloaded departure, independent leases at one stacked address, water and ship histories and procedural geography beyond Valley |
| C · GDD 7–9 · AV13 · V05,07 | L trade, tariffs, utility priorities, F budgets, sim/src/meadow/lantern_trial.rs | Repeat the complete gate fault matrix and both closure remedies with a player. Check safe descent through an outage. Separate 10k active city and slower-hardware results from small route tests |
| D · GDD 11 · AV14 · V08,09 | C, staffed castles, voluntary expeditions and sim/src/meadow/breach_trial.rs | Independent mid-encounter inspection, deadline revival and estate handoff together. Confirm peaceful strategy is rewarding |
| E · GDD 6,10,12 · AV15–16 · V10,11,14 | H Living simulates shifts, families and succession. Ledger, museum, branch and mine archive trials cover long estimates | A projected millennium cannot certify live population, animated historical reconstruction or visible growth of every neighboring town. Deeper citizen advisors, hybrid ancestry and continuous regional travel remain design gaps |
| F · GDD 12–14 · AV11 · V12,13,15 | J import, permissions, isolated rules, day-89 replay, export, grayscale keyboard opening, injected storage failure, extracted ZIP | Real constrained disk and clean machine, independent recipient and newcomer, listening and accessibility review. Original visual parity remains deferred by owner |

## Decision rule

A candidate may be exercised locally. Require independent evidence for human comprehension, extended enjoyment, clean installation and representative hardware before sign-off. Reconcile open design items with the owner before shrinking scope. Record fixes and residual risks in Production.md and the current TASKS handoff.

## R13 decision · 0.2.0-rc.1

Hold public 1.0. The local candidate is for evaluation. R5–R11 add autonomous responses, graduated costs, market rerouting, the 10k workload, patronage, contextual guidance and optional bells. R12 caught and repaired a large-city graphics allocation crash. See the current TASKS entry for exact build and package evidence.

Run Playtest.md with an unaided newcomer and a second recipient. Retain the observations against the rows above. Repeat the extracted launch and metropolitan check on independent slower hardware. Compare input and simulation stalls, then set supported limits. Review the remaining original design commitments with the owner, including world continuity and long-term challenge. Keep fresh saves under AV11. A local pass does not constitute certification.
