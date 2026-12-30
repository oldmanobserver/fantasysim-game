# Six-city endurance trial | December 30, 2026

## Reproduction

Run from the game root in PowerShell with Python 3 and the locked Rust workspace. Choose 1 to 50 full years. The test is ignored by default. Use a distinct log for each experiment.

```powershell
$env:OBSERVER_CIV_YEARS = '20'
$env:OBSERVER_CIV_ZONING = 'off'
cargo test --release --locked -p observer-sim --lib civilization_decades -- --ignored --nocapture > target/civ-housing.log 2>&1
if ($LASTEXITCODE) { throw 'Inspect target/civ-housing.log' }
python scripts/Civilization.py target/civ-housing.log
```

Open target/civ-housing-report/index.html. Set OBSERVER_CIV_AID to on to opt all six cities into mutual aid or off for the original baseline (default). Use a separate log such as target/civ-aid.log. The trial verifies equal aid sent and received each year. New dashboards include annual patrols and transferred crowns. Older logs omit those series. Set zoning to `on` (default) to enable weekly development. Allow substantially more time for this setting. Use `--partial` on the report builder for an unfinished log. Only completed years are displayed.

## Design

Six copies of the seed 46 village start with 14 residents and 19,772 crowns each. All have market pricing, hiring, dynamic events, autonomous councils, housing assistance, migration, dividends, delegated supply, threats and claims. Weekly zoning controls proactive town development. Maps 1 and 4 specialize in grain, 2 and 5 in tools, 3 and 6 are mixed. Reciprocal trade within each adjacent pair and three additional directed links form a ring. Maps 1 and 2 contest claims, 3 and 4 seek defense partners, and 3 through 6 authorize campaigns. No later interventions.

Every day runs 720 full connected ticks. Each 360-day checkpoint serializes the region, loads it, rotates the active map, checks all six city worlds for equality and verifies finance and goods conservation. Timings cover simulation steps on a shared machine. Save timings include encoding, parsing and activation. Rendering and disk I/O are excluded.

Region balances are year-end snapshots. Residents exclude households in transit. Regional flows are annual differences of cumulative counters. Each delivered load counts once across its two endpoints. Alliance changes compare daily snapshots and can miss within-day changes. The four distress counts are daily city observations, up to 2,160 per year. They flag any missed portions at the latest meal, adult employment below 75%, any household hardship and any treasury arrears respectively. They do not count individual people or meals. Town and pass event counters are cumulative.

## Save regression

A weekly grant in Map 4 at year seven funded a second job after normal hiring. Replaying the checkpoint showed a stale roster immediately after the council session. Reconcile hiring after firm grants so migration and reload see the same roster. The grant_funds_a_post_before_the_next_tick test covers the threshold. Save checks remain intact.

## Twenty years with housing assistance and weekly zoning off

The corrected run completed 5,184,000 realm steps and 31,104,000 city steps. All 120 city checkpoint comparisons passed. Each city began with the same population and treasury. The following table shows year 20. Employment is the final snapshot. Food counts days with any missed portions in the daily sample.

| Map | Residents | Treasury (cr) | Employment | Food shortfall days | Cumulative arrivals |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 24 | 53,842 | 75% | 12 | 0 |
| 2 | 26 | 602 | 76% | 22 | 2 |
| 3 | 29 | 552 | 86% | 360 | 7 |
| 4 | 28 | 500 | 95% | 360 | 2 |
| 5 | 27 | 532 | 100% | 360 | 4 |
| 6 | 29 | 648 | 83% | 360 | 3 |

- Residents rose from 84 to a peak of 192 in years 11, 13 and 15, then fell to 163. Eleven of 18 migration arrivals occurred in year one.
- Combined treasuries fell from 118,632 crowns to 52,089 in year 14 and recovered to 56,676. Map 1 held 95% at the end. Across 43,200 city-days there were 25,604 food shortfall and 34,563 low-employment samples. Neither the household hardship nor treasury arrears indicator triggered. Cash and formal distress alone miss much of the pressure.
- The two first-year clashes led to one peace agreement with 256 extensions and no lapses. There were 19 alliance formations and four endings. All 15 pairs stayed allied at daily checks after year three. Peace held, but diplomatic choices stopped changing.
- Trade completed 23,353 deliveries alongside 18,224 raids and 54,688 stolen units. Bandit campaigns recorded one win and 3,095 defeats. Peace between cities left freight exposed.
- Simulation time totaled 249.9 seconds. Median yearly cost rose from 10.36 seconds in the first five years to 11.80 in the last five. The corresponding medians of annual 95th-percentile day times were 38.4 and 50.5 ms. The final save was 763,381 bytes and the slowest round trip took 10.1 ms. No sustained runaway slowdown appeared at this population. Timing includes contention with other work.

## Weekly development stress test

Stopped the original pre-fix run after five complete checkpoints. Population rose from 84 to 677 in year one and 2,361 in year five. Yearly processing rose from 37.6 to 407.2 seconds. The 95th percentile day rose from 204 to 1,513 ms. At year five, cash totaled 406,227 crowns, but Map 2 held only 1,260. Employment ranged from 27% to 47% and every city was below 75% on every daily sample in years three through five. Map 5 reached only 103 residents while the other five each passed 440. This is evidence of uneven development and a scaling concern. The different code revisions and overlapping verification work limit precise timing comparisons.

## Next experiment

Prioritize campaign decisions. A force wins when twice its strength reaches route risk. Record the force and risk at dispatch and arrival, track repeated failures by route, and test regrouping or requesting allied support before retrying. Compare losses, shipments, food shortfalls and treasury concentration against this baseline. The trial alone cannot attribute economic differences to raids. Repeat across seeds and rotate map roles before adjusting economy-wide rates. Profile the weekly growth case separately before extending it to 20 years.
