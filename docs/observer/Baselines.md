# Living world reference runs

Reproduce from the repository root. Use one test thread and stop other builds before comparing. Keep the JSON output with the commit, CPU, driver, OS, display resolution and build profile. Frame captures use offscreen textures and wait for GPU completion every frame.

```sh
cargo test --offline --release -p observer-sim --lib baseline::reference -- --nocapture --include-ignored --test-threads=1
cargo test --offline --release -p observer-sim --lib -- --include-ignored --test-threads=1 faults_identify observe_delivery observe_season same_books_across_worker_counts
cargo test --offline --release -p observer-preview --lib review::living -- --include-ignored --test-threads=1 --nocapture
```

## Simulation control

Windows x64, Intel family 6 model 183, seed 46, Showers at end. Each pass starts from the same state and advances 120 unthrottled ticks. Tables use first and repeat passes in one release process. Startup and world generation are excluded. Save and restore measure the in-memory codec. Tick percentiles use nearest rank.

| World | First p50 µs | Repeat p50 / p95 / p99 µs | Days/min | Save bytes | Save / restore ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Camp, 6 founders | 1.2 | 1.2 / 2 / 9.9 | 52274 | 14761 | 0.036 / 0.127 |
| Homestead, day 31 | 1.2 | 1.2 / 1.4 / 89.5 | 26695 | 15603 | 0.037 / 0.126 |
| Match Day, 415 residents | 616 | 515 / 853 / 1027 | 148 | 414313 | 0.67 / 3.49 |
| City, 12197 residents | 9355 | 9181 / 11235 / 12534 | 8.67 | 15365388 | 17.50 / 92.89 |
| Six towns, 96 residents | 38.7 | 40.3 / 52.7 / 135.2 | 1903 | 175850 | 0.35 / 1.81 |

## Rendering stress test

Development build, Vulkan, RTX 4090, driver 610.88. These measurements isolate where to profile. They cannot predict shipping FPS. Repeat in release before applying regression gates. Each row is 100 frames after a separate first draw. The crowding view pauses inside House Walk, the stadium advances at 12× with 250 ms inputs, and the border stress test switches maps every frame at 1×. Each result requires byte-identical final state against an unobserved run.

| Scene | Pixels | Frame p50 / p95 / p99 ms | Simulation p95 ms | Rendering p95 ms | First frame ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Crowding | 1080p | 2.34 / 8.45 / 37.07 | 0.012 | 8.45 | 254 |
| Stadium | 1080p | 21.14 / 121.97 / 166.25 | 19.97 | 105.74 | 502 |
| Border | 1080p | 454.77 / 485.97 / 523.44 | 5.08 | 485.30 | 473 |
| Crowding | 4K | 1.96 / 9.49 / 33.54 | 0.008 | 9.48 | 220 |
| Stadium | 4K | 27.65 / 121.56 / 154.86 | 22.41 | 102.46 | 465 |
| Border | 4K | 515.05 / 1096.50 / 1489.63 | 8.13 | 1096.45 | 945 |

Peak process working set was 431054848 bytes, cumulative across cases. Windows reports host memory only. Other builds ran concurrently during the 4K run. Border handover itself took 40 µs p95 at 1080p and 71 µs at 4K. Investigate the render work triggered by map changes first, then stadium redraw spikes. Keep simulated outcomes fixed throughout.

## Proposed regression policy

On this reference machine, take the median of three quiet release runs before accepting an optimization. Investigate a >10% loss in days/min, >15% rise in p95 tick or frame times, >20% rise in p99, >10% memory or save growth, or city restore over 120 ms. Target 33.3 ms p95 during regular play and separate the first frame after a map switch, initially targeting 150 ms. These are provisional targets. Recalibrate for lower-end hardware with matching captures. Any repeatable state divergence fails regardless of speed.
