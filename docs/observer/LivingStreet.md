# Living Street | Playtest review

## Start with supper

Open **New Game → Visit the neighborhood**. The camera begins above the opening home. Unpause and watch the room change during the day. At about 18:24, look for two adults and three children at the table. Follow an adult through a shopping trip and back. Press **F4** for close follow and **L** for recent activity. The game records what you witness from the time you start following. A missed activity is possible at high speed. Switch back with F4 or leave with Esc.

The settlement is a separate four-level scenario. It uses the real household, schools, shifts and economy. I did not load or convert the town in the original screenshot. Keep a different save slot for this visit.

## Scope by phase

| Phase | What is in this build | Further review or development |
|---|---|---|
| 0 · Baseline | Inventory of 35 public and sports sites, nine commercial identities, eight home grades and 21 business stages. Baseline of 690 passing tests. | Reproduce the original riverside address from an actual save. Catalog coverage measures names, not the quality of every combination. |
| 1 · Scale | Shared body scale for streets and rooms. New automatic surface plots prefer 2×3 where possible. New 1×1 homes have two ordinary spaces. | City density and finance need balancing. Road, boat and freight dimensions need a wider dimensional audit. |
| 2 · Buildings | Common footprint for shell, cutaway, focus and room movement. Separate sleeping and living areas on deeper lots. Larger plans have two bedrooms. Layer-specific landings and loft layouts. | Small lots still use compact rooms and bunks. Multi-storey indoor stairs and editable room layouts remain open. |
| 3 · Movement | Residents use clear approaches to beds and stations. Shared meal seating, paired care, arrival movement, chair turns, close-follow activity log. | Indoor steps and seating are derived from live state. Long-lived reservations and queues for every object are unfinished. |
| 4 · Neighborhood | Separate playable town with eight peoples, a bakery, school, family home and linked levels. The opening household has recorded partners and children. | A curated start. Other households develop through the existing simulation. |
| 5 · Generations | Home improvements, wear, lodging, textile designs, family and bed information. Partners share a frame where it fits. Young children stay home and have assisted routines when an adult is present. | Full childcare coverage across conflicting shifts, guest overflow and complex overcrowding need more work. |
| 6 · Work | Furnished venues, farms, workshops and supply-aware actions. Craft production and extraction require crew arrival. | Some financial and service outcomes still settle in aggregate. Props do not individually track every item. |
| 7 · Institutions | Service interiors and staff routines, civic travel, teaching, school journeys and limited desk availability. | More patient, visitor and after-hours journeys are needed. A furnished counter does not imply a complete transaction queue. |
| 8 · Exceptional sites | Stadium seating, defensive interiors, temporary quarters, camps and refuge cabins. | Transportation, animal care, individual relief intake, construction, expedition and lair routines are incomplete. |
| 9 · Peoples | Humans, Dwarves, Elves, Gnomes, Halflings, Draconians, Orcs and Goblins. Names, lifespans, portraits, residential eligibility, mixed ancestry, personal textiles, motion and regional visits. | New lifespan ranges are design assumptions. Mixed people use one primary body model. Three founding architectural and patronage traditions remain. |
| 10 · Validation | Automated gameplay tests, replay comparisons, save checks, GPU captures, an estate stress run and the first-year comparison below. | Full generation-scale and adversarial crowd tests, median and tail frame timings, and human comfort review remain open. |

## Density changes the economy

I used the same seed 46 street plan, enabled residential growth and ran 360 live days, reloading monthly. Each layout occupied 150 housing tiles. This is a controlled comparison within the new simulation. The runs vary the plot policy and arrival pool. They do not isolate all differences from the earlier game build.

| Placement and arrivals | Day 1 people | Day 360 people | Homes | Homes at least 2×2 | Closing treasury | Last net |
|---|---:|---:|---:|---:|---:|---:|
| Legacy plots, original three | 172 | 202 | 50 | 0 | 598 | 106 |
| Family plots, original three | 91 | 114 | 26 | 24 | 34,149 | 49 |
| Family plots, all eight | 91 | 114 | 26 | 24 | 34,145 | 49 |

At the last sample, all three runs had identical staffed-site counts, zero blocked residents and no reported food gap. Larger homes housed about 44% fewer people on the same land. Closing balances differed sharply even though the wider towns earned less on the last day. The cash flows need a separate audit before changing tax rates or targets. The two family-plot runs were much closer to each other than either was to legacy placement.

## Reproduce the checks

Run these commands individually from the game repository. The observation test writes actual GPU frames under `target/resident-review`. The eight-person lineup uses a calibration stage. The supper image comes from advancing the live scenario to 18:24.

```powershell
./scripts/LivingCatalog.ps1
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --no-fail-fast
cargo test --locked -p observer-preview --lib observation -- --include-ignored
cargo test --locked --release -p observer-sim --lib family_land_budget -- --ignored --nocapture
cargo test --locked --release -p observer-sim --lib living_street_three_years -- --ignored --nocapture
cargo build --locked --release --target-dir target/living-review -p observer-preview
```

## Verification record

- The locked workspace run passed 750 tests with zero failures and 39 ignored. Formatting and strict workspace Clippy passed. A separate 42-test run included the offscreen render and the latest bed alignment. These figures overlap.
- The live three-year neighborhood run checked 36 monthly round trips, finishing with 207 people and a 266,310-byte save. A separate earlier 30-day estate run finished at 1,127 households and 3,403 people. The latter preceded the final expanded ancestry and employment changes.
- The release executable is in `target/living-review/release/fantasy-observer.exe`. Windows denied access to the standard executable during replacement. I used a separate build directory and left the standard executable and player saves alone.
- Verification used automated simulation and offscreen graphics. There was no interactive desktop playthrough of the release executable. Keep a backup of existing saves. Earlier game versions may reject towns with new fields or ancestry combinations.
