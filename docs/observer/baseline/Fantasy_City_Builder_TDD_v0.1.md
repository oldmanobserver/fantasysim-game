# Fantasy Observer

*A Fantasy City Builder*

## Technical Design Document • v0.1

**December 18, 2026**  |  Architecture direction • Revision 2  |  PC, single-player  |  Design only

**Design baseline**  •  Fantasy Observer GDD v0.2, Review 46. The numbered references in this document point to that revision. The GDD governs player-facing behavior. This document proposes how to preserve it under load, through saves and across centuries. It contains no implementation, measured performance results or engine commitment.

### Executive decision

Build one locally authoritative simulation with several ways to look at it. A merchant can travel from a foreign town, queue at East Gate, pay duty, sell tools and sail home while the player is building elsewhere. Following the wagon should change what the player sees. It must never change what the merchant pays, how quickly the queue moves or who owns the tools.

The highest technical risk is preserving that promise while combining a seamless world, vertically stacked cities and permanent history. Test those three constraints together in a small valley before investing in an extensive content catalog. The first technical demonstration should end with a saved game that can explain where twelve crates went.

| Reader | Start here |
| --- | --- |
| Game director | §§1–2 for scope, §10 for the journey, §§18–19 for decisions and milestones |
| Simulation and economy | §§3–5 and §§8–12 for time, state, agents, accounting and services |
| World and tools | §§6–8 and §§14–15 for spatial data, construction, authoring and presentation |
| Persistence and history | §§4, 13 and 16 for identity, branches, evidence and recovery |
| QA and production | §§17–20 for budgets, acceptance criteria, risks and traceability |

## 1. Scope and architectural decisions

### 1.1 Product boundaries

Target Windows PC first, mouse and keyboard, local saves and fully offline play including scenario creation, historical narration and local file exchange. A distribution service may later move packages between players. Ownership of the live world stays with the local player. No dedicated server, account dependency, live multiplayer, cloud database, online text generation or remote economy is assumed. A downloaded world starts an independent local branch. Revisit this boundary before adding simultaneous players.

The release envelope remains open. In particular, maximum world area, number of active citizens, years of playable history, simulation speed and supported minimum hardware require evidence. A thousand-year archive test does not establish a thousand-year capture budget for every individual movement.

### 1.2 Decision register

| ID | Proposed decision | Benefit and cost | Reconsider when |
| --- | --- | --- | --- |
| T01 | Build Observer Engine in Rust with wgpu rendering and WGSL shaders. Keep the simulation independently runnable. | Direct control over streaming, data and procedural content requires in-house rendering tools and diagnostics. | Review the G10 village and G11 scaling evidence before committing to production. |
| T02 | Use one modular application with a logical simulation owner and parallel read-only work. | Atomic local transfers and simpler recovery. A slow commit phase can limit speed. | Commit time dominates a measured workload after batching. |
| T03 | Store large populations in compact component tables with stable public identities. Use temporary render proxies for visible representations. | Reduces lifetime coupling and enables bulk updates. Requires explicit lookup and lifecycle rules. | Profiling identifies a smaller hot set that merits specialized job processing or an ECS. |
| T04 | Persist periodic snapshots, a bounded recovery journal and a separate permanent historical record. | Fast restores and selective replay. Requires consistency checks across stores. | Save size or restore time exceeds agreed limits. |
| T05 | Use a sparse layered world, regional route summaries and detailed local graphs. | Avoids allocating a solid volume for every mountain. Boundaries and invalidation need careful testing. | A seam, stacked parcel or route fails the same test in two detail levels. |
| T06 | Use versioned data definitions and a restricted visual event language. | Players can create content without programming. New kinds of effects require deliberate engine support. | A supported scenario cannot be expressed safely with the available actions. |

### 1.3 Engine responsibilities

| Boundary | Owner and deliverable | Constraint |
| --- | --- | --- |
| Simulation | Rust domain model, clock, spatial rules, movement and commitments | Runs headlessly without a window, renderer or network. The same inputs produce equivalent committed outcomes. |
| Presentation | Rust renderer using wgpu and WGSL shaders, camera, selection, animation and audio | Reads committed views. May interpolate motion and vary detail. Cannot award items, resolve collisions affecting trade or approve construction. |
| Asset generation | Shared recipes, deterministic geometry rules, material graphs, validation and caching | Authoritative footprints and access points are available before high-detail meshes. The editor and game use the same recipes. |
| Native host | Windows input, local storage, worker scheduling, diagnostics and file export | Primary offline target. Test graphics backend, adapter, driver and limits explicitly. |
| Browser host | WebAssembly, WebGPU and host adapters for workers, storage and export | G12 evaluates a restricted scene first. Check capabilities, storage limits and recovery. A viewer or smaller world remains an option. |
| Development tools | Headless verification, Observer Studio, capture and comparisons | Use replaceable libraries for physics, audio, import and storage where practical. Record versions, rights and dependencies before adoption. |

The custom engine owns simulation rules, world streaming, construction geometry and art direction. Keep optional libraries behind narrow boundaries. If rendering falls short after profiling, evaluate another presentation layer against the same village and preserve the simulation, records and asset recipes. Any change of baseline requires a documented decision.

## 2. Runtime boundaries and authority

### 2.1 How an action becomes a result

```mermaid
flowchart TD
    P["Player tools"] --> Q["Command intake"]
    A["Governors and agents"] --> Q
    E["Scenario actions"] --> Q
    Q --> V["Validate against committed state"]
    V -->|Conflict| R["Explain and refresh preview"]
    V -->|Accepted| C["Ordered simulation commit"]
    C --> S["Authoritative state"]
    C --> J["Commit journal and facts"]
    S --> D["Read views and indexes"]
    D --> P
    D --> A
    J --> H["History and evidence"]
    J --> E
    S --> B["Save checkpoint"]
    J --> B
```

An inspector reads a particular committed version. A construction preview carries its plan identity, expected revisions, estimated cost range, affected rights and expiration conditions. At confirmation the simulation rechecks every material dependency. A new tenant, lost permit or higher-than-authorized price returns a specific difference for review. Unrelated weather in another region does not invalidate an entire capital plan.

A **command** requests an action. A **commit** records related state changes that succeed or fail together. A **fact** reports an outcome with its cause and participants. A **view** is a disposable projection for a map, panel or renderer. Subscribers can request a future action but cannot modify a transaction already in progress.

### 2.2 Who may change each record

| Domain | Exclusive responsibility | Other domains request |
| --- | --- | --- |
| World and land | Terrain revisions, deposits, boundaries, volumes, support anchors and environmental state | Survey, reserve a footprint, excavate, withdraw water |
| Construction | Plans, dependencies, crew assignments, installed work and open/closed status | Approve phase, prioritize, suspend, cancel |
| Mobility | Traversable links, bookings, queues, journeys and movement | Quote trip, reserve passage, redirect, release |
| Population | Person, vital state, household membership, activity and residence | Offer employment, propose move, request attendance |
| Commerce | Orders, stock lots, custody, title to goods, recipes and fulfillment | Allocate, dispatch, receive, consume, transfer |
| Finance | Accounts, payments, obligations and receipts | Hold funds, settle assessment, refund, release |
| Governance | Powers, laws, property title, concessions, treaty terms and office tenures | Check rights, record succession, issue permit |
| Services | Utility networks, staffed capacity, outages and allocation | Connect, request delivery, shed demand, restore |
| History and knowledge | Durable facts, attribution, claims, evidence, retrieval and retention | Register discovery, deliver report, query as of a date |

A multi-domain change uses one coordinator. For a property sale, governance validates title, finance holds the payment and commerce resolves assumed liabilities. Each owner prepares its changes. Publish them together under one commit number or release all holds. Visual callbacks and filesystem operations have no authority to settle a sale.

### 2.3 Threading and backpressure

Keep input, presentation and engine-facing object lifetimes on the presentation thread. Run simulation work in fixed logical stages. Workers receive immutable slices for candidate searches, route queries, spatial calculations and mesh preparation. Return the source revisions with each result. Merge proposals in stable order. Reject stale results and queue only affected work again.

A required route decision cannot depend on which worker finished first. Complete its scheduled batch before advancing that logical boundary. When overloaded, slow simulated time, lower cosmetic detail and defer background queries. Never advance the clock past an unresolved mandatory transfer. Keep a small queue of recent read views and discard superseded visual updates. Retain commands, receipts and critical notifications losslessly.

## 3. Time, reproducibility and scale

### 3.1 One clock

Use a signed 64-bit integer count of simulation seconds from the world epoch. The calendar has 24-hour days, 30-day months and 360-day years. Store civilization founding dates separately. Season offsets and regional weather do not change the date. Store start-inclusive, end-exclusive intervals. A gate open until 09:00 admits the last eligible entrant strictly before 09:00. A prior admission remains valid until resolved.

Use event due times and batched periodic reviews. Do not visit every citizen each second. The following are initial scheduling hypotheses.

| Work | Wake-up rule | Continuous representation |
| --- | --- | --- |
| Closing gates, treaty changes, deadlines, births, scheduled arrivals | Exact due boundary | Remaining time shown from the shared clock |
| Vehicle travel | Enter link, changed conditions, conflict point, exit | Progress along a route between scheduled points |
| Pedestrian crowd, battle or congested junction | Local fixed substeps during a conflict | Interpolated animation with no independent damage or throughput |
| Work, recipes, utility storage | Integrate to next input change, depletion or completion | Meter derived from last settled amount and rate |
| Household purchases, job matching, lease searches | Need threshold, offer change, staggered review | Pending intention and reason |
| Hydrology, weather and fertility | Regional intervals shortened near hazards or thresholds | Water and crop changes interpolate from settled state |
| Government and historical summaries | Calendar close or exceptional event | Dated comparisons from committed records |

### 3.2 Order at a shared instant

1. Settle elapsed production, movement and resource use up to the boundary under the previous interval's rules.
2. Apply dated expirations, closures, safety restrictions and treaty changes. Protect travelers already admitted.
3. Resolve pending arrivals and handoffs, then validate commands and new admissions against the effective rules.
4. Allocate constrained resources. Rank emergencies first, followed by valid bookings, waiting age and stable identity for ties. Record the reason for denial.
5. Commit financial, physical and legal effects together per transaction. Publish facts, wake dependents and evaluate interruption conditions.
6. Provide the next read view. Consequences produced by an event enter the next bounded resolution round. Stop and report a cyclic scenario before it can lock the clock.

A paused planner can edit drafts freely. Confirmed paused commands take an ordered commit sequence at the same world time. A construction order can reserve resources while paused. Ordinary workers consume no elapsed time until play resumes.

### 3.3 Reproducible decisions

Partition random choices by world seed, rules revision, subsystem, stable subject and occurrence. A decorative tree variation cannot alter the next succession. Use integer money, quantized quantities and canonical spatial coordinates for authoritative comparisons. Define rounding, stable tie breaks and iteration order. Save unresolved draws or their counters, pending timers and sequence numbers. Never use rendering frame counts or wall-clock delays to decide an outcome.

Target equivalent committed results for the same supported ruleset, inputs and checkpoint. Compare normalized world records at named barriers. Exclude camera transforms, view caches, animation poses and optional capture files. Cross-version and bit-for-bit cross-platform replay require separate proof. Preserve historical evidence even where a former executable can no longer reproduce an exact run.

### 3.4 Levels of simulation detail

| Level | Suitable scope | Retained obligations |
| --- | --- | --- |
| Conflict detail | Active gate, construction site, fight, evacuation or contested transfer | Participants, order, actual occupancy, remaining capacity and resolved outcomes |
| Scheduled individual | Ordinary current-world journeys, shifts and production | Identity, whereabouts, planned times, assets, relationships and outstanding commitments |
| Regional batch | Uncontested flows, low-impact ecology and remote routine activity | Capacity, balances, dated named events and exceptions for individual contracts |
| Broad prehistory | Generated eras before full playable state exists | Recorded entities, constraints, consequences and explicit gaps in evidence |

Simulation conflicts promote themselves regardless of camera. Camera proximity adds visual detail and can warm read caches. Region batches may group compatible work while retaining named records. Never turn a playable household, unique artifact, in-flight shipment or debt into an anonymous statistical replacement.

**Transition protocol.** Stop at a settled boundary. Record outstanding work and the authority responsible for it. Transfer that authority once, resolve remaining travel from the existing route and publish only after checking population, goods, balances and deadlines. Delay demotion while a material dispute or combat encounter remains open. Use separate entry and exit thresholds to avoid repeated transitions at borders.

**Historical advance.** Write a protected restore point. Select the nearest deadline, threshold crossing, scheduled event or requested end. Integrate only intervals for which no intervening decision can change the result. Stop exactly at configured alerts and report the elapsed period. If every hour contains consequential events, accept a slower jump. Broad prehistory cannot be substituted for a live century.

## 4. Identity, data model and invariants

### 4.1 Identity and temporal records

Each durable entity has an origin namespace and non-reused local number. A branch inherits existing identities and allocates new ones in its own namespace. A separate compact runtime handle may be recycled with a generation check. Only durable identities cross a save, historical link or package boundary. A renamed ship, restored building or resurrected citizen retains its identity. A newly built replica gets a new identity linked to the original.

Store an effective interval and a recorded-at time for corrections and evidence. A treaty signed in year 10 but discovered in year 40 can appear in a factual year-10 view while remaining unknown to the local council until year 40. Preserve revisions and disputed claims with their authors. A deleted physical object retains a minimal historical record and valid incoming links.

| Record family | Essential persisted information | Integrity rule |
| --- | --- | --- |
| World and branch | Origin, parent checkpoint, date, seed streams, rules, content manifest, generation locks | No reference to a future event from an earlier branch |
| Person and family | Birth, death episodes, parents by relation type, household intervals, traits, culture, skills and memories | No ancestry cycles, overlapping primary residence or duplicated person after revival |
| Parcel, building and unit | Spatial volume, entrances, title intervals, easements, tenants, support dependencies | Several tenancies may coexist in distinct units. Occupied capacity stays within the legal allocation. |
| Network and trip | Stable links and revisions, traveler profile, route, progress, bookings and next due time | One movement owner. No traversal between disconnected elevations. |
| Goods and assets | Lot, quantity, grade, origin, owner, custodian, location, reservation and parent lots | Reserved quantity is part of stock. Each physical unit has one current custody location. |
| Agreement and office | Parties, terms, scope, amendments, effective dates and authority | A payment references the exact terms used. Prior signatories survive succession. |
| Project and resource | Footprint, dependencies, holds, delivered stock, work completed and remaining obligations | Excavated material enters inventory only on actual recovery. |
| Fact and evidence | Event time, recording time, cause, subjects, place, confidence, visibility, source | Later testimony cannot silently rewrite the original fact. |

Maintain indexes for spatial overlap, scheduled work, routes by affected link, occupancy by date, ancestry in both directions, account history, outstanding reservations and facts by date, subject and place. Rebuild search indexes from durable records. Persist tie-breaking queue order and exclusive bookings because rebuilding them from proximity could change the result.

### 4.2 Quantities and transaction rules

Use integer minor currency units and declared units for every commodity. Treat crates as packaging with item counts or mass. Retain fractional production and tax remainders under documented rounding rules. Round once per assessment in the merchant example. Disclose the residual account or assigned remainder where a split cannot divide evenly.

For each stock location compare closing quantity with opening quantity plus receipts and production less dispatch, consumption, spoilage and loss. Transfers cancel across the whole world. Transformations list inputs, outputs, waste and yield. Financial postings balance across accounts including named issuance or write-off accounts. All irreversible actions carry a stable request identity so a retry returns the existing result.

## 5. World generation and historical preparation

Generate a dependency graph in this order. Establish topology and geology, landforms and water outlets, climate and water balance, soils and habitats, deposits and magical exceptions, viable settlements, transport links, then historical developments. Record generator versions, normalized parameters, component seeds and authored constraints with each output. A component reroll invalidates only dependents. Show incompatible locked rivers, ports or cities before asking the player to relax a constraint.

Generate long histories by resolving consequential regional events with a dated set of participants and physical effects. A siege can leave ruins, displaced households, a new boundary and a disputed deed. A protected family, title or artifact retains named continuity across coarse eras. Increase detail toward the playable date. Materialize missing local detail only within constraints consistent with known births, deaths, ownership, geography and surviving resources. Distinguish inferred background from documented evidence.

**Founding gate.** Check legal land, water, viable shelter, food before reserves expire, access to material and compatible populations. Test isolated caverns and canopy settlements without a surface dependency. A blocked seed reports the failed requirement and offers adjusted supplies, location or regeneration. A difficult but viable seed stays selectable. Skipping the arrival sequence must produce the same roster and inventory.

Save generation progress at settled boundaries. A checkpoint packages the current world, pending events and generator position. Selecting a historical year either opens a retained checkpoint or advances a compatible earlier one in a new branch. Where only historical evidence exists, offer historical viewing and clearly mark the absence of a playable starting state.

## 6. Spatial representation and environment

### 6.1 One space at multiple scales

Address world positions by integer horizontal region plus local east, north and height in millimeters. Use meters in physical design tools and convert imperial input once at the boundary. Trial a 1,024 m region with 128 m streaming cells. These are test dimensions. Use canonical wrapped coordinates and shortest legal seam distances in circumnavigable worlds. A route crossing the seam has one owner and one toll record.

Render relative to a movable local origin. Rebase visual transforms, camera, particles and local collision proxies together between frames. Never rebase legal plots, routes, survey points or historical coordinates. Use a separate map projection for continental views. Test a camera following a ship over a wrap seam during an origin change and save.

A spatial index first filters horizontal bounds and altitude ranges, then checks exact footprint, surface or volume. A world column may contain a mine, city, bridge and canopy governed by different parties. A pointer hit carries the selected level and object identity. Cutting away the surface changes rendering and picking only.

### 6.2 Terrain, excavation and support

Store broad ground as tiled heights and material layers. Allocate local volumetric blocks for overhangs, underground works, caverns and deep cuts. In converted areas the volume owns the surface. Use shared edge samples and an explicit seam between representations. Store authoritative terrain edits and recovered material independently of generated meshes. Remeshing cannot create stone.

1. Sample the proposed sweep against terrain, deposit volumes, water, legal rights, protected roots and structural dependencies. Return estimated ranges where surveys are incomplete.
2. On approval reserve the affected space and authorized budget. Create excavation tasks with haul destinations. Order boundary work under one project revision.
3. At each completed cut, debit in-place material. Transfer usable output to a site stockpile, record spoil and reveal any newly connected chamber. Halt unsafe work before admitting ordinary travelers.
4. Invalidate local surface, support, drainage, utility, routing and line-of-sight data. Keep changed links unavailable until authoritative clearance checks finish. Rebuild visual geometry independently.

**Example.** A cut removes 100 tonnes comprising 60 usable stone, 25 soil and 15 spoil. Moving 40 stone to the castle leaves 20 on site. Canceling the next phase releases only unworked reservations. Restoring the hillside is a new fill operation once any output has left the site.

A support graph links room slabs, walls, bridges and occupied platforms to load-bearing anchors. Track load, capacity, redundancy and living tree health. Recalculate the affected connected component on construction, decay or root damage. Treat unresolved or cyclic support without a grounded anchor as unsafe. Show threatened occupants and mitigation before commitment. This is a gameplay approximation. Configure collapse separately from eligibility checks.

### 6.3 Environmental solvers

| System | Representation and update | Coupling and failure check |
| --- | --- | --- |
| Water | Catchments, river reaches, aquifers and reservoirs exchange volume through measured connections. Refine flood cells near development. | Account for rain, melt, infiltration, evaporation, withdrawals and boundary flow. Pair outflow with downstream arrival once. A dam changes downstream navigation and irrigation. |
| Quality | Track contaminant amount independently of volume. Transfer with flow and remove by treatment or documented decay. | Avoid invalid concentrations in dry cells. Preserve remaining deposits for later wetting. |
| Weather and seasons | Regional fields with local modifiers for altitude, shelter, canopy and underground exposure. Seed hazard opportunities separately by type. | Apply frequency and severity controls before scheduling effects. Disabled hazards cannot recur through background simulation. |
| Soil, crops and habitats | Track fertility, moisture, use, crop stage, harvest labor and habitat capacity. | A failed harvest changes available stock and expected prices. Protect seed reserves from routine sale. |
| Forests and animals | Use stand and population summaries outside detailed interactions. Retain named trees, lairs, breeding stock and unique creatures. | Promoting one tree removes its contribution from aggregate counts. A protected tree cannot be harvested by a distant forestry batch. |
| Underground districts | Chambers exchange air, heat, smoke and water through openings, vents and pumps. | Closing a shaft re-evaluates reachable exits and environmental supply. Respect simplified air and hazard settings. |

### 6.4 Streaming lifecycle

Request regional summaries ahead of the camera and prefetch along predicted travel corridors. Load terrain, route anchors and relevant proxies first, then full geometry and decoration. Keep a bounded warm ring. Discard results if their cell revision or requested world changed. A fast jump shows the correct low-detail site with placement temporarily disabled until precise geometry is ready. Unloading a cell releases render assets and derived caches after outstanding work completes. Its people and shipments keep their scheduled state.

## 7. Construction, parcels and roads

### 7.1 From drawing to work order

Use a shared plan representation for roads, master plans, castles, utility runs and district edits. Each item stores geometry, allowed substitutions, dependencies, protected anchors, cost range and approval status. Drafts spend nothing. A legal reservation can exclude development without supplying access. An authorized phase holds funds and requests labor. A completed section opens only after access and safety validation.

A dependency cycle, such as a material yard reachable only via its own unfinished bridge, points to the offending steps. Suggest a temporary pier, work camp or first-stage track. Partial approval includes prerequisite work explicitly. Canceling a project returns unused reservations. After a sale, occupancy or material transformation, undo becomes a priced compensating action.

### 7.2 Road geometry and behavior

Store a horizontal alignment, elevation profile and ordered cross-section stations keyed by distance. Represent lane direction, supported traveler classes, surface, roadside use, access schedule and clearance separately. Derive offsets, grade, transitions, earthworks, drainage, entrances and junction outlines. Reuse the same samples for preview, final acceptance and route constraints. Detect self-intersecting offsets and impossible tapers before building.

Split a physically connected intersection into incoming and outgoing movements. Crossing in plan alone creates no turn. Validate clear height, turning sweep, team length, loaded weight and grade. Respect locked corners on edits. When the parent road splits, remap historical links, occupancy, addresses and bookings to the correct intervals. Preserve a previous route for a traveler finishing an authorized, still-safe movement.

Transient wear accumulates along actual lawful shortcuts. Apply local recovery between uses. Crossing a threshold produces visible wear and a possible suggestion. Formalization creates a plan using the observed path. It confers no title or frontage until normal review succeeds.

### 7.3 Buildings and automatic development

Generate candidate parcels from accessible frontage, setbacks, usable terrain, support and boundaries. Clip against locked titles. Keep independently leasable units, ownership volumes, shared stairs and delivery points distinct. A building may have separate customer and freight access. A castle uses the same room and circulation graph, with gates, defense lines, evacuation, service doors and public areas as additional constraints.

Evaluate applications using the rule in effect for the intended use, unit and date. Show whether the district, parcel or explicit exception supplied it. The recommended strict household rule accepts a qualifying permanent member and keeps dependents together. Changing eligibility affects future applications. Route immediate displacement through an explicit lawful action.

Match households to usable vacancies and committed capacity before authorizing new supply. Rank eligible offers by affordability, travel, preferences and risk. Resolve competition deterministically, reserving household and unit together. Expire stale holds and re-evaluate failed matches. Preserve rejection reasons for the lot inspector. Ten requests with two matched vacancies and four committed appropriate homes leave four unmet requests.

## 8. Movement, logistics and network policy

### 8.1 Route layers

Maintain a coarse region and gateway graph, a directed transport graph of roads, waterways, lifts and portals, and local movement spaces at doors, junctions and yards. A transfer requires an actual interchange, compatible schedule, handler, available space and next leg. Treat a stair and a freight lift as different edges even when their endpoints coincide.

Use hierarchical best-first search with admissible lower bounds where available. A rapid portal or wrap seam may invalidate straight-line estimates. Use a conservative bound or zero when needed. Filter hard constraints first. Then rank legal routes by arrival, waiting, monetary cost, reliability, risk and traveler preference. Where later departure can be advantageous, include explicit waiting and compare alternative service departures. A regional corridor that fails local validation triggers alternate corridor search.

Cache by traveler class, load band, rights, known network, departure window and dependent revisions. A route through an opening boundary rechecks expected entry time at every constrained leg. Invalidate on relevant changes. Avoid rerouting an entire realm when an isolated footpath closes. Queued travelers keep position unless they actually leave or lose eligibility.

### 8.2 Junctions, gates and crowd capacity

Represent competing movements with conflict areas. Grant entry only with a clear exit or a holding bay. Apply rights, schedule, safety, priority and waiting age. Keep queue order, service already received and next completion durable. Model inspection as staffed service followed by assessment and release. A rider can pass a wagon only when physical and policy constraints permit. Detect repeated blocked cycles and identify a reachable retreat bay. Report a deadlock if no legal release exists.

Visual walkers may avoid one another within allocated space. Congestion, injury and actual throughput are resolved by simulation even when offscreen. A closed link refuses new bookings. Travelers already inside finish, retreat, hold or evacuate according to the closure cause. A structurally failed span takes precedence over normal grandfathering.

### 8.3 Lantern Street

At 08:58 a disabled wagon occupies one bay. At 09:00 stop new through freight on the market block. Keep the bay unavailable and open clear pitches. Route a newly arriving consignment to the riverside depot. Require porters for the last leg. At 18:00 allow reopening only where the route has cleared. At 20:00 apply entertainment permissions. When an emergency ends, evaluate the current schedule instead of restoring an expired rule.

Persist the obstruction, remaining repair work, crew, goods, permits and current calendar. Reloading at 09:01 cannot restore a missing wheel or duplicate flour. A late-running festival and an emergency use the explicit order of safety closure, emergency permissions within safe space, temporary civic event, regular schedule and standing default.

## 9. People, work and the economy

### 9.1 Citizens and families

Keep enduring identity separate from temporary activities. One exclusive physical activity owns the citizen's location. A job offer creates an obligation, not a second copy of the worker. Travel and care time compete with paid work. Track unmet needs over time rather than reevaluating every possible choice every frame. Reconsider decisions when a threshold is crossed, a commitment ends or a material change occurs. Retain the strongest reasons for choosing and rejecting offers.

Maintain dated household, parentage, adoption, marriage, employment, office and mentorship links. Separate biological compatibility from household membership, culture and legal relationships. Resolve family queries through the requested lineage types with cycle guards and a paged result. Index ancestors and descendants incrementally. A pending resurrection suspends disputed estate transfer while caretakers support dependents. Revival and inheritance settlement compete for a single terminal decision under the effective rules.

### 9.2 Orders, production and employment

Project demand by catchment and delivery horizon. Distinguish a family unable to buy food from a profitable sale opportunity. A business compares hiring, purchasing, reuse and investment with staff, delivery and cash constraints. Separate theoretical maximum output from actual production. Reserve inputs and labor for a batch. At completion settle consumed amounts, wages, output and waste. Interruptions retain remaining work or declared spoilage.

Businesses advertise offers using dated information. Match buyers by affordable delivered cost, quality, trust and fulfillment time. Record the transfer point specified by the contract. Goods can be owned by a merchant while physically held by a warehouse. Emergency requisitions require authority and a visible settlement entry. A change in public ownership changes future entitlement while preserving pending trades and employment.

**Counterexample.** A forge with full iron stores misses an order because Borin's stair closed. Trace the late batch to missing staffed hours, the missed shift, detour and blocked stair. Increasing iron inventory must not change the diagnosed limiting factor.

### 9.3 Public and private money

Separate cash, encumbered funds, expected income, expense, debt principal and interest. A 600-crown purchase with 90 of assumed debt pays the seller 600 and preserves the liability against the agreed debtor. The instrument specifies repayment and default terms. A public default does not erase private deposits or stock. Consolidating municipal and realm accounts eliminates transfers between them. Preserve original ledgers for inspection.

## 10. End-to-end acceptance case • The East Gate

Use this case to prove cooperation between routing, time, customs, government, accounting, observation, history and recovery. The following amounts are the GDD illustration.

| Boundary | Authoritative change | Required inspection or recovery result |
| --- | --- | --- |
| Departure | Reserve twelve crates of tools at Copperdeep, then transfer custody to the wagon on loading. | Source available stock falls by twelve once. No tariff yet. |
| Bridge | Record a two-crown bridge fee under the guild concession. | Guild receives two. The city receives nothing at this point. |
| Queue | Assign a waiting position and inspector. Bind manifest revision and effective treaty at assessment. | Show why this lane was selected and how many inspections are ahead. |
| Assessment | Twelve crates at 25 crowns give a value of 300. Five percent yields 15. A 40 percent rebate credits six. | Net duty is nine. The 300 valuation is not a sale. |
| Settlement | Debit nine from merchant, credit nine to city, issue one receipt and mark assessment paid in the same commit. | Merchant is down eleven in fees. A retry returns the same receipt. |
| Admission | Release when permission and space permit. At 09:00 the market closure can change onward routing. | Payment survives a detour. A new treaty cannot reprice an already settled charge. |
| Depot | Unload twelve. Split eight for a shop and four for storage. Send porters with the eight. | The warehouse cannot sell goods reserved for the porters. The merchant retains title until the agreed sale. |
| Delivery | Settle accepted sale, title and proceeds. Load purchased cloth for the return journey. | Trace each lot, the carrier and each financial beneficiary separately. |

Use an assessment identity scoped to the jurisdiction, entry episode, taxable consignment and levy. An amended manifest produces a linked adjustment with reasons. Re-entering on a later lawful journey creates a new episode. An insufficient balance leaves duty unpaid and the vehicle held, redirected to authorized bonded storage or withdrawn. Waiting is not a second arrival.

**Fault matrix.** Save before payment, after payment before gate release, after unloading and after partial sale. At each point reload twice, change camera, vary time speed and compare with an uninterrupted run. Also remove the destination, close a border and interrupt the save. The amount in all custody locations plus consumed or lost units must account for twelve. The city receives nine exactly once in the paid case. Search by merchant, gate, receipt or treaty must resolve the same assessment.

## 11. Services, magic and public authority

### 11.1 Network delivery

Reuse physical corridors across services but maintain separate capacity, direction, quality and failure rules. Roads constrain moving carriers. Pipes and mana conduits allocate continuous flow. Clinics, schools and shelters require reachable staffed appointments or spaces. A service area overlay shows connected, eligible, supplied, waiting and unreachable users separately.

For a utility interval, settle prior consumption, discover changed connectivity, apply generation and storage limits, reserve safety supply, then allocate remaining capacity by priority and fair share. Record losses, delivered amounts, unmet requests and binding links. Recalculate only affected components after topology changes. Validate constrained junctions against a small reference network before adopting faster approximations.

**Mana outage.** Generation of 100 cannot pass more than 30 through the eastern conduit. If the clinic receives 12 and the lift 15, lamps receive three of ten. The shortfall is seven. A local store with 21 usable units and sufficient discharge rate covers three such intervals. Publish the predicted exhaustion time. Reserve safe descent before admitting another passenger. Personal spellcasting draws on a separate pool unless a defined action connects it to public supply.

Resolve circular dependencies explicitly. A pump supplying a mana generator cannot restart from a fully empty grid without a reserve, alternate supply or manual crew. Display the dependency cycle and a feasible startup intervention.

### 11.2 Government, culture and succession

Resolve authority by legal scope, territorial volume, effective date, delegation and spending cap. A governor issuing a contract supplies a mandate and settlement budget. Revalidate both on acceptance. A later change of office ends personal signing power and preserves legal obligations. Store offices and enduring institutions apart from officeholders. An immortal ruler, cosmetic avatar and historical succession use the same institutional ledger.

Model treaties as versioned terms with signatories, affected rights, exceptions, remedies and supersession dates. A grievance refers to a witnessed fact or inherited account. Repetition, reconciliation, institutional teaching and contrary evidence can change its influence. Community membership alone confers no fixed hostility. Disabled warfare excludes military escalation while retaining negotiation, sanctions and civic development.

A festival is a recurring civic project with a calendar trigger, funding, participant bookings, venue and temporary policies. Check conflicts with emergency response, employment, travel and other festivals. Releasing reservations after cancellation must leave existing unrelated bookings intact.

## 12. Research, autonomous parties and conflict

Research records separate observation, learned technique, local capability and adoption. Daily work generates attributed observations. Institutions allocate study to selected priorities and independent interests. A doctrine may require several discoveries, an instructor and successful practice. Model rediscovery through authenticated artifacts, translation, demonstration and training. A destroyed archive removes access only where no alternate teacher or evidence survives.

A dungeon is a connected world location containing rooms, passages, hazards, inhabitants and evidence. The opening of a mine updates actual reachability. Survey knowledge advances only for witnesses and recipients of reports. A new breach may interrupt work even when hostile encounters are disabled. Offer containment, study or alternate excavation.

Parties choose contracts, roster, provisions, routes, retreat thresholds and tactics. Resolve encounters in bounded local steps at the same world time as city operations. Store participants, wounds, positions, supplies, intent, morale, retreat route, outstanding actions and random stream state. Spectating attaches a camera. No input from that camera can order a sword swing or reveal a hidden room to the settlement.

Strategic orders constrain commanders by area, priority, supplies and objectives. Mobilization releases civilian shifts, reserves equipment and creates actual supply demand. Evacuation claims road and shelter capacity. Resolve surrender, casualties, prisoners, repairs and custody of recovered goods through existing domains. Validate the same encounter watched, unwatched and after a mid-encounter save. If the player disables a threat mid-event, preview whether the current incident winds down or completes before applying the change.

## 13. History, knowledge, replay and exports

### 13.1 Separate stores for separate questions

| Store | Question it answers | Retention rule |
| --- | --- | --- |
| Live snapshot and recovery journal | What must resume exactly? | Keep enough to recover every retained playable checkpoint and latest durable commit. |
| Historical facts and intervals | What changed, where, when and who participated? | Preserve required identities, ancestry, occupancy, ownership, treaties, significant events and protected subjects. |
| Knowledge and evidence | Who knew or believed what, and when? | Preserve observation, transmission, receipt, source, reliability and loss of access. |
| Visual samples and change sets | What can a camera truthfully show? | Keep major changes and protected recordings. Budget optional poses and fine detail separately. |
| Derived search and summaries | How can the player find it quickly? | Rebuild from retained sources. Preserve summaries as primary records before pruning their underlying routine detail. |

A courier observes a ruined bridge on day 8 and reports on day 11. The day-9 factual map shows the gap while the council map still shows its previous survey. An observer can see the event immediately. A route planner for the council uses its own knowledge and reacts when a traveler discovers the obstruction. Apply perspective filtering before computing search suggestions, route hints or tooltip counts.

### 13.2 The miner's lantern

An ordinary serialized possession carries its creation, owner and custody references even before fame. At first daylight the discovery fact links the miner, equipped lantern, excavation and witnesses. Promote the lantern's known provenance and relevant evidence to permanent retention. A later transfer to a museum adds a custodian and possibly a new owner. Authentication can remain disputed. When an item was previously an anonymous batch, begin its individual history at identification and preserve only justified batch-level ancestry.

For any queried period, resolve the selected branch, then retrieve effective intervals and dated evidence. A reconstructed room uses geometry and ownership valid on that date. Missing visual information produces an explicitly labeled reconstruction or a written account. Never substitute the current castle silently for its earlier form.

### 13.3 Playback and publication

Build a read-only historical view independent of live execution. Support captured motion, reconstruction from retained states, map-only intervals and text-only evidence. Mark transitions on a coverage strip. A camera path chosen centuries later can render retained territory changes yet cannot recreate exact crowd behavior without samples.

Create an export job pinned to one revision and perspective. For an illustrated book, generate factual sentences from offline templates, link evidence, lay out maps and portraits, and separate player annotations. For a video, select a date-to-frame mapping, camera and overlays. Stream bounded frame batches to a validated encoder. Estimate disk use, support cancellation, retain an incomplete marker and publish a finished file only after validation. Expose missing assets and unavailable codecs before a long render.

## 14. Observer World Builder and visual scripting

Use the same validated placement and world operations for gameplay and authoring. Explicit editor privileges allow changes such as authored terrain, seeded families and pinned events. Record them as authored provenance. A test run forks a temporary branch. Closing it restores the exact editor draft unless the creator chooses a supported import of selected changes.

**Visual rule contract.** A graph contains typed triggers, conditions, selections, delays, objectives and permitted actions. Each node has a stable identity, named inputs, authority scope and plain-language preview. Validate references, connected types, unavailable assets, invalid dates, missing exits and loops with no time advance. Version running graphs with their save. Persist pending timers, local variables, completed objectives and previous firings. Effects use normal commands and transaction checks.

**The Last Ferry.** Start the recovery interval only when both banks have dependable food access. Schedule a single check 90 days later. If either bank fails, end that interval and record why. A stale timer references its original interval and cannot award completion to a newer one. At the deadline settle supply and access first. Grant the title and commemorative fact once. Save on day 89, reload and test both uninterrupted success and a last-day interruption.

**Content boundary.** Reject executable scripts and unrestricted filesystem or network actions in shared content. Apply limits to package size, expanded data, graph steps, concurrent timers, recursion, asset dimensions and generated objects. Quarantine invalid packages before activation. Suspend an over-budget graph with its triggering node and actionable diagnostic. Never drop unrelated simulation tasks. Distinguish a missing decorative substitute from a missing objective, dependency or legal rule.

## 15. Presentation and player experience

Render the current committed view plus predicted visual interpolation. Terrain, buildings and vegetation use reusable meshes, distance-dependent detail and grouped rendering. Customize visible residents from stable appearance attributes. Reserve detailed animation for nearby or selected people. When switching to street level, resolve the same door, floor and route used by the planner. Stream ahead during horse travel. If detailed geometry is unavailable, hold the viewpoint at a verified position and retain the option to return overhead.

| Interaction | Required data | Failure behavior |
| --- | --- | --- |
| Hover an empty lot | Rule source, failed filters, competing offers, dated demand | Show the last evaluation time and request a refresh after a relevant change. |
| Follow a favorite | Identity, current journey, branch and visibility | On death open the memorial. On lost contact show the last known report. |
| Compare plans | Revision-bound estimates, uncertainties, affected households | Mark stale differences before funding. |
| Inspect a shortage | Need, actual supply, failed delivery, causal link and remedies | Distinguish missing evidence from a confirmed cause. |
| Walk a multilevel hub | Collision proxy, floor, permitted connections and camera return point | Prevent falling through an unloaded deck. Restore the saved planning view on exit. |
| Scrub history | Perspective, date, coverage and historical geometry | Disable construction and provide a visible return to live time. |

Use data-driven labels and localized formats for units, dates, plural forms and names. Support scalable panels, remapping, keyboard traversal, reduced motion, captions, redundant visual warnings, patterns alongside colors and configurable pause rules. Derive sound emitters from activity. A market closing changes the mix of wheels, voices and musicians. Audio culling never changes occupancy or trade.

### 15.1 Procedural content pipeline

| Stage | Inputs and transformations | Retained output |
| --- | --- | --- |
| Development | Curate silhouettes, palettes, base meshes, rigs, motion clips and decorative parts. Generate painted materials and bake repeating details. Validate sockets, units, pivots and licenses. | Versioned kits, material sets and generators. Evaluate Blender and glTF for offline interchange. |
| World creation | Derive regional style, geology, foliage and existing settlements from partitioned seeds and authored constraints. | Durable placement, structural constraints and individual seeds for significant subjects. |
| Construction | Solve footprint, floors, entrances, supports and attachment points. Choose compatible walls, roof, trim and interior modules. | Authoritative shape and choices, dated modifications and reproducible recipe references. |
| Runtime | Generate visible detail asynchronously. Apply condition, weather, growth, repairs, cloth motion and season. | Persist lasting changes. Rebuild transient meshes, textures, animation poses and GPU buffers on demand. |

**Generation failure.** Resolve legal and structural geometry on the simulation side before construction. A decorative asset failure uses a compatible fallback and diagnostic. Invalid support, headroom or access blocks acceptance. An asynchronous result tagged with an old branch, asset revision or terrain revision is discarded. Retain the last valid view during replacement.

**Appearance across saves.** Key a generated variant by definition revision, dependency versions, seed, canonical parameters and locked component choices. Add detail tier and graphics profile only to derived cache keys. Preserve old recipes or a compatible baked representation for protected assets. Do not silently regenerate an old city with today's roof rules.

### 15.2 Graphics and performance strategy

Begin with a simple opaque pass, instanced repeating components, visibility culling, directional lighting, shadow cascades, painted ambient shading, fog and antialiasing. Add animated water, foliage, emissive windows, local lights, particles and selective bloom. Reserve transparent sorting for surfaces that need it. Treat real-time global illumination, ray tracing and virtual texturing as optional investigations.

Select detail by projected size and visibility with separate enter and exit thresholds. Preserve important silhouettes, roof colors, doors and support contacts from interior and street through neighborhood, district and map scales. Instance repeated parts nearby and group distant structures. Never merge selectable identities in the simulation. Build coarse terrain and navigation proxies before decoration. Bound generation work, uploads and eviction per frame. Track frame hitches and cold-cache behavior at the windmill, bridge and village gate.

**Verification.** Capture a fixed route with known seed, camera poses, time and settings. Compare silhouettes and legibility with the concept images. Use previous engine captures for visual regression. Compare native and browser results for functional equivalence with tolerance for shading differences. Measure CPU preparation, GPU time, memory peaks, draw submissions, upload backlog and generation latency separately. A missing GPU feature may reduce effects. It cannot change what a traveler can reach.

## 16. Save, recovery, upgrades and sharing

### 16.1 Recommended local format

Use a transactional embedded catalog, with SQLite as the initial candidate, for world metadata, checkpoint manifests, indexes and small records. Use separately versioned immutable compressed blocks for large terrain sections, simulation tables and recordings. Reference blocks by stable content identity and integrity digest. Keep an independent package format for exchange. Measure the complexity and performance against a single embedded store before final selection.

The manifest records world, branch, parent, rules and schema revisions, generation seeds, calendar instant, last included commit, block references, content dependencies, scenario state, recording coverage and validation information. A save includes holds, in-flight work, random occurrence counters, queued payments and unapplied due events. Never serialize engine scene handles, transient job pointers or stale path caches as authoritative state.

### 16.2 Durable publication

1. Capture a consistent boundary and pin its data pages. Continue play using changed copies within a memory cap. If necessary, use a visible brief pause instead of exhausting memory.
2. Prepare changed immutable blocks in staging. Verify sizes, integrity and dependencies. Complete durable writes before making the new manifest visible.
3. Commit the manifest and current-save pointer together. Keep the last verified generation. Only acknowledge success after the selected local durability policy has completed.
4. Recover from the last valid manifest plus complete subsequent journal groups for the same branch and revision. Ignore incomplete groups. Never replay groups at or before the snapshot boundary. Explicit historical loads stop at their selected revision.
5. Release unreferenced blocks only after checking every branch, pinned export, protected recovery point and in-flight save. Reconcile orphaned staging blocks after interruption.

A power loss may discard changes after the last durable point. Show its timestamp. During a disk-full condition keep the prior save, pause long historical jumps and offer to remove optional recordings. Never remove pinned ancestry to make room. A corrupted optional recording disables that recording. A corrupted required block blocks that revision and offers a verified predecessor.

### 16.3 Compatibility and imports

Use explicit schema versions per record family and a global rules revision. Migrate a copy in documented steps. Rebuild indexes and compare identities, population, obligations, balances, legal intervals and historical links before promoting it. A newer unsupported revision opens a compatibility message without changing the file. Preserve fixtures from every supported save version.

For world sharing, export the chosen branch and all referenced dependencies it is permitted to include. Exclude unrelated branches, local paths, credentials, machine identifiers and personal annotations unless intentionally shared. Inspect package paths, size limits, format, integrity and dependency versions in isolation. Show creator attribution and permissions. A new founder inherits the physical world and appropriate knowledge, not the exporter’s private map. No shared write-back is implied.

## 17. Performance and diagnostic plan

### 17.1 Trial budgets

These are proposed engineering gates to test once implementation is authorized. No benchmark has been run. Establish a reproducible reference machine before interpreting any result. First test a midrange Windows PC with 6 CPU cores, 16 GiB RAM, 8 GiB graphics memory and SSD storage at 1080p. Also test on a higher-end development machine to expose scaling limits. Neither profile establishes a minimum specification.

| Measure | Initial hypothesis | Response if missed |
| --- | --- | --- |
| Interactive rendering | Aim for 60 frames per second. At normal speed, 95th percentile frame time at most 16.7 ms in the reference village. Track 99th percentile and worst hitch separately. | Isolate simulation waits, main-thread preparation and GPU time. Reduce cosmetic work first. |
| Planning | Visible input feedback within 100 ms at the 95th percentile. Detailed route alternatives within one second on the test map. | Show provisional overlays, cancel superseded queries and limit recomputation. |
| Simulation | Process one simulated day in 120 wall seconds for the baseline trial and test faster settings separately. Track achieved speed and overdue mandatory events. | Reduce speculative work or cap requested speed. No skipped obligations. |
| Saving | Main interaction interruption under 100 ms at the 95th percentile on the baseline. Measure full durable completion separately. | Bound pinned pages, coalesce changes and profile block writes. |
| Memory | Trial ceiling of 8 GiB process working set and 6 GiB graphics allocations on the reference machine. Measure peaks during saves, imports and camera jumps. | Shrink streaming rings and optional caches before reducing active scope. |
| Correctness | Zero duplicated payments, lost protected identities, impossible ownership overlaps or unexplained material differences in controlled tests. | Block milestone advancement and retain the smallest failing world. |

### 17.2 Capacity estimates

Use explicit workloads before selecting representation. At 10,000 residents, an illustrative 512 bytes of compact current state per resident is 5.12 MB before indexes, relationships, route buffers or engine objects. A single extra 2 KB of transient route data per resident adds another 20 MB. Measure actual resident memory including allocation overhead.

At a constant 10,000 residents, one 64-byte record per resident per day for 1,000 years of 360 days would occupy 230.4 GB before indexing. At 200 significant 160-byte facts per settlement per day the same period would take 11.52 GB per settlement. Even selective recording therefore needs measured retention classes, compact intervals and summaries. Do not apply one detailed daily record per citizen across generated prehistory.

Measure stored bytes per simulated year separately for protected history, rolling operational data, terrain changes and optional visuals. Quote estimated future disk use before a long jump. If protected records cannot fit, stop before the jump and offer a shorter horizon or additional storage. Never silently downgrade promised identity retention.

### 17.3 Instrumentation

Capture a run identifier, seed, rules manifest, hardware, scenario, input sequence and simulation speed. Count active subjects by detail level, due events, queue age, route cache hits, invalidated links, worker time, commit conflicts, cell churn, memory high-water mark, save duration and bytes per year. Preserve bounded local traces around failures. A player-generated diagnostic report should preview included material and require an explicit sharing action.

Use a fixed camera route and input schedule. Warm up once, then compare at least five runs with cold and warm storage reported separately. For tiny sample counts report individual results. Compare matched runs with and without observation and after save/load. Distinguish simulated days per second from render frame rate.

### 17.4 Phase G • Graphical feasibility

The Development Roadmap defines G01–G12. G01–G09 evaluate the renderer, stylized lighting, terrain, water, procedural materials, buildings, vegetation, road geometry, characters and night scenes. G10 integrates the farming village. G11 stresses repeated districts. G12 evaluates the browser separately. Run X02, X03 and X05 headless investigations alongside graphics work. Reuse X01 and X04 for camera and stacked-space evidence.

Use the §17.1 reference scene and trial budgets, first with a cold cache and then with a warm one. Include a 720p reduced-effects run targeting 30 FPS and a 1080p native run targeting 60 FPS. Evaluate higher resolutions separately. Report hardware, actual frame-time distributions and visual tradeoffs. Browser performance is a separate result. No target is a hardware guarantee.

**Decision.** Proceed to A when the native village is recognizable across scale and lighting changes, functional geometry survives regeneration, and the measured cost fits the agreed budget or a documented revised profile. If it fails, isolate the cost and repeat before expanding. Report browser parity, reduced scope, viewer only or defer. A failed browser test does not invalidate the desktop result.

## 18. Verification and development sequence

### 18.1 Acceptance suite

| ID | Starting condition and intervention | Passing evidence |
| --- | --- | --- |
| V01 | Replay identical orders at different render rates, worker counts and camera positions. | Same normalized commitments, identities, balances and scheduled outcomes. |
| V02 | Move a caravan across a wrapped seam during an origin shift. Unload its departure cell. | One wagon, continuous location, no extra fee or renewed admission. |
| V03 | Stack a tunnel, shop and canopy parcel. Remove the canopy link. | Only dependent routes lose access. Property rights and surface leases survive. |
| V04 | Split an occupied road, approve a phased upgrade and cancel after selling excavated stone. | Occupants remain traceable. Sold material is absent from refunds. |
| V05 | Apply the exact East Gate fault matrix in §10. | All twelve crates reconcile, guild receives two and treasury nine for paid entry. |
| V06 | Close a stair before a shift and add a new ore shipment. | Forge identifies missing staff. Reopening the stair fixes access. |
| V07 | Block a water source, shed nonessential mana loads and disable storms. | Water balances close, safe descent is funded and no disabled storm occurs. |
| V08 | Save a party mid-breach and compare standing orders with the encounter off camera. | Same access, casualties, stock, discovery and contract obligations. |
| V09 | Attempt revival at the deadline and resume during an estate transfer. | Exactly one resolution. No double inheritance or duplicate citizen. |
| V10 | Stop a jump at a favorite's wedding. Branch before a later conquest. | Correct date, preserved original branch, no subsequent conquest knowledge in the new state. |
| V11 | Destroy a library. Compare day-9 and day-11 knowledge and render an incomplete replay. | Permanent records survive, evidence access changes and reconstruction is marked. |
| V12 | Break an import dependency, interrupt migration and exhaust disk during save. | Original world and last verified checkpoint remain usable. |
| V13 | Restart The Last Ferry on day 89 and trigger a graph cycle. | No duplicated award. The invalid rule is isolated with a diagnostic. |
| V14 | Run a peaceful underground settlement through succession, then a millennium archive query. | No forced surface link or warfare. Lineage, signatories, ownership and artifacts remain searchable. |
| V15 | Complete the opening with audio muted, color removed and exploration unused. | Essential warnings, controls and outcomes remain available. |

### 18.2 Stage gates aligned with GDD Chapter 14

| Stage | Hardest question | Minimum evidence before expansion |
| --- | --- | --- |
| G • Graphics | Can the Rust and wgpu renderer meet the approved stylized visual target? | G10 village and G11 density results. G12 reports browser options separately. |
| A • Market Road | Can one local simulation explain a household, a blocked delivery and a reliable restore? | Small valley, 100-person trial, two road materials, basic economy, stable time and identities. V01, V04 and V06. Include a tiny synthetic stacked cell and archive growth experiment early. |
| B • Three Neighborhoods | Can independent levels share supports and actual access? | Surface, underground and canopy, a lift, mixed tenancy and desire paths. V02–V03. Repeat at 1,000 residents. |
| C • Lantern Street | Do trade, daily schedules and government reconcile? | V05 and V07, public purchase and sale, destination closure and cold-load tests. Benchmark 10,000 residents before promising city size. |
| D • The Breach | Can discovery, fighting and optional magic operate without player takeover? | Castle excavation, party observation, peaceful alternatives and V08–V09. |
| E • Generations | Can the world survive long advances, collapse and branching? | V10–V11 and V14. Measure ten years, then a century, then a millennium. Distinguish live advancement from generated history. |
| F • Creator and release | Can a second player safely open a world and create a new story? | V12, V13 and V15, migration fixtures, exported history book and time-lapse coverage checks. |

A failing integrity check blocks expansion of the affected domain. A missed speed target prompts a scope or architecture review. Keep long-duration runs separate from short correctness runs and cap retained test artifacts. Protect minimal reproductions and discard repeated high-volume captures.

## 19. Principal risks and decision points

| Risk | Earliest warning | Recommended decision |
| --- | --- | --- |
| Watching changes history | Divergent gate receipts between observed and background runs | Move outcome decisions into shared simulation before adding richer animation. |
| Detailed world exceeds memory | Travel steadily increases resident cells or proxy count | Require bounded eviction and measure unload recovery before increasing area. |
| Time jumps become infeasible | Due-event density scales with every routine minute | Batch equivalent work, retain named exceptions and report achievable speed honestly. |
| Vertical world becomes inconsistent | A mesh opens before navigation or support is settled | Publish geometry and access under coordinated revisions. Disable affected work temporarily. |
| Permanent archive dominates storage | Projected protected data exceeds the available horizon | Benchmark compression, partition cold history and reconsider selectable scale with the player informed. |
| Content updates break worlds | Historical replays or scenarios require removed definitions | Retain compatible definitions, provide migrations and preserve original packages. |
| Project scope grows faster than validation | New tools rely on unproven simulation promises | Prioritize a functioning village and early stress experiments before full content production. |

**Before implementation.** Confirm the test machine and day pacing. Prepare the village comparison sheet and select the smallest market-road map. The architecture is selected for evaluation. Production limits remain open until the graphics and simulation trials.

## 20. GDD traceability

This map covers design families. It does not claim every content item has a final specification.

| GDD chapter and anchors | Primary TDD sections | Acceptance focus |
| --- | --- | --- |
| 1 • GV01–GV05, SET, FND, ADV, OPEN | 1–3, 5, 11–12, 15 | Optional exploration, advisor limits and accessible founding |
| 2 • WS01–WS08 | 4–8 | Generation locks, continuous travel, water, excavation, vegetation and layers |
| 2 • WS09–WS13, TIME, LIFE, BDR, HIST, ART, ARC, EDIT | 3–5, 9, 11, 13–16 | Date, ancestry, perspectives, evidence, editors and transfer |
| 3 • RC01–RC17 | 6–8, 10 | Plans, variable cross-sections, customs and disruption |
| 4 • Z01–Z15 | 4, 7 | Stacked parcels and mixed eligibility |
| 5 • D01–D15 | 7, 9 | Reservation, site selection and recovery |
| 6 • PPL01–PPL16 | 3–4, 9, 13 | Individual continuity and explainable household decisions |
| 7 • Commerce and finance | 4, 9–10 | Balances, taxes, custody and transfers |
| 8 • Logistics and trade | 6, 8, 10 | Multi-leg shipment and cross-border fees |
| 9 • Public services and magic | 6, 11 | Capacity, shortages, response and fallback |
| 10 • Government and culture | 9, 11, 13 | Treaties, delegation, memory and festivals |
| 11 • Knowledge, adventure and defense | 7, 11–12 | Research, parties, castles and strategic control |
| 12 • History and creation | 5, 13–16 | Playable branches, visual scripting and exports |
| 13 • Experience, art and audio | 6, 15 | Spatial continuity, accessible inspection and observation |
| 14 • Delivery and validation | 17–19 | Measured budgets, failure recovery and milestone gates |

**Revision record**  •  v0.1 revision 2 aligns with GDD Review 46. T01 supersedes the earlier general-purpose engine proposal. Phase G tests the custom engine and procedural asset pipeline. No prototype has been built.
