# Development Roadmap

**Fantasy Observer  |  A Fantasy City Builder  •  v0.1  •  December 18, 2026**  
Design baseline • GDD v0.2 Review 46 and TDD v0.1 revision 2. Trial values require validation.

**Approved direction • Review 46**  |  Observer Engine uses Rust and wgpu. Windows desktop first. Phase G tests the procedural asset pipeline and stylized, hand-painted fantasy look before the first playable village. Browser delivery through WebAssembly and WebGPU depends on G12. This revision covers design only.

**04 of 04  /  Delivery plan**  
This is a proposed sequence for AI-led development with the player directing design and reviewing outcomes. Scope, staffing, cost and dates remain open. Implementation requires a separate request.

## 1. Release strategy

The first useful outcome is a small market town whose residents can find homes, obtain food and recover from a blocked delivery. The long-term differentiators are vertical cities, traceable lives and centuries of consequences. Test a narrow example of each early. Defer the full catalogs of people, buildings, spells and scenarios until their underlying rules prove usable.

| Decision point | What the player can do | Investment decision |
| --- | --- | --- |
| Design baseline | Walk through paper scenarios and compare costs | Decide whether to authorize technical experiments |
| Technical viability | Observe repeatable time, identity, save and layered-world experiments | Measure scale and storage limits |
| G • Graphical feasibility | Explore a generated village from the windmill to a front door | Decide desktop readiness and record browser scope separately |
| A • First playable | Build and feed a settlement, follow a family and repair a route | Determine whether the basic city loop is enjoyable |
| B • Vertical village | Connect three levels and diagnose a failed transfer | Set practical limits on vertical construction and camera reach |
| C • Integrated demonstration | Follow a taxed shipment into a changing marketplace | Evaluate a closed external playtest and remaining scope |
| D • Fantasy systems | Design a castle, discover a cavern, handle a breach | Prove peaceful and dangerous paths are both worthwhile |
| E • Generational campaign | Govern settlements, watch citizens age and recover an artifact | Establish supported history and world sizes |
| F • Release candidate | Import, create, play, save, recover and export a world | Decide release readiness from evidence and remaining risks |

A is a first playable. C is the proposed integrated demonstration. Neither establishes commercial readiness. Do not treat the full vision as a fixed first-release promise.

## 2. How to use the backlog

Each ID below is a proposed work package. Within each phase the prerequisites are the earliest meaningful dependencies. A phase gate includes every listed package in that phase unless a scope change is explicitly recorded. A small experiment may use synthetic data ahead of its parent feature. It cannot substitute for the integrated acceptance test.

**Effort bands** describe uncertainty and coordination, not calendar duration. S is one bounded interaction or rule. M connects several records or screens. L crosses systems and should be split after its first experiment. X is an unresolved feasibility question that requires a decision before scaling. Limit active work to one main player journey and one bounded investigation.

**Reference key.** DA references the Data Architecture Document. SIM refers to the Simulation Design Document. UI refers to the User Interface Design Document. V01–V15 refer to the TDD acceptance suite. A signed-off gate includes a dated demonstration note, comparison to the expected result, known defects and an explicit proceed, revise or reduce-scope decision.

## 3. Phase 0 • Design and feasibility

### Work possible before programming

| ID | Design package | Exit evidence |
| --- | --- | --- |
| P01 | Freeze the baseline and record assumptions | GDD Review 46 and TDD v0.1 revision 2 linked to the four supporting drafts. Distinguish player decisions from proposals. |
| P02 | Paper-test the founding economy | Reconcile 24 residents, 8 households, 720 person-days, 1,000 crowns and a proposed hold of 600. Confirm the player can see 30 days of initial food and 400 uncommitted crowns. |
| P03 | Walk through the five interface mockups | A reviewer explains a blocked lot, a road phase, a gate receipt and a historical knowledge gap from the proposed screens. |
| P04 | Select measurement conditions | Record proposed hardware, active citizen count, normal day duration, test path, save size budget and maximum tolerable pause before performance claims. |
| P05 | Record scope exclusions and authorization boundary | Local single-player first. Separate later decisions for multiplayer, cloud services, dependency procurement and implementation. |

### Technical investigations after separate implementation authorization

| ID | Band | Requires | Experiment and decision |
| --- | --- | --- | --- |
| X01 | X | P01, P04, P05 | Define a repeatable capture route and comparison criteria for overhead, street, tunnel and canopy views. G01 supplies the renderer. |
| X02 | X | P01, P02, P05 | Repeat a delivery with a paused clock, accelerated clock, different worker ordering and no camera. Require equivalent normalized outcomes. |
| X03 | X | P01, P04, P05 | Measure compact current state, history growth, branch restore and one interrupted save. Choose the storage candidate and recording budget. |
| X04 | X | X01, X02 | In a headless spatial fixture, cut a tunnel under a shop with a protected canopy above. Move across the cell boundary. Confirm independent access, permissions and shared anchor coordinates. G10 checks visual continuity. |
| X05 | X | X02, X03 | Estimate distant simulation cost and compare repeated household updates with safe interval advancement. Document the first workload where time stops keeping up. |

**Stop conditions.** If the camera changes outcomes, fix simulation authority. If world history grows unsustainably, measure each retention class separately. If the engine cannot present stacked geometry at the trial scale, compare a smaller loaded area and a second presentation approach before producing additional artwork.

### Phase G • Graphical feasibility before the first playable

**Scope.** Establish the custom Rust engine and wgpu renderer against the ten approved concept references. Use the farming village as the first integrated scene. Pair graphics work with the headless X02, X03 and X05 experiments. Use X01 to define the camera route and X04 to check connectivity across layers. One developer can alternate those tasks. No production economy, combat, government or complete town simulation is required for G10.

| ID | Band | Requires | Experiment and acceptance evidence |
| --- | --- | --- | --- |
| G01 | X | X01 | Native Rust and wgpu frame, input, camera and repeatable capture. Record adapter, graphics limits, resolution and baseline frame cost. |
| G02 | M | G01 | Stylized sun, shadows, ambient color and fog. Verify roof and entrance readability in sunlight and shade. |
| G03 | L | G01 | Stream seeded terrain and animated river. Cross a cell boundary at street height without a crack or shifted bank. |
| G04 | M | G02 | Generate painted stone, timber and roof surfaces. Compare repeated tiles, color consistency and distant shimmer. |
| G05 | L | G04 | Generate cottage kits through the internal asset preview. Lock a door, reroll a roof, regenerate after reload and preserve the footprint. |
| G06 | M | G03, G04 | Vary trees, grass, crops and flowers. Demonstrate instancing, wind and distance changes without obstructing paths. |
| G07 | L | G03, G04 | Fit fences, dirt roads and a stone bridge to uneven ground. Check approach grade, visible gaps, alignment and clearance. |
| G08 | L | G02 | Combine curated character bases, rigs and motion with generated appearance. Show two distinct silhouettes walking and one livestock type moving. |
| G09 | M | G02, G05 | Transition daylight to dusk and night. Keep windows, lanterns and magical lights distinct without losing the lane. |
| G10 | X | G05, G06, G07, G08, G09, X04 | Integrate the village walkthrough below. Record native images, camera path, preparation time, memory and visual defects. |
| G11 | X | G10, X05 | Repeat districts at increasing density. Compare cold and warm runs, on-screen objects and simulated residents independently. Identify the first bottleneck and retest one mitigation. |
| G12 | X | G10 | Evaluate the shared scene through WebAssembly and WebGPU. Check loading, storage, memory, camera controls, visual losses and export. Record full, reduced, viewer-only or deferred scope. |

**G10 review route.** Survey ten to twenty varied cottages, a working windmill, fields, fences, animated vegetation, livestock, dirt roads, a river and bridge. Descend from an overhead view, cross the bridge, approach one marked cottage and return at night. Repeat after unloading the region. Try a road preview over grass. Preserve the same doors, route, structural features and identities. Use concept 02 as the principal reference and 01, 08, 09 and 10 for secondary checks.

**Native gate.** Review the fixed-route captures alongside the references. Record silhouette readability, material repetition, obvious intersections and abrupt detail changes. Apply TDD §§17.1 and 17.4 trial budgets. Compare headless outcomes with observed runs. Archive measurements and a proceed, revise or reconsider decision. A01 requires G11 and a successful native gate. G12 can continue independently and does not block Windows. If browser testing defers, preserve its rationale and never promise browser delivery.

**Package count.** 62 total across preparation (5), technical investigations (5), graphics (12) and A through F (40). X01 establishes the evaluation conditions. G01–G12 provide the graphics evidence. A remains the first playable city simulation.

## 4. Milestone A • The Market Road

**Demonstration.** Arrive with a mixed founding party. Draw a dirt road, paint homes, open a market, grow a first crop and watch a local delivery replace an import. Close one route, explain the shortage and recover. Save in the middle of the problem.

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| A01 | M | X02, X03, G11 | Shared clock, identity, commit history and save boundary. A pending action survives loading once. DA01, SIM01. |
| A02 | M | A01, X04 | One valley, camp, founding families, provisional supplies and rights. Skipping arrival preserves all counts. UI04. |
| A03 | L | A02 | Dirt and cobblestone roads, one junction, manual closure and connected entrances. A wall prevents physical access. DA02. |
| A04 | L | A02, A03 | Households, jobs, home selection, zoning and site reservations. Two applicants cannot claim one vacancy. DA03, SIM03–04. |
| A05 | L | A04 | Farm, outside supplier, market, stock reservations and reachable customers. A missed delivery leaves goods with the carrier. SIM05–07. |
| A06 | M | A03, A05 | Available funds, work orders, phase approval and cancellation. Completed work and consumed material stay accounted for. UI06. |
| A07 | M | A04, A05 | Inspector, alerts, family favorites, overhead and street observation. The same resident can be found after moving. UI05, UI08, UI14. |
| A08 | M | A06, A07, X05 | Repeat the village with 100 synthetic residents, a save during closure and accelerated recovery. Record load and response times. |

**Gate A.** Run V01, V04 and V06 using the small fixture, including a minimum stair and material-sale case where needed. Observe a newcomer attempting to house and feed a family in ten active minutes. Treat hesitation as a design finding. If players need a narrated explanation, revise the controls before adding systems.

## 5. Milestone B • Three Neighborhoods

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| B01 | L | A08 | Layer selection, cutaways, streamed cells and origin changes. A named traveler crossing a seam stays selectable. |
| B02 | L | B01 | Excavation, material recovery, support, protected trees, stairs and canopy platforms. A cut cannot duplicate stone. |
| B03 | L | B02 | Humans, dwarves and elves in layered mixed-use parcels. Test strict, preferred and open districts with one mixed household. |
| B04 | L | B02, B03 | Multileg transfers and freight lifts. Closing a stair affects workers and leaves an independent freight route open. |
| B05 | M | B03, B04 | Wear paths, formalization, tree naming, conservation and natural recovery. No unauthorized frontage appears. |
| B06 | M | B04, B05 | Walk and ride through connected districts. Run a 1,000-resident trial and compare loading, clarity and journey consistency. |

**Gate B.** Run V02 and V03. Verify a ship or route fixture at the wrapping seam. Find a forge, an upstairs tenant and a mine beneath the same address. Confirm each has the correct authority. Failure to read stacked space calls for better isolation and guided selection before expanding world height.

## 6. Milestone C • Lantern Street

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| C01 | L | B06 | Editable road sections, phase comparisons, variable width and legal widening. Lock a historic frontage and preserve its entrances. |
| C02 | L | C01 | Scheduled street, rerouting, working stalls, event override and clearing. Test the 08:58 obstruction through evening use. |
| C03 | L | B06 | Named merchant, foreign town, twelve crates, actual route, staff, queue and receiving depot. |
| C04 | L | C03 | Treaty terms, tariff assessment, bridge concession and balanced receipt. Reload before release with a paid assessment. |
| C05 | M | C02, C04 | Cargo splits and porter handoffs. Inspect eight delivered crates, four remaining and eleven paid crowns. UI09, DA-C. |
| C06 | L | C03 | Acquire a forge, assume disclosed debt, honor a pending order and resell it. Inspect both dated titles. |
| C07 | L | C01 | Water, sanitation, service coverage, mana networks, outages and emergency priority. Diagnose a seven-unit local deficit. |
| C08 | X | C05, C06, C07 | Run integrated V05 and V07. Benchmark 10,000 active residents plus distant obligations and compare results to the smaller scenes. |

**Gate C.** A reviewer can explain both tariff beneficiaries, verify the actual recipient of each lot and solve a market closure using two different remedies. The slower hardware profile gets its own result. Reduce the proposed active area or simulation speed if measured budgets fail. Preserve transaction correctness.

## 7. Milestone D • The Breach

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| D01 | L | C08 | Castle blueprint, floors, rooms, walls, moat and working gates. Trace recovered stone into a completed wall. |
| D02 | M | D01 | Geological survey, connected cavern, habitat and discovered evidence. An unobserved chamber remains undisclosed. |
| D03 | L | D02 | Research through work and directed study, independent adventurers, retreat, party spectating and recovery. |
| D04 | L | D03 | Injury, care, timed revival and estate. One person cannot simultaneously revive and pass assets to heirs. |
| D05 | L | D01, D03 | Optional strategic defense, evacuation, logistics, commander decisions and nonviolent equivalents. |
| D06 | M | D04, D05 | Repeat the same site with threats disabled, observed combat and offscreen combat. Validate V08, V09 and peaceful progress. |

**Gate D.** The mine's discovery has a physical cause. Voluntary exploration works without war. The player can keep building while the party travels and return to the same encounter. If combat production threatens city-building quality, limit encounter variety before sacrificing safe routes, agency or city management.

## 8. Milestone E • Generations

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| E01 | L | D06 | Family trees, long-lived witnesses, succession, adoption, advisors and mandate limits. Recover a founder through both family and property views. |
| E02 | L | E01 | Multiple settlements, trade fleets, governors, treaties, changing borders and independent town failure. Preserve signatories after succession. |
| E03 | L | E01, E02 | Material provenance, museum display, knowledge transmission, official accounts and commemorations. Trace a miner's lantern without inventing a missing owner. |
| E04 | X | E03 | Time advancement and archives. Measure ten years, a century and a millennium separately. Stop at a selected event and verify branch integrity. |
| E05 | L | E04 | Procedural historical eras, watchable generation, founding checkpoints, successor civilizations and reclaimed castles. Compare generated estimates with live records. |
| E06 | M | E05 | Validate V10, V11 and V14. Publish supported depth, storage estimates and representation limits to the design team. |

**Gate E.** A second civilization can visit a ruin, recover an object, consult a surviving witness and compare what was known against what happened. An earlier branch cannot inherit future facts. History retention must be measured before selecting public world-age options.

## 9. Milestone F • Creation and release readiness

| ID | Band | Requires | Deliverable and observable acceptance |
| --- | --- | --- | --- |
| F01 | L | E06 | Observer World Builder, templates, reusable roads, authoring history, validation and isolated tests. Publishing cannot change a source world. |
| F02 | L | F01 | Visual scenario rules, persistent timers and objectives. Interrupt The Last Ferry on day 89 and prevent an obsolete reward. |
| F03 | L | F01 | World packages, asset dependencies, attribution, independent branches and upgrade copies. An incompatible import leaves the original intact. |
| F04 | L | E06 | Illustrated histories, labeled reconstruction, selectable time-lapse coverage, progress, cancellation and export validation. |
| F05 | M | F02, F03, F04 | Repeat onboarding, large text, keyboard navigation, audio-off tasks, localization layout and immersive return controls. |
| F06 | X | F05 | Long-session performance, disk exhaustion, interrupted saves, regression fixtures, recovery and release decision. Run V12, V13, V15 and the full prior suite. |

**Gate F.** A second user can open a permitted shared world, start an independent civilization, understand missing assets, complete a scenario and export an account of play. Existing save upgrades preserve an untouched source. Recovery and accessibility are ongoing work from A, with a final integrated check here.

## 10. Dependencies and scheduling

```mermaid
flowchart TD
    P["Design review"] --> X["X • Parallel simulation trials"]
    P --> G["G01–G10 • Village"]
    X --> G
    G --> N["G11 • Desktop decision"]
    G --> W["G12 • Browser decision"]
    N --> A["A • Market Road"]
    A --> B["B • Three Neighborhoods"]
    B --> C["C • Lantern Street"]
    C --> D["D • The Breach"]
    D --> E["E • Generations"]
    E --> F["F • Creation and release"]
    X --> R["Save and history fixtures"]
    R --> C
    R --> E
    A --> U["Accessibility and usability checks"]
    U --> C
    U --> F
```

For one developer, work down the main chain and repeat the supporting checks at each milestone. If specialists join, interface studies, art direction and sound sketches can proceed from a frozen scene brief. Require the same identity and state contracts across streams.

**Forecast method.** After A, record actual effort per package, separating design, implementation, content, validation and rework. Estimate subsequent packages using observed comparable tasks. Maintain optimistic, likely and adverse ranges. Keep unresolved X items separate until timeboxed investigation yields a decision. Reforecast after B and C. No date can be justified yet from this design alone.

## 11. Scope pressure and decision rights

| Pressure | First reduction to consider | Preserve |
| --- | --- | --- |
| Excessive world memory | Fewer simultaneously rendered cells, lower decorative variety | Identity, route continuity and branch ownership |
| Expensive history | Reduce optional recordings, summarize routine closed orders | Protected ancestry, significant facts, occupancy and provenance |
| Too many complex controls | Collapse low-use tools and supply stronger presets | A path to advanced editing and clear explanations |
| Content production | Fewer cosmetic sets, examples and creature variants | Distinct planning choices and one complete example per supported system |
| Unreliable acceleration | Offer a lower maximum speed or shorter jumps | Correct deadlines, food use and event stops |
| Unproven distribution | Start with local package exchange | Independent copies, attribution and validation |

Any removal of approved gameplay, reduction in permanent records or change to multiplayer assumptions requires an explicit scope decision. Log the affected GDD section, evidence, alternatives and consequence before changing the baseline.

## 12. Evidence and closure

For each gate retain the smallest reproducing world, relevant settings, action sequence, expected and observed outcomes, machine profile and summary metrics. Avoid accumulating repeated captures and lengthy logs. Preserve one small pre-upgrade save per supported version. Classify irreversible data loss, duplicated transactions, inaccessible mandatory controls and missing protected histories as blockers.

**The next design review** can be completed entirely on paper. Walk the founding budget, the interrupted East Gate payment and the miner's lantern across the four documents. Record disagreements about behavior before any implementation work. All technical investigations and playable milestones remain future work.
