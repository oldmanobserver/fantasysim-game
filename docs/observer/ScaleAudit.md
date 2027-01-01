# Regional proportions and rendered scale

## Phase 26 measurement method

The two `scale_audit` tests build actual meshes in memory. One district spans 640 metres across 124 tiles, giving 5.161 metres per tile. The tests measure the distance between adjacent tile centres in both axes, then use that distance to convert mesh coordinates to atlas metres. One scene unit currently measures 2.581 metres. This is the same site scale the Architecture report uses.

Run `cargo test --locked -p observer-preview --lib -- scale_audit:: --nocapture --test-threads=1` to print fresh dimensions after asset changes. No GPU or particular resolution is required.

### Stationary adults

Each row uses one adult calibration model at time zero, facing along the street. The full bounding box includes accessories, crests, hair, horns and hands. Breadth is perpendicular to the direction of travel. The clearance column subtracts adult height from the length of the complete frame, including its headboard. A small positive value is only an upper bound on sleeping space.

| Adult | Height (m) | Breadth (m) | Frame length left (m) |
|---|---:|---:|---:|
| Human | 1.497 | 0.564 | 0.416 |
| Dwarf | 1.141 | 0.674 | 0.772 |
| Elf | 1.460 | 0.565 | 0.453 |
| Gnome | 0.967 | 0.439 | 0.947 |
| Halfling | 0.933 | 0.527 | 0.981 |
| Draconian | 1.682 | 0.680 | 0.232 |
| Orc | 1.662 | 0.806 | 0.252 |
| Goblin | 0.889 | 0.476 | 1.024 |

### Furniture and road traffic

| Mesh | Length (m) | Width (m) | Height (m) |
|---|---:|---:|---:|
| Shared bed including headboard | 1.914 | 1.012 | 0.888 |
| Tavern stool | 0.485 | 0.461 | 0.418 |
| Tavern table, both stools and objects | 1.905 | 1.001 | 1.019 |
| Loaded handcart | 1.877 | 1.146 | 1.064 |
| Horse and loaded wagon | 3.341 | 1.146 | 1.745 |
| Horse and coach | 3.393 | 1.146 | 1.745 |

Straight dirt and stone road meshes occupy a 5.161 m square. The stone road leaves 4.232 m between its rendered kerbs. A coach and two stationary Orc models leave 1.474 m across that space. This is the total residual width across all gaps before any allowance for passing or obstructions.

### Interpretation

- The adult Human sample measures 1.497 m including headwear. If 1.75 m is chosen as an adult art target, that model would need about 17% more height. The Elf sample is slightly shorter than the Human. Review both against the intended proportions before changing the global scale.
- The bed frame is long enough for all eight upright reference heights, but the mattress geometry is only about 1.796 m long. That leaves roughly 11 cm for a Draconian before accounting for a pillow or tail. Check the lying pose before increasing actor sizes.
- The stool seat is nearly half the height of the Goblin reference model. Check leg support and reach for smaller guests at the shared table. Its cloth surface is about 0.671 m high. The measured table assembly height includes the objects on top.
- The wagon and passenger coach have the same measured width and only 5 cm difference in overall length. The road has room to investigate a larger passenger cabin, with turning and door access tested separately.

This sample excludes individual resident height variation, mixed ancestry, children, furniture variations, moving gait, pathfinding, queues, road curves and turns. It does not certify collision clearance or describe the size of every bed and vehicle in the game. Use House Walk to inspect occupied rooms, floor transitions and actual sleeping poses. Check the narrowest routes at a busy venue with moving traffic.

## Phase 52 benchmark notes

The opt-in `province::schedule::compare_settlements` test used the repository's optimized simulation test profile. Each case simulated one day (720 ticks) and verified an identical archive after loading. Times are one run with concurrent development builds, without graphics or UI.

| Districts | Residents | Day (ms) | Live tile index bytes | Archive bytes | Encode (ms) | Restore (ms) |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0 | 18.41 | 246,016 | 12,376 | 0.12 | 0.29 |
| 1 | 63 | 15.02 | 246,016 | 87,016 | 0.39 | 1.07 |
| 12 | 0 | 41.77 | 246,016 | 151,562 | 0.82 | 2.71 |
| 12 | 756 | 143.88 | 2,952,192 | 1,041,498 | 3.76 | 10.63 |

Empty districts were contiguous free-play wards. Populated cases repeated the authored neighborhood match fixture. The memory column counts distinct live owner, pedestrian and freight tile arrays, excluding the rest of the process. The previous layout allocated 369,024 bytes per district for those three arrays, or 4,428,288 bytes across twelve districts. Sharing equal arrays saves about 94% of that allocation for twelve empty wards and 33% for twelve occupied districts.

The separate `province::schedule::regional_week` run completed seven days across 320 copies of the neighborhood fixture in 17.89 seconds. Population grew from 20,160 to 20,480, and the last archive measured 29,075,860 bytes. Each daily save passed a byte-for-byte reload check. These copies had no cross-district transport links. This establishes a simulation and serialization baseline only. Connected markets and rendered crowds need separate measurements before increasing defaults.
