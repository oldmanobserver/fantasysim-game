# Performance review • 1 January 2027

The workload started at 337dcfe with the building inspector. Tests ran locally on Windows with an i9-14900K and an RTX 4090 installed. The adapter was selected automatically. Release probes render offscreen and wait for GPU completion. The standard stress test advances 250 ms of game input per sample. At 12× this deliberately triggers three simulation steps in one frame. These are costs under load, not predictions of sustained desktop FPS. No graphics, scheduling or population settings changed.

## Single city

Run fantasy-observer.exe --metro-check three times per build. The funded city has 12,197 people after 1,440 ticks. Each speed uses 24 timed samples per run at 1920 × 1080. The table pools 72 observations per speed and uses nearest-rank percentiles. Frame time includes the update. Inspect measures a separate pick and redraw. After the initial run alongside regression tests, the optimized measurements below were repeated in isolation. The midpoint save and reload reference matched every time.

| Measurement in milliseconds | Previous median | New median | Previous p95 | New p95 |
|---|---:|---:|---:|---:|
| Paused frame | 1.215 | 1.115 | 9.458 | 8.548 |
| 1× frame | 2.228 | 2.137 | 17.029 | 13.914 |
| 1× update | 0.002 | 0.002 | 11.838 | 9.209 |
| 12× frame | 33.597 | 26.071 | 38.985 | 29.762 |
| 12× update | 28.435 | 21.070 | 33.519 | 24.616 |
| 12× inspect | 4.032 | 3.856 | 4.934 | 4.838 |

The 16,011,688-byte city took a median 19.402 ms to encode before and 15.832 ms after. Restore took 94.279 and 91.063 ms respectively. A temporary comparison harness captured metro(1) and metro(19) at ticks 1,440 and 1,512 before editing, replayed both and compared every encoded byte. All four matched. The baseline timers and local captures are excluded from source.

## Six connected cities

Run cargo test --release --locked -p observer-preview --lib six -- --ignored --nocapture --test-threads=1. Both variants start with six copies of the mature city. They verify dispatch, save, switches, restoration and replay from the opposite end of the trade ring. Each timing comes from one serial benchmark per configuration. Frame medians cover 24 samples, saves three and switches six. Treat small differences as noise.

| Measurement in milliseconds | Standard before | Standard after | Markets and hiring before | Markets and hiring after |
|---|---:|---:|---:|---:|
| 12× frame | 41.297 | 31.054 | 42.063 | 34.002 |
| 12× frame p95 | 42.946 | 32.946 | 46.457 | 38.654 |
| Save | 399 | 273 | 443 | 333 |
| Switch | 434.5 | 277.5 | 419.5 | 314 |
| Reload | 124 | 106 | 117 | 113 |

## Implementation

Tick profiling put most of the work in resident movement, household processing and census. Large towns now reuse the current household size, buyer and plot frontage across the same economy pass. Age eligibility is shared from hiring through movement. The census avoids looking up residents it already holds and calculating family statistics for other buildings. Life spans use the same calculation once for every ancestry mask.

City saves write directly into their final buffer. The regional archive preallocates its exact length and releases the previous validated world before encoding. Large saves validate in parallel with writing and flushing. The writer compares the full readback against that payload in bounded chunks, rejecting truncation, corruption and trailing bytes. Both operations must succeed before rename. The lock and the previous recovery checkpoint remain in place.

## Other release tests

* Run the preview library test market_uhd with --release --ignored --nocapture (pass --ignored and --nocapture after the cargo separator). At 3840 × 2160, one market-enabled city recorded 2.72 ms median and 16.62 ms p95 at 1×. With six cities the respective results were 3.43 and 20.06 ms. At 12× six cities took 35.67 and 38.31 ms, including 29.53 ms median simulation time. This is a new test without a pre-change 4K control.
* Run the sim library tests reference_worlds, scale_ladder, compare_settlements and regional_week in release mode with --ignored --nocapture --test-threads=1. In the repeat pass, the median CPU step took 1.3 µs for a camp, 1.2 µs for a 30-day homestead, 403 µs for Match Day with 415 residents and 7.00 ms for the mature city. Twelve populated wards ran a day in 121 ms. The 320-ward week grew from 20,160 to 20,480 residents and completed seven exact daily reloads in 7.86 s. Its final save used 32,561,267 bytes.
* For the synthetic CPU sweep, median time per step was 0.17 ms at 103 residents, 0.66 ms at 1,002 and 5.07 ms at 10,010. Sequential batches of 5, 10 and 50 independent copies took 25.87, 51.98 and 256.82 ms. The last represents 500,500 simulated residents across independent copies. It does not demonstrate a playable half-million-person city.
* All 16 release visits, interrupted loads and the Night Watch drill passed. The workspace suite passed 1,071 tests with 49 ignored before adding the separate 4K benchmark, which passed explicitly. Formatting and strict workspace Clippy passed.

## Remaining decisions

Keep full simulation and profile actual frame pacing in the player's busiest desktop save before considering any change to simulation speed. A possible next step is to render the last completed state during heavy updates, with care to keep input and selection consistent. Town switches still wait for durable checkpoints. A progress indicator could keep the interface responsive while preserving the existing save-before-switch guarantee. Deferring saves past the switch would change recovery semantics and requires a separate design decision. Both changes are outside this pass.
