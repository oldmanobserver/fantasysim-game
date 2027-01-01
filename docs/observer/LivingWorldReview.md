# Living world build review

This is an implementation pass across the [80-phase plan](LivingWorld.md). The numbered commits describe the implemented scope. Keep the acceptance scenarios open wherever evidence below falls short. The earlier [founding review](SettlersReview.md) still applies to content outside this pass.

## Where to start

Use **Visit the World** from the main menu. Each visit starts paused. Select a destination with the mouse, or use the arrow keys and Enter. Esc opens the menu, where Restart visit starts a fresh copy. Preserve a visit in an empty save slot. Normal autosaves remain separate.

- **First Winter** and **The Homestead** show different stages of the camp. Compare available food with winter needs. Watch the labour and materials that go into shelter and preserving food.
- **House Walk** covers 15 stops. Open the household roster, select a sleeping floor and follow a resident on the stairs. Check morale again several days after an overcrowded family moves.
- **The Storehouse**, **Harvest and Foaling** and **Workshop Row** are starting points for inspecting a product. In the building inspector use Ledger to page through records. Find accepts names, addresses, animals, lot numbers or goods. Regional Find searches the current history or fleet report.
- **The Coach Yard** opens on a real regional departure. Compare driver identity and horse origin before and after the crossing. **Two Foundings** is a sponsored departure. In your own developed region, preview the family, funds and route before sending settlers.
- **The Great City** grows from the metropolitan test layout. Allow time for the first two days of simulation. Esc cancels preparation. Pick an occupied home and follow a resident.

## What needs more evidence

| Area | Evidence in this pass | Remaining review |
|---|---|---|
| Authenticity | Guest and travelling team identities, assigned drivers, offsite work exclusions, supplier debt and reserved stock | Audit every actor, guard, vendor and passenger across all render modes. Trace all gifts, transfers, public salaries and service interruptions. |
| Founding | Camp water routes, pack exchanges, skill choices, seasonal recovery, seed rationing, field repairs and drying racks | Free-form parties, full evacuation and resettlement, winter difficulty across terrain and weather seeds. |
| Farms and industry | Real farm animals in pasture, feed and training, storage losses, quotes, public purchases, demolition salvage and refunds | More manufacturing chains, public construction and repair orders, independent floor leases, commercial defaults and deposits, end-to-end coach manufacture. |
| Travel | Named staff approach the stable, parking, return fares, route conditions, provisioning, water delays and breakdown recovery | Multi-horse rigs, complete water crews, all transfers and accessible seating. Verify depot and travelling poses at street level. |
| Buildings | Usable area, interior detail, remembered floor, roster links, crew and supply checks | Inspect every generated plan, stair and floor opening, queues, locker rooms, evacuations and independent businesses. |
| Families and culture | Care gaps, work practice, clothing reuse and fitting, crowding history, bereavement, debt reservation and shared learning | Validate several generations, all types of equipment and furniture fit, individual cultural change and continued family ownership. |
| Region | Map-specific weather, bid selection, waybills, charter choices, trail progress and paid harvest trips | Long regional isolation, multi-mode freight, independent brokers, succession and sustained reciprocal aid. |
| Interface | Sixteen visit entry points, ledger pages and scoped search | Search is limited to available records. Complete guided recovery instructions, accessibility review with remapped controls, and human inspection of captures. |


## Controls and evidence

The first phase of the release uses a real driver approach and the active transport roster. Passenger fares and provisions come from finite accounts. Crew shortages, parking and weather can delay travel. The charter controls cycle family, funding and travel mode. Trails outside towns advance between district waypoints. The current paid commuter case is seasonal harvest work. A partner can fund road repairs, subject to actual spare parts and money.

**Merchant's Journey** starts with a master, an axe, four wheels, four iron, nine boards, two cloth, leather, a chair and one axle at each supplier. With the eastern road already cut, the western supplier serves the shop. The test saves and restores during collection, checks the coach sale and repeats with both roads cut. No advance deposit is implied.

**Winter review.** A wilderness family grows into a settlement. A demonstration village contributes its depot. An adult founder joins the expedition, a second town grows from zoned land, and the winter interruption is followed by paid grain delivery and the horse's return. The test compares saves with the observer in opposite towns. The historical projection advances to winter. A locally manufactured inherited wagon, a descendant's departure and persistent inherited debt have yet to be verified in a single run.

**Save and observation checks.** Phase 168 repeated 90 days with the observer moving between maps. Phase 169 rejected twelve truncated in-memory saves without replacing the last good state and compared the final save against an uninterrupted run. Peak encoded size in this small two-map test was 79,831 bytes. This does not cover power failure while writing to disk.

### CPU load

Phase 167 used seed 46, a 60-step sample per town workload and the release profile. All towns progressed by the same tick count and retained balanced economy records. The larger samples repeat the same city independently, so they exclude regional exchange overhead. These measurements do not impose population caps.

| Residents at start | Towns | Median step ms | p95 ms |
|---:|---:|---:|---:|
| 103 | 1 | 0.277 | 0.341 |
| 1,002 | 1 | 0.842 | 1.094 |
| 10,010 | 1 | 6.805 | 8.674 |
| 50,050 | 5 | 34.442 | 42.675 |
| 100,100 | 10 | 68.356 | 82.967 |
| 500,500 | 50 | 350.589 | 435.367 |

See [reference measurements](Baselines.md) for hardware and provisional budgets. Even before drawing, the 50,050-resident workload exceeded the entire 33.3 ms frame target for a single step. Do not infer an achievable linked population from this sweep.

### One winter, forty starts

Phase 170 ran five independent origins for each of the eight ancestry masks at seed 46, cell (38,48), for 360 days. Every group finished with shelter and zero recorded cold nights. No group abandoned this site. The sponsor scenario needs a parent town and is covered separately. These runs establish one favourable map, with no claim of survival across the full landscape.

| Origin | Runs | Lowest food days | Final food days | Rationed days | Spoiled portions |
|---|---:|---:|---:|---:|---:|
| Wilderness | 8 | 3 | 39–40 | 0 | 806–810 |
| Homesteaders | 8 | 8 | 38–39 | 3 | 812–826 |
| Merchants | 8 | 15 | 39–40 | 1 | 811–822 |
| Religious | 8 | 3 | 18 | 0 | 889–893 |
| Refugees | 8 | 2 | 39 | 0 | 808–819 |

The earlier isolated run accumulated 377–447 days of food. The revised run included the weather and tradition changes as well as the new racks and spoilage. Workers still lose hundreds of portions to spoilage. Review harvest and preservation decisions across more climates before adjusting the rates.

### Reproduction

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked --no-fail-fast`. For separate release checks use `cargo test --release --locked -p observer-sim --lib NAME -- --ignored --nocapture --test-threads=1` with scale_ladder, observe_season or founding_balance. Run the normal base_game_review test without the ignored flag. Build with `cargo build --release --locked -p observer-preview --bin fantasy-observer`. Run `fantasy-observer.exe --visit-check DIRECTORY` and `fantasy-observer.exe --metro-check`.

The phase 158 documentation pass read changed sources during the following milestone. A separate checkout of 88ec967 passed the preview documentation command. The first phase 170 release test compilation crashed in rustc. It succeeded with a larger compiler stack.

### Render check

Phase 170, RTX 4090, Vulkan, one release run, 100 frames per view. Each observed state matched the unobserved simulation. First frames are excluded from the regular frame distribution.

| Scene | Height | p50 ms | p95 ms | p99 ms | First frame ms |
|---|---:|---:|---:|---:|---:|
| crowding | 1080 | 0.53 | 1.09 | 7.54 | 65.49 |
| stadium | 1080 | 4.24 | 23.28 | 30.59 | 103.87 |
| crossings | 1080 | 117.44 | 125.94 | 135.97 | 100.93 |
| crowding | 2160 | 1.92 | 6.12 | 14.38 | 87.19 |
| stadium | 2160 | 4.80 | 22.90 | 36.33 | 100.29 |
| crossings | 2160 | 107.23 | 129.05 | 132.96 | 106.94 |

The repeated crossing p95 was below the provisional 150 ms target in this run. Control and retest had different competing build loads. Repeat three times on quiet hardware before attributing differences to the bedrock cache. Regular gameplay and crossing deadlines are separate.

## Release review

Workspace verification passed 1,008 tests with 46 ignored. Strict Clippy and formatting passed. The 13:23:47 Windows release is 70,471,168 bytes, SHA-256 `64451CF3C088ABD1F70555CD62AF07D61F51DC17BDF453C5C1CC2434DDEB563D`. The final EXE produced the catalogue and sixteen opening frames. Spot checks included House Walk, The Homestead, The Great City, The Coach Yard and Merchant's Journey. The first Merchant's Journey capture exposed inconsistent addresses. Commit 4a4591d switched the ledger and search to the same frontage as inspection. The repeat showed 41 Ivy Street in both places. Clean installation on a second computer and a full manual playthrough remain unverified.

## Build checkpoints

Local build time, SHA-256 prefix, passed / failed / ignored workspace tests, population in the city check, and release probe outcome. The first eleven checks captured visits 0 through 9. Phase 174 and the subsequent frontage fix ran all 16 visits. Verified means the executable completed the visit command and the city check matched. It does not represent visual sign-off. The phase 138 inspector string failure was fixed in 257d459 and the following workspace pass rechecked it.

| Through phase | Built | Hash prefix | Tests | Population | Probes |
|---|---|---|---|---|---|
| 98 | 2027-01-01T12:28:44 | D721DF6E3D4E | 954 / 0 / 41 | 12197 | Verified |
| 105 | 2027-01-01T12:32:42 | 7B37EE903D85 | 958 / 0 / 41 | 12197 | Verified |
| 109 | 2027-01-01T12:38:18 | E7AE3BE12A56 | 962 / 0 / 44 | 12197 | Verified |
| 117 | 2027-01-01T12:41:41 | 87F9328B6A81 | 969 / 0 / 44 | 12197 | Verified |
| 129 | 2027-01-01T12:47:07 | 8F0D6CE8350C | 981 / 0 / 44 | 12197 | Verified |
| 138 | 2027-01-01T12:51:44 | D9FB1D9691E4 | 988 / 1 / 44 | 12197 | Verified |
| 146 | 2027-01-01T12:56:49 | 84CA0C7A9018 | 989 / 0 / 44 | 12197 | Verified |
| 153 | 2027-01-01T13:00:58 | E3D9668FC4AA | 989 / 0 / 44 | 12197 | Verified |
| 158 | 2027-01-01T13:04:30 | 62AA85DBD008 | 994 / 0 / 44 | 12197 | Verified |
| 166 | 2027-01-01T13:08:46 | B24E6980CEDE | 1001 / 0 / 44 | 12197 | Verified |
| 170 | 2027-01-01T13:15:51 | 7A250AA51523 | 1003 / 0 / 46 | 12197 | Verified |
| 174 | 2027-01-01T13:22:14 | DF4AB1CD8FAB | 1008 / 0 / 46 | 12197 | Verified |
| Frontage fix | 2027-01-01T13:23:47 | 64451CF3C088 | 1008 / 0 / 46 | 12197 | Verified |

## Phase history

The ordered commits below were each preceded by focused tests. Their descriptions identify the scope of the change. The acceptance criteria remain in the roadmap.

| Phase | Commit | Implemented scope |
|---|---|---|
| 95 | d3ce6d1 | Open Visit the World directly from the main menu |
| 96 | 76e4dc5 | Give all thirteen visits a subject, opening time and keyboard focus |
| 97 | 1910e39 | Inspect regional teams, travel delays and driver journals without leaving the map |
| 98 | 8bfc311 | Track visit outcomes, allow replay and protect personal saves |
| 99 | 4af30e1 | Count actual arrivals and expose guest identities |
| 100 | 5ce6df2 | Track away squads across district boundaries |
| 101 | 0109ad0 | Keep travelling residents out of civic and estate shifts |
| 102 | fee57ec | Explain service outages and check restoration |
| 103 | 592bb1a | Retain storage space for paid goods awaiting collection |
| 104 | 16d24d2 | Record supplier repayments and outstanding debt |
| 105 | 8cba315 | Expose the supplier history to both counterparties |
| 106 | 9e26adf | Add reproducible workload and save measurements across five worlds |
| 107 | e795929 | Identify integrity faults by map, tick and subject |
| 108 | b267855 | Preserve inactive map context through observation, travel and reload |
| 109 | 41e1a98 | Measure 1080p and 4K frame tails, crossing times and working set |
| 110 | 4d1b871 | Estimate return walks from surveyed land |
| 111 | ab4aec5 | Edit settlers training and trade food for tools before departure |
| 112 | 7b1339a | Give founding groups distinct obligations and account for shared harvests |
| 113 | 076dbdc | Route camp water collection around occupied land |
| 114 | b29938a | Regenerate forage and windfall according to season and resource |
| 115 | c1391ca | Use stone, handles and lashing to recover broken hand tools |
| 116 | 0ba8168 | Deplete spring seed when families resort to winter rations |
| 117 | 873553f | Report settlement stage and salvage idle workshop materials |
| 118 | db8222f | Audit production batches and finite sources |
| 119 | b7c9d93 | Allocate farm land and account for shared tenure |
| 120 | 05fa47a | Track planting reserves and soil fertility |
| 121 | 5c2d534 | Render tagged livestock and account for animal products |
| 122 | 8bfac50 | Require care and training for working horses |
| 123 | db0da1f | Charge preservation inputs and record food losses |
| 124 | 891c90c | Process workshop materials through industry recipes |
| 125 | 19ad703 | Fit a workshop garment to an individual wearer |
| 126 | e63a90f | Fund public goods through staffed services and couriers |
| 127 | 044d2f6 | Recover embedded construction materials on demolition |
| 128 | baa35c1 | Quote goods by condition, labour and scarcity |
| 129 | 1262587 | Prioritize running gear and refund uncollected orders |
| 130 | e997af9 | Require paid local freight and working transport gear |
| 131 | 1938c23 | Rate freight vehicles by seats and load |
| 132 | 1885587 | Walk assigned drivers to the harness yard before departure |
| 133 | b1553c4 | Pay for provisions and rest while stranded away from home |
| 134 | 9a2d1f1 | Reserve alternative parking at occupied gates |
| 135 | fcb5b83 | Choose routes by grade, weather and bridge traffic |
| 136 | a60291a | Hold water freight for access, handlers and river level |
| 137 | d66d101 | Reserve fares and expose transport accounts |
| 138 | ec23640 | Handle interrupted freight journeys and recovery |
| 139 | 0b1b982 | Register usable space by floor |
| 140 | d3eef59 | Add structural joists and interior ventilation |
| 141 | 7f08622 | Remember inspected floors |
| 142 | e55a69a | Link household members to their sleeping floors |
| 143 | 2b3e658 | Require on-site staff for taproom service |
| 144 | 09e1009 | Connect storage to production holdings |
| 145 | 21358fe | Base service capacity on active facilities |
| 146 | 361a9a7 | Require working crews for stadium concessions |
| 147 | 9efae6b | Account for family care time |
| 148 | b8e19ec | Restrict social contact to available neighbours |
| 149 | cc7f87d | Record on-site trade practice |
| 150 | 6165d7a | Use spare household coats when replacing garments |
| 151 | 129a624 | Retain a week of crowding and morale observations |
| 152 | 8d405b5 | Recognize bereavement across household boundaries |
| 153 | 7ad1093 | Reserve inherited debts before sibling payments |
| 154 | 6b730dd | Teach children through caregiver practice |
| 155 | 49027ac | Require materials for distinct gardening methods |
| 156 | f11a106 | Account for growth and paid garment fitting |
| 157 | bf4b375 | Serve carried meals at staffed festivals |
| 158 | 88ec967 | Learn civic practices through shared guild and library visits |
| 159 | 1c9a030 | Compare land and journey scale at village and county extents |
| 160 | 19e7ff6 | Use each map's climate through surveys and food production |
| 161 | 46a6a43 | Match competing grain bids and repay supplier credit |
| 162 | fd742ec | Keep waybills and freight history across borders |
| 163 | 9202cc0 | Choose the family, grant and travel plan for a charter |
| 164 | 8d52d67 | Travel via surveyed district trails and account for expedition delays |
| 165 | 9219e2d | Pay cross-border harvest workers for confirmed attendance |
| 166 | a81575a | Sponsor repairs at blocked crossings and track trading relationships |
| 167 | f5da127 | Measure a scale ladder with resident workloads to half a million |
| 168 | ba6a39b | Reuse immutable bedrock and skip unoccupied distant homes |
| 169 | 5f4dee4 | Exercise interrupted saves during repeated border handovers |
| 170 | 78cd5d1 | Build finite drying racks, age preserved food and measure founding balance |
| 171 | 2003f8a | Search family, fleet and supply records and page through property ledgers |
| 172 | 971e139 | Expand Visit the World and exercise the sixteen actual menu destinations |
| 173 | 14e8f04 | Navigate visit columns by keyboard and clear the pause menu hint |
| 174 | d9027c6 | Replay a winter road cut and verify recovery from both towns |
