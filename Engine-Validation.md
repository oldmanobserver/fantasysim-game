# Engine Validation | X03, X05 and G11

Close the preview. Extract the two repository folders over Living Village. Keep Verify.cmd from the existing installation. Play.cmd and Verify.cmd use target/engine-validation-win64 when Cargo is absent. To force the bundled programs from the game directory, run Verify.cmd -Prebuilt and Play.cmd -Prebuilt. Cargo clean removes the bundled binaries.

## One review

Run Verify.cmd once with other heavy programs closed. Leave the viewer closed during verification. Send the one timestamped ZIP from target/reviews. A pass confirms required evidence and correctness. Check performanceReview separately. Play.cmd still opens Living Village. F7 cycles through one, two and four districts and back. P starts the village tour. The rows deliberately repeat the same cottage kit to expose changes in rendering cost.

## X03 | Saving and history

The candidate is a versioned little-endian checkpoint with checksummed recovery records, separate permanent facts and a 30-day rolling delivery log. The prototype uses a private directory within the new review folder. Successful runs remove trial data and keep storage.json. This does not change existing workshop saves.

The checkpoint stores 2,500 households, pending deliveries, consumption counters, a rules version, seed, day, branch and four stable resident identities per household. Measure one warmup and five new file writes including sync, then immediate reads that can use the OS cache. The interruption fixture leaves a half-written checkpoint and nine bytes of a second command beside the last complete record. Restore day 81, branch with an extra 47 food, restore day 114 and recheck the parent. This models torn output. Production crash recovery and user-facing saves remain future work.

The five-year trial stores one 16-byte permanent fact per first household shortage and 16 bytes per recent delivery. The default 256 MiB budget covers the permanent fact stream alone. Reserve up to 40,000 bytes per new year for this fixture and reject jumps exceeding the budget. Terrain edits and pose recording are absent and reported as zero. The model excludes names, relationships and a full economy. Its byte count is a lower bound for this population.

## X05 | Distant households

simulation.json compares identical seeded households using a daily reference and intervals bounded by delivery dates. Four residents consume up to four food each day after any supply arrives. Interval arithmetic accounts for partial rations, first shortage and all subsequent hungry days. Compare every household field and pending date after each pair. Split-run unit tests cover intermediate boundaries.

After one warmup, five runs alternate execution order. Initial workloads cover 360 days. Stress probes run for 30 days each up to 3.2 million households, stopping after both methods miss the accelerated target. Compare medians within a row. A null threshold means no tested workload missed it. Normal pace allows 120 seconds per day. The separate accelerated target allows 1 millisecond per day by default. These are household arithmetic tests. They do not estimate the capacity of a complete game.

## G11 | Scene density and streaming

density.json records 1080p synchronized offscreen frames with one warmup and five measured runs per case. Compare 12, 24 and 48 houses with zero simulated population. Hold 24 houses constant and add 10,000 or 200,000 abstract residents. Each frame includes 15 days of interval advancement. After two frames, the state must equal the headless 30-day reference. Cold costs include rebuilding the district mesh. Warm costs reuse it. This camera isolates housing and omits plants and characters.

The return test runs the same 54, 50, 54 second tour poses with and without a recently evicted static mesh cache. The active 25-cell ring stays unchanged. Up to 25 inactive meshes or 16 MiB, whichever comes first, can be reused. A full region reset clears both. Plant patches still regenerate. Compare preparation time, synchronized frame time, hits, rebuilds and static vertex buffer bytes. A positive median_prepare_saved_ms means less CPU preparation. That does not guarantee a faster complete frame.

walkthrough.json preserves the earlier 720p and 1080p route. Check cold and warm p95 against 33.34 and 16.7 ms respectively. Working set and static buffers do not capture total GPU memory. The local workspace crates now use optimization level 2 in development builds. Use the cache toggle comparison within this version to distinguish reuse from compiler changes.
