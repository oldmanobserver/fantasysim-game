# Proportions and neighbouring towns

The test of scale is whether a player can follow an individual from a bed to a workplace, venue or another town and account for their time, space and spending. A new ordinary settlement must work alone. Only player-founded neighbours participate. Authored visits may seed examples.

## Delivery sequence

Use the [four review markers](Continuity.md) for implementation, automated tests, integrated gameplay and visual acceptance. Review means reconcile existing evidence below and in [the scale audit](ScaleAudit.md) against the full phase before assigning a result. Pending means acceptance remains open.
These are acceptance goals. Check TASKS.md for implemented scope and outstanding work. Test each phase before its local commit. Rebuild the Windows game after integration.

### A · Scale and settlement foundations

| Phase | Acceptance check | I | T | G | V |
|---|---|---|---|---|---|
| 26 | Measure buildings, furniture, transport and people against the road grid. Inspect actual properties in Architecture. | Review | Review | Pending | Pending |
| 27 | Keep a standalone town viable without invented trading partners. | Review | Review | Pending | Pending |
| 28 | Expand contiguous settlement space. Benchmark expansion and disclose district boundaries. | Review | Review | Pending | Pending |
| 29 | Keep regional terrain and resources stable across visits and reloads. | Review | Review | Pending | Pending |
| 30 | Found, name and revisit player towns on a shared clock. | Review | Review | Pending | Pending |
| 31 | Require matching road crossings and usable routes for exchange. | Review | Review | Pending | Pending |

### B · Occupied buildings

| Phase | Acceptance check | I | T | G | V |
|---|---|---|---|---|---|
| 32 | Compare independent households in dense housing and low-rise alternatives. | Review | Review | Pending | Pending |
| 33 | Separate commercial and domestic uses in shared buildings. | Review | Review | Pending | Pending |
| 34 | Adapt rooms as family needs change. | Review | Review | Pending | Pending |
| 35 | Reserve usable objects and handle contention and interruptions. | Review | Review | Pending | Pending |
| 36 | Follow ordering and service in businesses. | Review | Review | Pending | Pending |
| 37 | Match civic activities to occupants and roles. | Review | Review | Pending | Pending |
| 38 | Review built form and daily life for all eight peoples. | Review | Review | Pending | Pending |

### C · Connected economies

| Phase | Acceptance check | I | T | G | V |
|---|---|---|---|---|---|
| 39 | Observe horse and coach travel and boarding. | Review | Review | Pending | Pending |
| 40 | Track cargo on real routes. | Review | Review | Pending | Pending |
| 41 | Trade automatically when road access, supply and demand coincide. | Review | Review | Pending | Pending |
| 42 | Reward different local production strengths. | Review | Review | Pending | Pending |
| 43 | Move residents toward available work and housing while retaining identity. | Review | Review | Pending | Pending |
| 44 | Support visits, study and tourism across settlements. | Review | Review | Pending | Pending |
| 45 | Support water journeys where ports connect. | Review | Review | Pending | Pending |

### D · Regional life and performance

| Phase | Acceptance check | I | T | G | V |
|---|---|---|---|---|---|
| 46 | Host travelling Skyball competition and record results. | Review | Review | Pending | Pending |
| 47 | Connect festival demand to visitors and venue capacity. | Review | Review | Pending | Pending |
| 48 | Offer evacuation and relief across open connections. | Review | Review | Pending | Pending |
| 49 | Keep kinship across moves and generations. | Review | Review | Pending | Pending |
| 50 | Read a persistent regional history. | Review | Review | Pending | Pending |
| 51 | Follow a traveller across district boundaries. | Review | Review | Pending | Pending |
| 52 | Measure populated simulation, memory and save costs. | Review | Review | Pending | Pending |

## Implementation review · 1 January

The first pass covers all four milestones. Use the [play guide](../../Alder-Vale.md#try-the-region) and [scale audit](ScaleAudit.md) for hands-on checks and measured limits.

| Milestone | Implemented behaviour | Remaining depth |
|---|---|---|
| A | Backquote inspects live sites. New Free Play towns have no authored neighbours. Terrain and resources persist. The region map supports names, founding, extension and border links. | Surface keyboard flight switches the active ward. Each 640 m ward retains its own streets, funds and render scene. Seamless simultaneous rendering and building across seams remain open. |
| B | Independent loft deeds, mixed-use sites, funded conversions, contested workstations, service tickets, civic appointments, eight roof traditions and household crafts. | A site can add one independent upper lease. Row and boarding labels use the parcel and lodging systems. There is no arbitrary apartment stack. Care appointments reuse current health rules. |
| C | Town vehicles, held freight, automatic food and tool trades, local production, migration, education and leisure coaches, river barges. | River grain service uses adjoining north–south districts. A closed route holds the trip. Coaches are town services. Individual vehicle ownership and indoor visitor staging need work. |
| D | Seven travelling athletes, standings, harvest visits, evacuation grants, family links, 64 recent entries, coach camera and measured save costs. | Migration and emergency relocation resolve during an evening review. Family links preserve parent passports. Complete family trees, physical relief convoys and simultaneous large connected-city graphics benchmarks remain open. |

### Operational checks

A connected school can receive pupils on the morning trip. Leisure coaches book at 16:00 when an eligible resident and open destination are available. On day four of each seven-day cycle a staffed taproom with space can host a harvest festival. Professional clubs dispatch at noon on fixture days. The visitors must be present before kickoff and the match must finish to count. Check the attendance and the 21:00 result separately. A blocked or too-long route can still leave a local game.

Review progression with a single town before using imports. Independently test switching during a journey, interrupted deliveries and reserve funds during disasters. The short-run benchmarks do not establish long-run economic balance or a recommended population ceiling.

## Review
Compare House Walk, Match Day and a new settlement. Inspect at street and overhead scale. Exercise isolation, connection, severance, reconnection and reload. Check population, identity, money and inventory on both sides. Record map dimensions separately from the area simulated in detail. Compare occupied and empty districts before increasing defaults.
