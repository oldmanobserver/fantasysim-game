# Settlement pacing test matrix

Use the release profile and the locked workspace. Record the revision, local changes, CPU and GPU for comparisons. Earlier controls are game 558b142 and sibling content 5caf9e4. The reconstruction omits original path curvature and brush state. It is not a save replay.

| Case | Setup | Check |
|---|---|---|
| Report 11 | Seed 46, tick-stamped edits in pacing/baseline.rs, 332 ticks | Compare classic, paced and the separate fixed 532-resident reference |
| Party | Five independent scenarios, ten masks including mixed parties, seeds 46–55 | Inventory and identity reload. Create the sixth scenario by separating a sponsored household from homesteaders |
| Valley | 4, 16 and 36 road tiles at z=46 with homes three deep, farms, shops and works where space permits | 30 runs. Sample days 1, 3, 7, 14, 30, 60, 90. Restore at Day 7. Count Haven guests separately |
| Long run | Seed 46, 16-tile street | Day 270, 360 and 1800. Check survival, arrivals, births, deaths and industry |
| Disruption | Existing linked trade fixtures, drought, famine and donor reserve tests | Save mid-transfer, close a route, reopen and compare both accounts |
| Load | Synthetic benchmark towns and the paced construction queue | Measure independently of the growth cases |

Run `cargo test --locked --release -p observer-sim --lib phase43 -- --include-ignored --nocapture --test-threads=1` for long tests. Run the phase429 filter separately. Compare matching seeds only. Climate sweeps, display resolutions and human controls require separate review.
