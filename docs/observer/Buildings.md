# Fantasy Observer | Buildings and daily life
## Proposed development plan for Alder Vale · 1 January 2027

**Acceptance question** — Can I follow any resident from waking to sleeping, understand what happened to them, and recognize how the town I built shaped their day?

Start with the riverside house in the owner's screenshot. At 08:14 the resident stands between one bed and a writing table. Keep the warmth, colors, books and view of the water. Give this room a credible role. It could be a lodger's room above a bakery, a family's bedroom or a scholar's room beside a shared kitchen. Follow that person out of the room and find the rest of their life.

This document proposes design and delivery decisions. Dimensions, new activities, spaces and future peoples are planning targets. No implementation or change to game rules is authorized by this document.

## 1 · What to keep and what to change

Keep the paused empty start, zoning and automatic private development, individually placed civic sites, the existing economy, family history, terrain layers and the overhead, third-person and first-person cameras. A player should be able to build a believable town without placing furniture or managing individual schedules.

| Finding in the current game | Consequence for the plan |
|---|---|
| A home allows width + depth + 1 + grade, capped at six. The ordinary surface cutaway shows one bed. | Give every normal sleeping place an actual location. Distinguish current residents, normal capacity, guests and temporary overcrowding. |
| Small rooms can scale down the followed person. A visit picks the first room and interpolates toward preset spots. | Hold body scale constant. Give every occupant a continuous route to an actual destination. |
| A plot can grow, change operator, gain a loft or share its map position with another property. | Keep separate identities for address, property, unit, household, room and furniture. A family can move without taking the building's history with it. |
| All nine commercial venue identities currently retain a grocery function. Venues have 8–32 nominal seats. | Keep food access during conversion. Show a real sales point or deliberately rebalance supply before removing the function. |
| A 3×3 hospital has a nominal capacity of 1,000. A 3×3 racing venue has 96 base spectator places. | Audit units before sizing. Separate catchment, daily service, staffed beds, event tickets and simultaneous occupancy. Never generate 1,000 beds solely from the existing number. |
| Activities, economic outcomes and visible gestures currently have different levels of detail. | Make one simulation decision drive the timetable, journey, animation, inspector and outcome. Watching cannot create a second transaction. |

**Scope rule.** Cover the active Alder Vale game, including rare, upgraded, temporary, outdoor and stacked sites. Separate historical demo assets from playable content. Keep future designs clearly marked until their population, art and gameplay exist. Decorative structures can be inaccessible if their purpose is evident. A bridge needs crossings and maintenance, not an invented living room.

## 2 · Proportions that can be tested

Use metres as the authoring reference. First measure the current tile, body rigs, camera eye height, road, cart, boat, furniture and animation reach together. Keep the underlying grid if a consistent conversion works. Compare a larger parcel, a second floor and a combined lot before changing the world scale. Record how each affects starter affordability, farmland, travel time, population density and frame time.

| Calibration scene | Initial target for a human-scale reference |
|---|---|
| Standing adult, seated adult, sleeping adult | Reference adult around 1.75 m. Check feet, eyes, knees, hands and pillow contact against actual rigs. |
| Single and double beds | About 1 × 2 m and 1.6 × 2 m. Reserve bedside access, bedding and a route to the door. |
| Entrance and passage | Start around 1 × 2.1 m clear opening and 1.2–1.5 m domestic passage. Widen for larger bodies, passing, loads, crowds and stretchers. |
| Kitchen and dining | Check that a cook can turn with a pot, an occupied chair pulls back and a second person can reach the exit. |
| Floors and stairs | Start with 2.5–3 m clear rooms. Budget structure, stair run, headroom, landings, rails, roof pitch and chimney. Verify in first person. |
| Street to doorway | Check a pedestrian, loaded cart, stoop, shop queue, passing traffic, rain shelter and door swing together. Include steep banks and raised foundations. |

**Illustrative family cottage.** Try an exterior of 9 × 9 m before porches. Allocate roughly 24 m² for cooking and gathering, 12 for adults, 12 for children, 5 for pantry, 4 for washing, 7 for entry and circulation. That leaves 17 m² for walls, hearth, built-ins and adjustment. Test two adults in a double bed and two children in singles. A direct path from the entrance to the hearth leaves the bedrooms private. A rear door leads to water, fuel, a privy and a garden. If the site lacks a yard, show the shared facilities and routes residents actually use.

A one-room dwelling remains valid when the household fits. Require sleep, food preparation or access to meals, warmth, water, hygiene, storage and a clear exit. Allow shared services and period-appropriate arrangements. A cramped household should look cramped and know why.

## 3 · Delivery sequence

Each phase ends with a playable check, evidence and a decision about what to change. A phase can span several work sessions. The first four phases are the first investment decision. Do not mass-produce layouts before that review.

### Phase 0 · Inventory and baseline

- Reproduce the screenshot composition on a fresh riverside lot. If the original save is available, record its actual household and grade separately. Capture the same street, cutaway, first-person and distant views with a resident standing and lying down.
- Reconcile every build menu entry, development result, service, upgrade, world-generated site, cultural variant and event structure against sections 5–7. Record source, availability, footprint, occupants, advertised capacity and units, staff, deliveries, entrances, operating hours, emergency use and fallback for each.
- Benchmark an empty start, 40 residents, approximately 600 residents and a stress town of at least 3,400. Record simulation throughput, frame-time distribution, memory, save size, load time, trip duration and unmet needs at 1×, 4× and 12×.
- **Exit** — Every known site has a named row or explicit exemption. Capture a list of ambiguous units and unverified site types. Preserve repeatable test towns and camera positions.

### Phase 1 · Physical scale and land budget

- Build a future calibration street with a narrow frontage, riverbank, ordinary home, shop, school, bridge, cart and tree. Compare two plot strategies under the same treasury and population. Measure the full journey from bed to job.
- Establish body envelopes for children, adults, elders, varied builds, clothing, carried loads and mobility aids. Separate usable space from visual trim and roof overhang. Review hands on counters, feet on stairs, eye lines and ceiling clearance.
- **Exit** — Approve comparison views at ordinary play zoom, close cutaway and eye level. No threshold changes a person's size. The starter settlement can still feed, house and employ its first families.

### Phase 2 · A building that stays the same inside and out

- Start with the family cottage, a compact lodging and a bakery. Generate an exterior and interior from one plan. Reserve openings, stairs, access and service routes before adding furnishings. Fit rooms together by function, then decorate.
- Model street → parcel → entrance → floor → room → usable side of object. Distinguish public, household, staff, patient, guest and delivery access. Windows must correspond to real rooms. Mark open yards, bridges and platforms as usable spaces.
- Reject impossible layouts. Try another orientation, smaller program, legal expansion or leave the lot undeveloped with an understandable reason. Preserve stable room and object identities on reload.
- **Exit** — Walk every required route, rotate through all camera directions and verify every door, bed, chair, hearth and counter. Test at least 100 generated variations per prototype, including awkward corners and mirrored plans.

### Phase 3 · People moving and acting together

- Connect outdoor travel to doors, stairs, rooms, furniture and yards. Add approach, reserve, wait, use, release and clean-up behavior. Connect movement to sitting, lying, lifting, reaching, opening, carrying and handing over.
- Use a short wait, an alternative or a reschedule when a place is occupied. Release reservations after collapse, cancellation, departure, reassignment or demolition. Keep household members present when switching whom the camera follows.
- Make roofs and near walls clear the sightline to the followed person. Keep the floor below visible where safe. On stairs, transition once and preserve orientation. Give free inspection a floor selector independent of the world layer.
- **Exit** — Two people pass at breakfast, a third leaves and a fourth returns. Block the normal door and observe rerouting or a reported delay. Save mid-stair and mid-meal. Resume without duplicate food, occupants or reservations.

### Phase 4 · First playable neighborhood and review

- Place the riverside home, a lodging, family cottage, stone hall, treehouse, farm, bakery, market, school and clinic on one connected network. Include one mixed household, several shifts and a visitor. Use one functional example of each before expanding variants.
- Follow a baker, a child and a cross-layer commuter independently through the same day. Observe an evening meal from the doorway, switch to another member, then return next morning. Repeat with a closed stair and a delayed delivery.
- **Exit** — A viewer can tell where everyone slept, who prepared breakfast, why someone was late, what was produced, who paid and where everyone went that night. Inspect the same events from the household and employer. Compare a watched run with an unattended run.
- **Decision** — Review scale, camera comfort and interest over a full day. Re-estimate remaining work from time actually spent on the first home, first workplace, second variant, navigation failures and performance. The earlier 45–90 hour estimate is unverified.

### Phase 5 · Homes, wealth and generations

- Complete the housing catalog below. Connect available sleeping places, rent, affordability, crowding, moves, guest stays, inheritance and emergency accommodation. Give people preferences for rooms, seats and possessions.
- Renovate in stages. Keep safely occupied rooms or arrange temporary moves. Retain recognizable parts of an older house, family belongings, memorials and an address history.
- **Exit** — Follow a birth, a growing child, an adult leaving, a lodger arriving, an elder needing easier access and a succession. Test both prosperity and displacement. A new bed requires enough space to use it.

### Phase 6 · Private work, food and trade

- Complete all private venue identities and growth stages. Trace one meal, one tool and one coat from source to use. Connect schedules to staff attendance, workstations, deliveries, inventories and closing routines.
- Separate sales, preparation, noisy or hazardous work, storage, visitors and loading. Keep existing ownership, financing and freight accounting. Check whether output is measured per tick, shift or day before binding it to activity.
- **Exit** — A missing worker, late cart, closed counter and full store each produce different observable consequences. A replacement worker can resume a task. No goods appear twice.

### Phase 7 · Care, learning, government and culture

- Complete the school, clinic, all standard and signature institutions and their expansions. Test normal operation, opening, closing, reduced staffing, shortages and a busy event. Relate existing cultural bonuses to correct units.
- **Exit** — Pick any institution and identify its purpose from activity alone. Trace a patient, student, petitioner, employee and visitor from arrival through departure. An empty public building has an explanation.

### Phase 8 · Sports, travel, defense and emergencies

- Complete sports venues, castles, transport, frontier and temporary sites. Model preparation, event peaks, queues, evacuation, closing and restoration. Test peaceful use with conflict disabled.
- **Exit** — Follow an athlete and spectator through one event, a cart through a lift and a displaced family into shelter. Interrupt each journey once. Test a blocked gate and a damaged occupied building without trapping residents indefinitely.

### Phase 9 · All peoples and mixed settlements

- Carry Human, Dwarven, Elven and mixed cases through phases 1–8. In parallel with catalog work, prepare the five additional design profiles in section 4. Introduce each in a separate playable review once its body, household and residency rules are ready.
- **Exit** — Every supported people can live, travel, work, study, trade, receive care and take part in civic life wherever eligible. Test ordinary and exceptional bodies in one another's architecture. Record planned-only entries separately until they pass.

### Phase 10 · City scale, continuity and release review

- Repeat the baseline at all speeds, then run seasonal, multi-year and generational trials. Test simultaneous sporting crowds, wet weather, closed crossings, renovations and repeated camera changes.
- Review fresh starts, current-build saves, interrupted loads, replay, pause, undo where supported and invalid layouts. Decide explicitly whether older experimental towns receive conversion or a clear version message. Never silently rewrite a player's only save.
- **Exit** — Meet section 9, review any performance or economic regressions, and obtain player assessment of comfort, readability and interest before calling the milestone complete.

## 4 · Peoples, bodies and cultures

Treat ancestry, individual body, age, architectural tradition, home location, profession, wealth, citizenship and faction as separate choices. A dwarf can teach in the canopy. A human can live underground. A family may buy an existing house without rebuilding it in a different style. Zoning eligibility for new residents and owners stays distinct from public access and employment.

| People or household | Architectural opportunities | Required observation test |
|---|---|---|
| Humans · live | Riverside cottages, narrow townhouses, courtyards, flexible lofts, civic masonry | A tall visitor reaches a low hall, uses shared facilities and sleeps in a suitable guest bed. |
| Dwarves · live | Surface stone cottages, ventilated galleries, rock-cut halls, short reaches, sturdy work areas | Follow a resident up to a surface job and back underground with a parcel. Test high counters and public stairs. |
| Elves · live | Woodland homes, orchard terraces, supported tree rooms, bridges and sheltered landings | Carry food across a bridge, host a surface visitor and find a route after a support path closes. |
| Gnomes · proposed expansion | Compact workshop courts, adjustable benches, shared tool stores and quiet upper rooms | A small resident uses a public counter and works alongside a taller colleague. Test sightlines over railings. |
| Halflings · proposed expansion | Hillside burrows, farmsteads, gardens and daylight courts | Fit the house into sloping terrain, drain the entrance, admit a tall guest and take produce to market. |
| Draconians · design commitment, future playable coverage | Town homes, larger turning areas where needed, urban estates and civic chambers | Confirm anatomy before sizing seats, beds and doors. Test property ownership, office, ordinary errands and mixed seating. |
| Orcs · proposed expansion | Urban houses, courtyard compounds, open work yards and private quarters | Follow a healer or official through a mixed district, including school pickup and a public meeting. |
| Goblins · proposed expansion | Urban lodgings, modular shops, dense courts and shared workspaces | Follow a shop owner receiving deliveries, attending a guild meeting and hosting neighbors. |
| Mixed ancestry and multicultural households | Multiple reach heights, shared spaces, personal fittings, renovations and inherited traditions | One family of different heights uses the same home at the same time. Check child growth, changes of ownership and a visiting elder. |

The current adult/elder thresholds are 18/65 for humans, 20/100 for dwarves and 24/180 for elves. Preserve existing mixed-ancestry age rules unless reviewed. Define future growth, gait, reach and aging from approved designs. Do not infer a universal occupation, alignment or sleep pattern from ancestry.

**Full dragons** remain distinct from Draconians. Plan lair access, delegation visits, tribute or trade handoff and an outdoor meeting area. Ordinary town residency remains an open world-design choice. Treat visitors, adventurers, mounts and creatures according to their actual status. Visiting does not add a resident to the census.

**Cross-coverage** — For each usable site test all supported bodies and life stages in eligible roles. For each architectural tradition test native occupants, a visitor from another people, a mixed household or crew and an unusual combination of stature and carried load. Run exhaustive clearance checks and sample representative animated combinations. Include first-person eye height. Record why any combination is intentionally unavailable.

## 5 · Homes and private businesses

The following spaces and actions are proposed design requirements. Areas are indicative total enclosed floor area across floors, excluding gardens. They are starting points for fitting furniture and activities. Wealth can buy light, privacy, craft, staff or grounds without adding residents.

| Residential grade | Trial area | What changes in daily life |
|---|---:|---|
| Cottage | 25–45 m² | Hearth, sleeping nook, chest, washstand, food shelf, small table. A couple can pass while one cooks. |
| Improved cottage | 40–65 m² | Separate sleeping room, pantry and work corner. Receive a guest without exposing the bed. |
| Family house | 65–100 m² | Separate adult and child sleeping spaces, common table, washing and storage. Morning departures overlap. |
| Prosperous home | 95–150 m² | Study or craft room, better kitchen, private wash area and guest space. Host supper. |
| Manor | 150–250 m² | Hall, household wing, pantry, kitchen yard and service access. Staff arrive and leave on shifts if employed. |
| Mansion | 240–400 m² | Reception suite, private chambers, library, laundry and guest wing. Separate a gathering from bedtime. |
| Grand estate | 350–650+ m² | Main residence, work buildings, gardens, stores and visitor rooms. Show grounds care and deliveries. |
| Family compound | Site-specific | Related dwellings around a court with independent entries and shared gathering space. Preserve legal household boundaries. |
| Lodging house | Per rentable room | Lockable rooms, assigned beds and trunks, common kitchen, washing and host space. A tenant can move without displacing others. |

Apply these programs to cottage, stone cottage, Elven cottage, underground stone hall, canopy treehouse, loft and waterfront variants where structurally plausible. Keep lofts distinct from separate world layers. Support exclusive and shared parcels. Treat a home above a shop as a proposed mixed-use extension with independent access, rent, fire escape and quiet hours. Temporary hosts, leased camp capacity, cabins and shelter beds each require a real destination.

### Commercial identities

Keep the building form (shop, gem exchange, canopy market), the business (below), and the development stage independent. A canopy bakery needs an oven solution appropriate to its platform. A stall may receive baked goods from a production site. It cannot claim an oven it lacks.

| Venue | Spaces and routine | Pressure to test |
|---|---|---|
| Market | Stalls, scales, receiving bay, covered stock, customer lanes. Unload, display, sell, pack away. | Night market and a delayed cart |
| Pub | Small bar, stores, social tables, darts lane. Serve, converse, collect cups. | Darts league with safe passing room |
| Restaurant | Pantry, kitchen, serving pass, dining, dish return. Seat, order, cook, serve, clear. | Family supper and absent cook |
| Bakery | Dry flour store, kneading bench, proofing, oven, cooling rack, counter. Start early and sell batches. | Pastry tasting without blocking everyday sales |
| Inn | Reception, common room, kitchen, guest beds, linen store and luggage space. Check in, eat, sleep, clean. | Late traveler after dining closes |
| Tavern | Larger bar, kitchen, common tables, performance area. Set up, serve, host and close. | Bard night while staff carry trays |
| Tea house | Water, heated preparation station, shelves and quiet seating. Brew, share, wash. | Ceremony alongside ordinary customers |
| Brewery | Ingredient store, heated vessels, fermentation, barrels, tasting and loading. Track batches over time. | Harvest fair during production |
| Banquet hall | Receiving kitchen, movable long tables, dance floor, coat storage. Prepare, feast, rearrange, clean. | Guests leave while cleanup begins |

Reconcile event seats with standing places, queue space and table service. The existing event counts are a balance input. For a tiny venue, cap attendance, use a legal courtyard, schedule sittings or require expansion. Keep a public retail point wherever the food model assumes one.

### Production and growth

| Site or specialization | Functional spaces and proof of use |
|---|---|
| Farm | Fields, seed and tool storage, produce staging, barn or shed where justified. Sow, tend, harvest, eat, load and maintain in winter. |
| Mushroom farm | Humid growing beds, water, clean racks, baskets and underground collection point. Separate foot traffic from carts. |
| Orchard | Tree rows, ladders, sorting tables and fruit store. Keep tree access through seasonal growth. |
| Windmill | Grain intake, millstones, sack hoist, flour storage and safe sail clearance. Connect actual deliveries before claiming flour production. |
| Quarry | Working face, tool shelter, cutting bench, stone stacks and cart ramp. Keep pedestrians out of the cutting zone. |
| Ore mine | Supported workings, tool issue, ventilation, ore staging, walking exit and freight lift. Account for miners during a closure. |
| Resin grove | Tapping points, collection vessels, covered store and a route that preserves trees. Deliver to woodcraft. |
| Workshop | Raw stock, benches, assembly, repairs, finished goods and dispatch. Show stone goods and furnishing commissions. |
| Private forge | Fuel, ore, furnace, anvil, quench and cooling rack. Hand tools off to a carrier. Separate from the municipal forge. |
| Woodcraft studio | Resin and material storage, carving bench, assembly and curing. Keep a clear loading route. |
| Textile chain | Trace flax from farm to spinning and weaving at industry, then fitting and coat finishing at market. Distinguish workstations from a separately zoned business. |
| Gem exchange and canopy market | Provide appraisal and secure storage or supported stalls and bridge access alongside the active venue's actual function. |

**Seven stages per development chain** — Require the following existing stages to pass placement, staffing, growth, closure, change of use and inspection. Early sites can share off-site services when the route and provider are visible.

- Commerce — Market stall → Small shop → Merchant shop → Trading house → Merchant hall → Grand emporium → Trading complex.
- Industry — Artisan workshop → Established workshop → Craft yard → Guild workshop → Manufacturing yard → Great works → Industrial complex.
- Farming — Smallholding → Established farm → Productive farm → Large farm → Prosperous farm → Farmstead → Agricultural estate.

Each expansion must show what the investment bought. Examples include a second usable workbench, a dedicated loading court, more dry storage or a private office. A closed business can leave a large empty shell. Reopening should reuse the address and validate the new operation.

## 6 · Civic and sports checklist

Every row needs a recognizable exterior, a believable operating space, a staffed and unstaffed state, opening and closing behavior, a capacity unit, an arrival route and a visible result. Use the actual rules for who may enter. Test Human, Dwarven, Elven, Multicultural and Auto-selected styles where available. Preserve the identity of signature structures.

| Site | What a viewer should see | Critical check |
|---|---|---|
| School | Children hang belongings, take seats, study, play outside and go home. Teacher moves between desks. | Classroom extension adds usable places and circulation. |
| Clinic | Intake, waiting, examination, supplies and recovery. A patient leaves with care instructions. | Ward adds beds. Trauma wing changes treatment flow. |
| Town Hall | Public counter, council chamber, records and office. Petitioners wait and officials deliberate. | A council meeting leaves the public counter accessible. |
| Bank | Teller, queue, private consultation, ledger and secure store. Clients deposit or borrow. | Transaction recorded once, vault restricted. |
| Granary | Covered intake, scales, bins, preservation and dispatch. Staff turn and issue stock. | Incoming and outgoing carts can pass. |
| Hospital | Triage, wards, treatment, supply, laundry and staff relief. | Distinguish treatment coverage from occupied beds. Test stretcher access. |
| University | Lecture rooms, study, research benches and faculty offices. | Students and researchers can work concurrently. |
| Guild hall | Commission board, meeting room, training benches and tool stores. | An apprentice can observe without taking the master's workstation. |
| Temple | Sanctuary, altar, offering area, quiet room and relief distribution. | Ordinary worship continues during relief work. |
| Library | Catalog desk, stacks, reading seats and preservation area. | Follow one book from shelf to reader and back. |
| Arcane academy | Teaching space, protected practice area, research and warding equipment. | Separate students and hazardous practice. |
| Dwarven forge | Shared hearths, demonstration anvils, supply yard and instruction. | Civic craft activity stays distinct from private output. |
| Elven grove | Living paths, healing clearings and gathering spaces. | A patient can reach care while a gathering is underway. |
| Watch house | Duty desk, equipment, map, rest bunks and street exit. | Shift handoff and patrol return. |
| Fire station | Watch point, water, tools, crew room and clear dispatch yard. | A call interrupts a meal and frees the seat. |
| Soup kitchen | Receiving, pots, queue, meal counter, tables and washing. | Trace a ration during a shortage. |
| Night shelter | Intake, dry belongings, sleeping bays, wash area and exit. | An occupied bed cannot be allocated twice. |

### Signature institutions

| Tradition | Site | Space, action and proof |
|---|---|---|
| Human | Grand Exchange | Trading floor, order desks, goods samples and settlement office. Match an order and dispatch it. |
| Human | Royal Mint | Secure intake, assay, dies, pressing and counted storage. Reconcile a batch with treasury rules. |
| Human | Engineering College | Drafting hall, model tables, workshop and test yard. Follow a design to a trial. |
| Human | Merchant's Council | Public lobby, chamber and contracts archive. Hear a delegation and record a decision. |
| Human | Grand Cathedral | Nave, processional route, side chapels and service rooms. Handle a crowd and a quiet visit. |
| Dwarven | Great Forge | Multiple furnaces, crane clearances, team floor and cooling yard. Observe coordinated work. |
| Dwarven | Rune Workshop | Blank storage, inscription benches, testing and secure finished pieces. Follow one enchantment. |
| Dwarven | Deep Vault | Controlled entry, counting chamber, guarded stores and transfer point. Trace authorized access. |
| Dwarven | Stonemason's Hall | Block yard, templates, dressing benches and lifting access. Follow a stone commission. |
| Dwarven | Hall of Ancestors | Memorial gallery, family records and gathering chamber. A family returns to a remembered name. |
| Elven | Sacred Grove | Resting glades, ceremony circle and care paths. Separate quiet recovery from public movement. |
| Elven | Moonwell | Water's edge, observation platforms and research alcoves. Show mana study at an appropriate time. |
| Elven | Ancient Archive | Protected stacks, copying desks and consultation rooms. Track a requested record. |
| Elven | Circle of Druids | Herb preparation, consultation clearings and teaching circle. Follow a patient through care. |
| Elven | Tree of Life | Root sanctuary, gathering terraces, tended paths and rest areas. Maintain access during a festival. |

### Sports and gatherings

| Site | Specific spaces and activity |
|---|---|
| Skyball stadium | Professional venue with a built-in seating bowl for 240 spectators. Check admission with and without gate staff. |
| Skyball arena | Team preparation, field, officials, spectator entrances and stands. Watch a substitute join and return. |
| Drake racing grounds | Pens, feeding and care, staging, track, finish and spectator separation. Follow a handler before and after racing. |
| Rune capture field | Team staging, objectives, reset crew and protected sightlines. Show a round reset. |
| Moonbow archery range | Bow storage, shooting line, targets, backstop and spectators. Retrieve arrows between rounds. |
| Grand craft pavilion | Material issue, competing benches, judging, exhibits and visitors. Trace a finished entry. |

Test grandstand expansion, a local contest, regional cup, cancellation, setup, practice, ticket or visitor accounting, departure and next-day cleanup. Do not silently convert aggregated attendance into permanent named citizens. If individual visitors are introduced, reconcile them against the existing total.

## 7 · Other sites and exceptional states

| Site family | Required experience |
|---|---|
| Keep, Refuge, Citadel | Keep emphasizes watch, command and stores. Refuge emphasizes emergency beds, meals and intake. Citadel adds muster, supply and protected command. Include gate, armory, barracks, kitchen and training yard as appropriate. Test peacetime and optional mobilization. |
| Camp, leased extension, refuge cabins, temporary hosts | Give every arrival an intake point, belongings, water, meal access and a sleeping arrangement. Show the move to a permanent address. |
| Market square, fairs, community gatherings, memorials | Reserve temporary stalls, procession paths, performance space and cleanup. Restore normal circulation afterward. |
| Roads, stone roads, crossings, bridges, stairs, ramps, canopy walks, freight lifts | Show approach, waiting, right of way, landing and exit. Respect pedestrian versus freight permissions. A closing lift accounts for its current load. |
| Waterfront homes, retaining walls, private landings, docks, boats and navigation works | Route shore access, mooring, unloading and storage. Test high water, interrupted voyages and blocked berths. Check reservoir and river-control assets against the playable catalog. |
| Gates, customs, trade routes, regional camps, frontier outposts and emerging villages | Inspection, holding area, relief shifts, supplies and onward travel. Hand off people between maps with an explicit in-transit state. |
| Caves, ruins, expedition entrances, rescue sites and lairs | Stage supplies, check departure, show actual explored access and a return or rescue. Respect restricted visibility. A ruin need not have an occupant. |
| Construction, scaffolds, repairs, fire damage, vacancy, abandonment and demolition | Show the usable boundary, crew, material drops and restricted rooms. Cancel unsafe destinations, relocate occupants, preserve claims and retire obsolete routes. |
| Gardens, wells, washing areas, privies, sheds, stables, yards, animal housing and burial spaces | Add as functional spaces where supported or proposed. Identify their users, maintenance and provider. Avoid adding a new economic subsystem for every prop. |

**Catalog maintenance** — Before closing any phase, compare its rows to the actual active build and content definitions. Include extensions, alternate labels, interiors embedded in other sites and outdoor variants. A new playable type must either have a reviewed program or a named reason for sharing one. Unknown types should be visible in the review report.

## 8 · How a day actually works

### Choosing the next action

1. Start with commitments and circumstances. Consider sleep, hunger, hygiene, warmth, health, dependents, duties, relationships, personal interests, daylight, weather, available cash and household supplies.
2. Resolve immediate danger and urgent care first. Balance fixed appointments and shifts against needs. Leave room for choice, lateness, rest, habits and unplanned encounters. A person with no paid job still has a day.
3. Choose an accessible location, check opening hours and travel time, then reserve scarce resources at an appropriate point. Do not hold the town's only chair while walking across town.
4. Travel, approach, use and release. Show a meaningful start and finish. Apply the existing economic or social effect once at the agreed moment. Small gestures can vary without changing the ledger.
5. If interrupted, record the cause and decide whether to resume, wait, find another provider, ask someone, substitute or abandon. Show consequences in plain language. Keep a short history of meaningful deviations.
6. Coordinate shared meals, school escorts, care, group work, visits and sleeping arrangements. People can start eating if someone is late. A caregiver can leave food for the returning worker.

### A day on the riverside street

Illustrative sequence for a household with two adults on different shifts, a school-age child and an older relative. Times vary by household and season. This example assumes an early bakery shift and a later market shift.

| Time | Baker | Other household members | Visible evidence |
|---|---|---|---|
| 04:50 | Wakes quietly, washes, dresses and takes food. | Others sleep. | Low light, one used bowl, occupied beds. |
| 05:30 | Walks to the bakery, checks flour and lights the oven. | Older relative rises and fetches water. | Footsteps, opened store, fuel carried. |
| 07:15 | Divides dough and starts a batch. | Other adult makes breakfast. Child eats, gathers books and leaves with an escort if needed. | Place settings, school route and belongings. |
| 08:14 | At work unless delayed. | One person might be reading at the riverside desk. | The bedroom in the screenshot now has a specific occupant and purpose. |
| 10:30 | Hands finished bread to the counter worker. | Second adult works at the market. Elder tends the garden or visits a friend. | Counter stock changes once. |
| 12:30 | Eats during a staggered break. | Child eats at school or returns home where practical. | A colleague covers the queue. |
| 15:00 | Cleans, hands over, collects the child if assigned. | Elder keeps a clinic appointment. | Seats, tools and duty pass to others. |
| 18:30 | Prepares supper with available ingredients. | Market worker closes late. Family saves a portion. | Household stock, occupied seats and a waiting bowl. |
| 20:30 | Settles child, repairs clothing or talks. | Returning worker washes, eats and shares news. | Different rooms active at once. |
| 22:00 | Sleeps in the assigned bed. | A late reader extinguishes the lamp. Night workers elsewhere stay active. | Every resident has a location and reason. |

### Additional lives to follow

- **Infant and caregiver** — Feeding, carrying, rest, interrupted sleep and handoff. A dependent is never left alone because two work shifts began together.
- **Child and apprentice** — Learning, play, friends, household help, changing reach and eventual independent travel. Verify that a birthday does not strand the child in unsuitable furniture.
- **Night watch or healer** — Daytime sleep, shift relief, emergency response, missed meals and recovery. Midnight does not reset the person to bed.
- **Farmer or miner** — Seasonal light, equipment, work group, bad weather or access failure, washing and return. Trace a tool that leaves with the worker.
- **Merchant, carrier and visitor** — Goods, money, loading, closures, a stop for food, lodging and departure. Distinguish ownership from physical presence.
- **Elder or injured resident** — Shorter routes where preferred, help with stairs, treatment, social life and purpose outside a job. A blocked route should prompt help or an alternative.
- **Newcomer, unemployed or displaced person** — Arrival, temporary sleep, meals, job or housing search, family support and a move. A crowded room should reflect actual occupants.
- **Official, craftsperson, scholar, worshipper or athlete** — Public commitments compete with family life. Observe a canceled appointment, practice or ceremony.
- **Life events** — New relationship, birth, illness, festival, loss, funeral, inheritance and relocation alter habits, rooms and possessions. Use existing history and avoid inventing unsupported events in the inspector.

### Visible consequences

Use the design document's cross-layer example as a regression story. Borin lives underground and works at a surface forge. Close the east stair. If another pedestrian route exists, he arrives late. Otherwise he reports blocked access. A freight-only lift must not silently carry him. If his absence actually delays a tool order, let the player trace the order to staffing and back to the closed stair. If a colleague covers the shift, show that successful substitution instead.

Keep the default observation overlay short. A useful example is “Walking to the west stair · East stair closed · Expected 08:25.” Offer the route, household, shift, recent actions and relevant accounts on demand. Avoid revealing private interiors across town whenever a single roof opens.

## 9 · Verification and handoff

### Simulation and presentation

Keep persistent decisions for people, places, appointments, occupancy, important possessions and transfers. Distant households can advance between scheduled events. Nearby buildings need coordinated movement. The followed person and visible neighbors need detailed motion and object contact. Changing distance must preserve the same destination, elapsed time, reserved place and outcome. Cache static layout and rebuild affected routes when a doorway or structure changes. Avoid simulating distant finger movements.

| Review | Proposed acceptance test |
|---|---|
| Physical fit | Every required object has a reachable use position, every occupied space a permitted exit. No body rescaling, wall crossings, floating beds or stairs through ceilings. Verify chairs while occupied. |
| Household truth | At a midnight census account for each resident once, including travelers, patients, guests, night shifts and emergencies. Every ordinary bed has valid capacity. Show shortages explicitly. |
| Time and queues | Run at least seven days with competing users. No indefinitely orphaned reservation. Log waits, missed shifts, impossible travel and actionable causes. Test a busy doorway and a full waiting room. |
| Economic truth | Compare inventories, wages, food, seats, payments, care and service counts before and after a day. A repeated animation or camera switch cannot repeat an outcome. |
| Camera and replay | Compare identical seeds and input with no follow, frequent switching and continuous follow at 1×, 4× and 12×. Match authoritative state at equal ticks. Check save/load during stairs, travel, a queue, work, sleep and evacuation. |
| City balance | Rebuild the same starter town. Compare cost per housed person, vacancies, food access, staffing, commute, land use, treasury and first winter. Review deliberate balance changes separately. |
| Performance | On the same machine compare phase 0 towns, median and 95th-percentile frame time, worst stalls, simulation speed, memory and save/load. Investigate regressions above 10% as a proposed review trigger. Set an absolute playability goal after measuring the baseline. |
| Long term | Run 30 days at scale, a full seasonal cycle, a small multigeneration settlement and repeated renovation, disaster and rebuilding. Inspect address history, inheritance, lost possessions and abandoned reservations. |
| Player experience | With labels hidden, ask a viewer to identify a building, the resident's activity and what changed. With inspection enabled, trace one late arrival or failed delivery in both directions. Review first-person comfort separately. |

### Evidence for every completed group

- A street view, cutaway, eye-level view and occupied night view, plus one short continuous follow recording through a doorway.
- One normal day, one interruption, the recovery and a save/reload comparison. Record the actual population, hardware, seed, time speed, coverage and known gaps.
- Maintain a checklist by site × stage × architecture × layer × role. Mark entries as planned, physically fitted, routable, working, observed or reviewed. Keep exemptions and failures visible.
- Before expanding the catalog, review the least successful layout alongside the best one. A beautiful empty room cannot pass the occupied test.

### Delivery priorities and uncertainty

Start with phases 0–4. Once scale, routing and the first occupied street pass, housing, private work and civic interiors can progress in parallel against the same dimensions and interaction rules. Keep one integration owner for time, occupancy, stock, saves and navigation. Integrate frequently on the reference street.

If scope must shrink, delay rare ornament, additional layout variants and extra animations first. Preserve honest body scale, real routes, household capacity, consistent time and the ability to watch a complete day. Keep future peoples visible on the roadmap. Adding five fully playable populations is an expansion with its own art, history, family, governance and balance work.

Estimate calendar time from observed throughput after phase 4. Separate shared systems, production of site variants, new peoples and review time. Record first-of-kind cost separately from repeat variants. Commit counts and the game's age alone cannot establish a reliable delivery date.

## 10 · Local reference map

Baseline reviewed from the game and content repositories. These paths are relative to their respective roots.

- **Game** — Alder-Vale.md, docs/observer/TASKS.md and docs/observer/PLAN.md for live systems, controls and previous review limits.
- **Scale and visits** — preview/src/ford/meadow/view/interior.rs and interior/visit.rs for cutaways, furnishings, selected room, pose and body scaling.
- **Households** — sim/src/meadow/housing.rs, finance/residential/estate.rs and zoning.rs under sim/src/meadow for capacity, grade, site labels and layers.
- **Work and civic life** — sim/src/meadow/services.rs, venues.rs, economy.rs and enterprises/development/report.rs under sim/src/meadow for site kinds, event identities, schedules, capacity and growth.
- **Design scope** — fantasysim-items/2026/Requirements/Fantasy_City_Builder_GDD_v0.2.md and companion requirements for peoples, residency, community rules and the cross-layer commute example.

The source review identifies the principal active catalogs. Phase 0 remains responsible for verifying runtime placement, uncommon world assets and any additions made after this review. No gameplay benchmark or live playtest was conducted for this planning document.
