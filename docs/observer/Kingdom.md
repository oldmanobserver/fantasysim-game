# Kingdom playtest

## Four places to start

1. **New Game → Visit Match Day** opens at 19:00 over the 240-seat Skyball stadium. Zoom in along the near edge for both teams’ locker rooms, four concession stands and horse and carriage bays. Pan left for the smaller three-a-side arena. Build either ground under Civic. The stadium needs a 10×10 site with road access, 4,200 crowns and eight staff for full capacity. The matches and tavern bookings come from the town simulation. Resume time to see the fixture end and the audience depart. Zoom in on the tavern across the street to see the bartender, customers, performer and outdoor tables. A pub uses darts in place of the storyteller. The demo uses a fixed layout, compact homes and the selected regional extent. Use Free Play for new family-sized plots.
2. **New Game → Free Play** creates a new regional save. Cycle the map size on the right. Select **Map** in the top ribbon, then a square, then **Found settlement** or **Enter district**. Return via **Locate capital** and **Enter district**. The map pauses time and entry pauses the new view. Select a different founded district while looking at the map to see terms for a shipment. An export requires two road-connected markets, eight spare units and money at the destination. Follow the wagon on the map between visits. A blocked destination holds the load until it can unload.
3. **New Game → Living Street** remains a standalone household demonstration. Watch the evening meal around 18:24. Double-click a resident to follow, use F4 for the closer view and L for activity. See [Living Street](LivingStreet.md) for other scenarios.

Use a fresh slot. Changing districts resets the camera and ends the current follow session. In a region with multiple settlements, pause before editing if you want to undo the edit. Once time advances, a local undo would desynchronize the region. A multi-settlement save stays separate from the six-town Connected Realms mode.

4. **New Game → House Walk** visits eleven occupied homes on 1×1 through 5×5 plots and four staffed workplaces. Inspect the estate and narrow townhouse to compare four full levels on different plots. Use the arrows below the scene to move between stops. See the [player guide](../../Alder-Vale.md).

## Scale

| Extent | Width | District grid | Gross area |
|---|---:|---:|---:|
| Village | 3.2 km | 5 × 5 | 10.24 km² |
| County | 6.4 km | 10 × 10 | 40.96 km² |
| Kingdom (default) | 12.8 km | 20 × 20 | 163.84 km² |
| Empire | 25.6 km | 40 × 40 | 655.36 km² |
| Legendary | 51.2 km | 80 × 80 | 2,621.44 km² |

These are regional coordinates, including undeveloped terrain. Each square opens one 124 × 124 district with a 640 m span, about 5.16 m per construction tile. The map allocates local simulation state on founding. A settlement founded later starts a local ledger on the current morning. Settlements share time of day and keep separate treasuries. Terrain is a regional survey of valleys, ridges and lowlands. Each district uses its local landscape generator.

## What the phases cover

| Phase | Implemented | Limits and next work |
|---|---|---|
| 11–14 | Regional addresses, terrain survey, size picker, saved districts, shared clock and population | City streets, rivers and camera movement still end at the district boundary. Seamless travel needs cross-border roads, terrain continuity, and unique regional resident identities. |
| 15, 20, 23 | Market-to-market grain, household reserve, payment, delivery timing, map tracking, save validation | Freight uses grid distance and checks the endpoints. It needs regional road construction, actual vehicles traversing the roads, other goods, automated demand and economy balancing. |
| 16 | Full floors, stairs, cellars and property cutaways | Completed upgrades and building type determine the available levels. Bedroom bays and sleeping floors set the bed count. Stops 13–15 show temporary bedding, purchases and morale recovery. |
| 17 | Sleep history, fatigue, preferences and shared outings | Broader childcare, emergency behavior, and persistent queues at individual objects remain open. |
| 18 | Bars, seats, patios, paired guests and performances | Food service and table turnover still need more detailed transactions. |
| 19 | Five sports grounds, occupied places, arrivals, cheering, concession stalls and a hitching area. A spectator at a meal interval can eat from a connected market with more than twelve portions. The meal replaces the household portion. | Spectator spending still uses the existing shop ledger. Individual concession queues, boarding, vehicle ownership and parking demand remain open. Horse parking is visual. Seat animation is based on live bookings. |
| 21–22 | Two daily sessions in libraries, guilds, temples, town halls, groves and forges with access and staffing checks | The eight peoples share most daily routines. Grove and forge use existing heritage rules. Further distinct cultural spaces and routines need review. |
| 24–25 | Parallel work across populated districts, save checks and rendered views | The 64 MB save limit remains. Memory grows with opened districts. The maximum map extent is not a tested population target. |

The previous 114 versus 202 resident comparison measured a single street plan. Larger regions provide more land without guaranteeing a balanced local economy. Recheck tax yield, staffing, food prices and travel delays across mixed settlements before changing default building density.

## Repeat the checks

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --no-fail-fast
cargo test --locked --release -p observer-sim --lib -- province:: --include-ignored --nocapture
cargo test --locked -p observer-preview --lib -- observation_offscreen --ignored
cargo build --locked --release -p observer-preview --target-dir target/kingdom-review
```

The capture test writes PNGs to `target/resident-review`. The gallery capture applies a grade-one improvement to the demonstration home for the test only. The other match views use the playable town.

## Test results

- The release simulation test placed 320 copies of Match Day in a Legendary region. It began with 20,160 residents, ended with 20,480, and checked all seven daily saves by restoring and serializing them again. The final save occupied 28,613,647 bytes. The measured loop took 12.51 seconds on this machine. This is a synthetic headless benchmark with similar workloads across districts. It does not establish an interactive frame rate, maximum population, or economic diversity.
- Seven regional release tests passed including freight through a save, the shared clock, district boundaries, concurrent and sequential agreement, and the week benchmark. A separate four-test preview run passed, including the offscreen renderer and the match menu round trip. These sets overlap with the workspace tests.
- The renderer initially exposed a solid arena surface hiding the pitch and crowd. The recheck showed the raised pitch, players, spectators, market stalls, horse and cart. The revised images were inspected at 1280 × 720. No interactive desktop playthrough was performed.
- The release executable is in `target/kingdom-review/release/fantasy-observer.exe`. The previous release, existing player saves and the companion items repository were left alone.
- The locked workspace run passed 772 tests with zero failures and 40 ignored by default. Formatting and strict Clippy passed across the workspace.
