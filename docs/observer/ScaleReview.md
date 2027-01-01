# Scale review, phases 205–268

The starting point is 52d7dce. The prior measurements are in [Performance review](PerformanceReview.md). The implementation and test commits below are grouped by phase number. Work on independent milestones ran concurrently.

## Evidence and limits

- AF 205–212. All four pre-change saves matched byte for byte for small and metropolitan cities at ticks 1,440 and 1,512. Flat street paths reuse known hops only on an unchanged network. Vertical access still uses the full search. Dispatch indexing covers market doors.
- AG 213–220. A fixed replay compared serial, two-worker and four-worker execution through reload. The shared pool covers independent city work, eligibility checks, farm output and walking searches. Hire order, reservations and competing purchases remain ordered. More parallelism in other production or family decisions needs separate measurement and replay evidence.
- AH 221–228. Simulation and presentation have separate deadlines on the main thread. Rendering reads a coherent state after a step. Long individual steps can still delay input. A dedicated simulation thread with versioned world snapshots remains open. Check movement, camera tracking and pause transitions interactively with a crowded town.
- AI 229–236. Offscreen comparisons matched reference pixels at 1080p, 1440p and 4K for the test views. Visibility rejection covers off-camera batches and fully cut geometry. Instance reuse covers foliage. Identical building uploads have a 16 MiB cache limit. Broader architectural instancing, per-property rebuilds, general occlusion and weather-specific profiling remain open. Review low-angle interiors and stadium views in motion.
- AJ 237–244. The 320-ward week passed. Regional freight checks include dispatch, reservation order and switching during deliveries. The six-city tests cover an active trading ring. The population sweep uses independent copies stepped in sequence. A half-million people in one interacting city remains unverified.
- AK 245–252. Connected Save All and Visit use a background writer. A snapshot is still copied on the foreground thread and map controls wait for the result. Exit checkpoints can still block. Reuse requires a validated match and each file remains independently recoverable. Recovery tests include interrupted writes, failed switches and another day of trade. The synchronous benchmark measures durable completion, without measuring the menu's input latency. A level-one zlib trial reduced a 16.12 MB archive to 1.32 MB with roughly 44 ms to compress and 19 ms to restore the bytes. The save format remains unchanged.
- AL 253–260. A projected century increased the sampled save from 149,717 to 235,235 bytes. Daily family history over 1,000 years across 64 homes retained 4,416 people through restore cycles. This exercises lineage separately from street activity. Long live play and process memory growth need further observation.
- AM 261–268. Run `python scripts/Performance.py --extended --out target/RunName` with a new folder. Supply `--baseline target/PreviousRun/metrics.json` on comparable hardware to flag missing workloads or increases exceeding both 15% and 500 µs. Keep raw samples with the generated Performance.md. Use `python scripts/Performance.py --test` for parser checks.

## Verification

Formatting and strict workspace Clippy passed. The integrated workspace run passed 1,102 tests with 55 skipped by default. Additional opt-in runs included the regional week, profile probes, historical archives, busy visits and connected markets. The visit check generated 18 images. Automated checks leave interactive gameplay and visual acceptance with the owner.

The last lineage stress case was run separately. Spot checks of the catalogue, Match Day and Great City captures showed the expected menus, occupied stands, teams and selected household.

## Release results

The metro sample pools three 24-frame runs per speed at 1080p for 12,197 residents. Frame timings include updates. Connected workloads each use one run with six linked cities, three saves and six switches. Sampling uses 250 ms of input per frame. These measurements stress the simulation and do not predict interactive FPS. The previous version omitted the 4× sample.

| Measurement in ms | Prior | This release |
|---|---:|---:|
| Paused frame p50 | 1.115 | 2.051 |
| 1× frame p50 | 2.137 | 3.209 |
| 4× frame p50 | unmeasured | 11.646 |
| 12× frame p50 | 26.071 | 25.029 |
| 12× frame p95 | 29.762 | 29.239 |
| 12× update p50 | 21.07 | 19.767 |
| 12× update p95 | 24.616 | 23.864 |
| encode | 15.832 | 16.13 |
| restore | 91.063 | 91.968 |
| Standard 12× frame median | 31.054 | 27.611 |
| Standard 12× frame p95 | 32.946 | 31.236 |
| Standard save | 273 | 300 |
| Standard switch | 277.5 | 283 |
| Standard reload | 106 | 109 |
| Markets 12× frame median | 34.002 | 32.687 |
| Markets 12× frame p95 | 38.654 | 35.513 |
| Markets save | 333 | 299 |
| Markets switch | 314 | 284.5 |
| Markets reload | 113 | 113 |

Faster 12× updates coexist with slower paused and 1× frame medians. Per-run paused frame medians ranged from 0.806 to 2.190 ms. Repeat with identical GPU warm-up and capture render timings separately before assigning the cause. Check the cost of comparing unchanged towns and measure foreground snapshot time separately from disk completion. Keep deterministic simulation, visual quality and checkpoint validation intact.

## Phase evidence

Each row identifies the implementation or experiment and its focused test outcome. The integration column names the supporting workload for that milestone. It does not certify each interaction individually. A dash means no independent visual claim. Interactive acceptance remains open as described above.

| Phase | Commit | Scope | Automated | Integration | Visual |
|---|---|---|---|---|---|
| AF 205 | 8de4f0e | Measure live simulation stages against an untimed replay | Passed | Replay | — |
| AF 206 | 954ed20 | Reuse duty, shipment and workplace decisions during resident movement | Passed | Replay | — |
| AF 207 | 7dd9c8f | Reuse validated property indexes until doors or occupancy change | Passed | Replay | — |
| AF 208 | 1a31431 | Reuse exact flat street hops until their road network changes | Passed | Replay | — |
| AF 209 | 221325b | Index reachable market doors and reserve incoming stock in stable order | Passed | Replay | — |
| AF 210 | b8c0092 | Reuse route search buffers per worker without stale waypoints | Passed | Replay | — |
| AF 211 | 3aef69c | Compute pantry needs in the existing employment and demand pass | Passed | Replay | — |
| AF 212 | bc5ceb8 | Compare hot, cold and pre-optimization city archives | Passed | Replay | — |
| AG 213 | 5a25b87 | Share persistent workers for independent walking and freight reachability | Passed | Replay | — |
| AG 214 | bb9c6ab | Advance independent realms and district groups on shared workers | Passed | Replay | — |
| AG 215 | 6de9e0a | Plan household work eligibility in parallel and preserve resident hiring order | Passed | Replay | — |
| AG 216 | ed303d0 | Compute independent farm harvests from the same pre-repair inventory | Passed | Replay | — |
| AG 217 | 0066559 | Batch independent next-edge searches after ordered resident decisions | Passed | Replay | — |
| AG 218 | 7679aba | Settle competing freight reservations against one ordered demand ledger | Passed | Replay | — |
| AG 219 | 67c57f0 | Balance regional worker groups by occupied population and properties | Passed | Replay | — |
| AG 220 | cdc4e23 | Replay the same street with serial, two and four workers through reload | Passed | Replay | — |
| AH 221 | 378f6d3 | Schedule city steps independently of capped display deadlines | Passed | Offscreen | Open |
| AH 222 | edd0871 | Capture frame uniforms with the last presented city instead of extrapolating report time | Passed | Offscreen | Open |
| AH 223 | d9a8872 | Use bounded analytical tangents at pedestrian turns and stops | Passed | Offscreen | Open |
| AH 224 | 88e155a | Blend wagon heading on road bends while retaining the booked lane and bridge deck | Passed | Offscreen | Open |
| AH 225 | 03136b4 | Coalesce orbit and pan terrain picks without dropping route samples | Passed | Offscreen | Open |
| AH 226 | d4c631f | Skip redundant management button scans during pointer motion | Passed | Offscreen | Open |
| AH 227 | 783dd54 | Fence simulation timing when menus, pause or map controls resume | Passed | Offscreen | Open |
| AH 228 | cda3add | Check camera changes against identical resident and world state | Passed | Offscreen | Open |
| AI 229 | f3206f0 | Cull static layer batches outside all six camera planes without hiding shadow casters | Passed | Offscreen | Open |
| AI 230 | 651b38a | Skip fully buried geometry only when the active cut would discard every fragment | Passed | Offscreen | Open |
| AI 231 | 126eaf8 | Reuse resident GPU instance buffers when foliage transforms are unchanged | Passed | Offscreen | Open |
| AI 232 | 48b19ee | Reuse identical building uploads and the associated lighting maps within a bounded cache | Passed | Offscreen | Open |
| AI 233 | 9e95577 | Avoid unrelated floor room, station and resident setup during camera and crowd passes | Passed | Offscreen | Open |
| AI 234 | 81fb666 | Resolve live Skyball rosters once across stacked audience and resident layers | Passed | Offscreen | Open |
| AI 235 | 6c9a943 | Cache exact lantern and window falloff for static light-map rebuilds | Passed | Offscreen | Open |
| AI 236 | 4318256 | Compare rendered pixels against all-batch reference at 1080p, 1440p and 4K | Passed | Offscreen | Open |
| AJ 237 | 7d27004 | Measure independent and linked district work against the same village | Passed | Region | — |
| AJ 238 | cd6fe9f | Index inbound tools once before running independent workshops | Passed | Region | — |
| AJ 239 | e4c3e26 | Reuse the winning regional route until its first settlement | Passed | Region | — |
| AJ 240 | 3a022bb | Share supplier searches across connected buyers and refresh stock after each sale | Passed | Region | — |
| AJ 241 | 100e816 | Skip distant lanes when interpolating local vehicles and retain arriving bay claims | Passed | Region | — |
| AJ 242 | e813cb4 | Index available depot lots once while retaining original supplier priority | Passed | Region | — |
| AJ 243 | d7f2d6d | Borrow the complete regional registry during save serialization | Passed | Region | — |
| AJ 244 | 463f0f8 | Verify district switching at every freight checkpoint against an untouched observer | Passed | Region | — |
| AK 245 | 7ae34e2 | Capture a coherent connected world for deferred checkpoints | Passed | Recovery | — |
| AK 246 | fa5f7fd | Validate and flush connected saves off the interface thread | Passed | Recovery | — |
| AK 247 | 71b35e4 | Compare lossless checkpoint sizes and verify restoration without changing save formats | Passed | Recovery | — |
| AK 248 | 074c62a | Reuse validated unchanged town payloads in self-contained regional checkpoints | Passed | Recovery | — |
| AK 249 | 6c6b03f | Prepare connected visits in background and install only after durable save | Passed | Recovery | — |
| AK 250 | b743e79 | Discard verified newer town payloads before loading a recovery generation | Passed | Recovery | — |
| AK 251 | f9391c4 | Exercise interrupted writes, rollback and both recovery slots | Passed | Recovery | — |
| AK 252 | 466383a | Compare live shipment and every town ledger through a day after recovery | Passed | Recovery | — |
| AL 253 | 5a31b15 | Measure century save growth by archive and track deed retention | Passed | History | — |
| AL 254 | 2d943c5 | Resolve live descendants through household parent records instead of scanning every resident | Passed | History | — |
| AL 255 | 7c44dba | Stream staff changes into business ledgers and defer site lookups until patronage matches | Passed | History | — |
| AL 256 | 5b25d8b | Merge sorted resident and archive keys during generational census | Passed | History | — |
| AL 257 | 6df1902 | Stop journal navigation at the requested resident without a temporary roster | Passed | History | — |
| AL 258 | fde42f8 | Verify bounded district logs and stable kin storage through repeated migrations | Passed | History | — |
| AL 259 | d8016c0 | Exercise 64 families through a millennium of daily succession and restore cycles | Passed | History | — |
| AL 260 | 9ffbb2d | Check household summaries and ancestry against deeds after century recovery and succession | Passed | History | — |
| AM 261 | 8e348c3 | Record repeatable release timings with replay and sample checks | Passed | Harness | — |
| AM 262 | bc4a370 | Measure founding through large synthetic populations with separate tick costs | Passed | Harness | — |
| AM 263 | 6110633 | Check six-city logistics and checkpoint timings with and without market hiring | Passed | Harness | — |
| AM 264 | d5adf1b | Benchmark paused, normal, fourfold and twelvefold speed with midpoint reload | Passed | Harness | — |
| AM 265 | e2ecd97 | Compare the market workload at 1080p, 1440p and 4K | Passed | Harness | — |
| AM 266 | 2cb3c5b | Check live visits against non-rendered replay and record frame tails | Passed | Harness | — |
| AM 267 | c99a5f7 | Flag missing workloads, invalid samples and regressions against a chosen release | Passed | Harness | — |
| AM 268 | 4cbf7df | Publish release metrics, workload context and regression findings alongside raw samples | Passed | Harness | — |
