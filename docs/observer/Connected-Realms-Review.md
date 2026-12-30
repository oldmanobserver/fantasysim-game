# Connected Realms commerce and six-city review

## What the playtest covers

The automated player journey uses temporary saves and verifies that each menu action is available in the drawn interface before invoking it. The test links two villages, requests 10 grain from Map 2, checks the missing offer, switches to Map 1 and sets a cap of 10. After dispatch it sets the cap to zero and checks that the next order needs an offer. The loaded cart keeps its original terms.

The test follows the seller's cart, closes customs for 10 ticks, verifies that progress stays at 50 and reopens the route. It then switches to Map 2 and follows the receiving cart. After saving and reloading, the checks require 10 units out, 10 in and one payment of 30 crowns. A second test forces a competing checkpoint write and verifies that a rejected switch leaves the active town, absence counters and live clock usable.

The test drives menu actions and uses simulation commands to set up roads and toggle customs. It does not measure how easily a new player can find the controls.

## Load and measurement

Each member starts as an independent copy of the maximum 19-row, two-level metropolis after 1,440 ticks. Each has 11,376 residents, 4,567 plots, 10,188 crowns and normal spending limits. The six towns start with **68,256 residents** in total. The test seeds 100 spare tools per town and creates a ring of six orders of 10 tools. The equal layouts isolate the cost of adding members. They do not represent every possible city design.

The release test uses the same 1920 x 1080 camera and synchronized GPU completion as the desktop metropolis check. After a warm-up draw, each speed has 24 samples with 0.25 seconds of simulated input per sample. At normal speed six samples advance one tick. At 12x each sample advances three ticks. Frame time includes the update through GPU completion and excludes display presentation. These are workload timings, not a measured frame rate during ordinary play.

| Maps | Speed | Median frame (ms) | 95th percentile frame (ms) | 95th percentile update (ms) |
| --- | --- | ---: | ---: | ---: |
| 1 | Paused | 6.18 | 7.57 | 0.004 |
| 1 | 1x | 2.28 | 9.61 | 6.84 |
| 1 | 12x | 25.55 | 29.40 | 24.92 |
| 6 | Paused | 0.96 | 1.51 | 0.20 |
| 6 | 1x | 2.45 | 15.51 | 11.56 |
| 6 | 12x | 35.69 | 38.62 | 33.70 |

Runs use the same GPU in sequence, so later samples can benefit from warm caches. In particular, the paused timings do not establish a speedup from adding cities.

## Before and after

Baseline is the same benchmark on f396f81. Times are milliseconds on this desktop, with one run per build. The three checkpoint writes fill the first slot, fill the second and replace the older one. The switch median includes saving. Reload measures reading and validating the latest world from local storage with a warm filesystem cache.

| Measurement | Baseline | Updated |
| --- | ---: | ---: |
| Six cities, normal speed, 95th percentile frame | 65.6 | 15.5 |
| Six cities, 12x, median three-tick update | 151.8 | 31.5 |
| Six cities, 12x, median frame | 160.3 | 35.7 |
| Three consecutive saves | 721 / 1,248 / 2,078 | 303 / 442 / 427 |
| Median across six switches | 2,341 | 446.5 |
| Reload | 938 | 117 |

Independent cities of at least 1,000 residents can run alongside the active town. All finish before trade is matched in a stable order. Large checkpoints process members concurrently. A normal switch no longer serializes a staging copy first. The loader uses generation hints to try the newest file first, verifies the entire selected checkpoint and falls back if it fails. Restore still needs both generations.

The final 62,709,903-byte checkpoint passed the reload check. The benchmark checks the clocks, six in-flight loads, the six reloaded city states and a replay from Map 4 instead of Map 1. This is a 78-tick stress sample. It does not establish long-term performance at this population. Checkpoint writes still block interaction. Review autosave pauses and varied city layouts next.

## Reproduce

Run from the game repository with a graphics adapter available. Run the benchmark alone to avoid competing builds.

```powershell
cargo test --locked -p observer-preview --lib home::atlas
cargo test --release --locked -p observer-preview --lib six_metros -- --ignored --nocapture --test-threads=1
```
