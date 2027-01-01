# Fantasy Observer | A living world
## Base game roadmap • Milestones L–U • Phases 95–174

**Implementation pass recorded.** Baseline 5af0359. See the [build review](LivingWorldReview.md) for the 80 scoped phase commits, measurements and outstanding acceptance work. The [previous roadmap](Settlers.md) and [build review](SettlersReview.md) record the earlier work. Keep working systems and close their gaps with evidence. No phase below is signed off by this document.

Continue with [A continuous world](Continuity.md). Every row remains open. **I** records implementation scope, **T** automated testing, **G** integrated release gameplay and **V** visual acceptance. Partial and Focused refer to the specific implementation and tests in the linked build reviews, with the full acceptance case still outstanding. Pending indicates no sign-off recorded here. Update each marker independently with evidence. See [local response](Continuity.md#local-response) for additional evidence on phase 99.

**The end-to-end test** follows a family from a wilderness camp to a working town. A descendant takes a family wagon to found a second town. Cut the road during winter, watch each economy respond, restore contact and trace a shipment home. Years later, identify who inherited the wagon, who learned the trade and who is owed money. Repeat with the player watching a different town.

| Order | Milestone | Phases | What the player should be able to do |
|---|---|---|---|
| 1 | U · First pass | 95–98 | Find a visit and investigate a problem |
| 2 | L · Authenticity | 99–105 | Account for people, goods, animals, services and money |
| 3 | T · Baselines | 106–109 | Reproduce a fault or slowdown before building on it |
| 4 | M · Settlement | 110–117 | Found, sustain, relocate or lose a settlement |
| 5 | N · Production | 118–129 | Make and sell a carriage using a working local economy |
| 6 | O · Transport | 130–138 | Follow its driver, passengers and load through a complete trip |
| 7 | P · Buildings | 139–146 | Walk, work and live in buildings of believable size |
| 8 | Q · Generations | 147–153 | Follow the family through childhood, old age and succession |
| 9 | R · Culture | 154–158 | Recognize different traditions and see them spread |
| 10 | S · Regions | 159–166 | Build independent settlements that can support one another |
| 11 | T · Scale | 167–170 | Run a large region without losing individual histories |
| 12 | U · Final pass | 171–174 | Understand the world and verify the release |

### Delivery rules for later implementation

- Each phase gets a reproducible seed or visit, an ordinary case, a deliberate failure, recovery where possible, a save mid-action and a reload comparison. Record expected and actual outcomes. Run focused tests before committing that phase separately. If a feature already works, add the missing proof or fix the specific gap.
- At each milestone run the locked workspace tests, formatting and strict lint checks. Rebuild the Windows release, verify its path, timestamp and hash, then exercise the milestone in that EXE. Record skipped checks and reasons. Preserve current-build saves through round trips and fail safely on invalid data. Historical experimental saves may be retired.
- Keep paused empty Free Play, private development, player-placed services and multi-square lots. Preserve First Settlement as the guided route. Explicitly list founding or demonstration assets and opening balances. Once play starts, even an offscreen town must be able to supply what it sells.
- Enforce identity and conservation from L onward. Check dimensions as each asset arrives, all eight peoples from the first survival tests, and performance at every milestone. P, R and the second T pass complete those reviews.
- Treat example counts as test loads. Derive limits from usable space, resources, time, physical fit and human needs. Record open gameplay decisions for player review. Defer large warfare, magic and diplomatic expansions until the base game passes phase 174.

## 1. U • Finding and understanding the world

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 95 · Main menu | Offer New Settlement, Free Play, Continue, Load Game, Visit the World, Tutorials and Settings. Preserve first-run guidance and unsaved-world warnings. | From a fresh launch find First Winter and Match Day through the same entry. Cancel a visit and resume an unchanged town. | Partial | Focused | Pending | Pending |
| 96 · Visit catalogue | Bring together the eight expedition visits, Match Day, House Walk, Living Street, Architecture, Neighbours and any other existing tours. Give each a short purpose, opening time, focal subject and return action. | Enumerate every existing launch action. Open each by mouse and keyboard at 720p and 4K. No clipped, hidden or dead options. | Partial | Focused | Pending | Pending |
| 97 · Follow the evidence | Start an inspector with identity, current action, location, next step, reason for waiting and links to related people, lots, inventory and journals. Separate food, merchandise, reservations and incoming stock. | From an idle coach locate its owner, driver and missing requirement. Return to the coach without losing time, selection or camera. | Partial | Focused | Pending | Pending |
| 98 · Review tools | Add paused review points, guided next steps, a way to restart the example and a summary of changes after resuming. Keep unavailable content out of the playable list. | Open The Storehouse, trace one delivery and replay. A visit never overwrites a personal save or requires a developer flag. | Partial | Focused | Pending | Pending |

**Exit check** — A first-time player can locate The Coach Yard, Two Foundings and Founders’ Day and explain one delay without opening the documentation.

## 2. L • Simulation authenticity

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 99 · Find every actor | Inventory all renderers, population sources and visit setups. Match every visible guard, vendor, labourer, spectator, athlete, coachman and visitor to a persistent person. Remove stand-ins or give their work to actual people. | Pause a packed stadium, street and tavern. Compare visible IDs with attendance and employment. Empty stands stay empty when fans cannot arrive. | Partial | Focused | Pending | Pending |
| 100 · One life | Track residence, current map, employer, household, travel, custody and obligations separately. Count residents, people present and visitors distinctly. | Follow an away player through a border, inn, game and return. Reload at each transfer in either map order. Count one person throughout. | Partial | Focused | Pending | Pending |
| 101 · A finite day | Reserve time for chores, care, work, queues, walking, sickness, meals, rest and night relief. Separate paid work, self-employment and shared family labour. | Follow a guard from home to muster, patrol, relief, payday and sleep. A sick relief worker causes a gap or a paid replacement. | Partial | Focused | Pending | Pending |
| 102 · Working services | Catalogue every occupation and service with required skills, equipment, reachable posts, supplies, shifts and funds. Give closure, reduced service and recovery visible reasons. | Remove the cook, driver, schoolteacher and healer in turn. Service changes at the right time. Returning workers must travel before reopening. | Partial | Focused | Pending | Pending |
| 103 · Physical custody | Identify durable equipment, vehicles and animals individually. Track bulk lots by source, quantity, unit, quality, location, owner and reserved share. Record use, transfers, transformations and losses. | Reserve the last timber twice, cancel once, demolish a receiving store and reload. Every unit has one disposition. Owners can still find stranded goods. | Partial | Focused | Pending | Pending |
| 104 · Money and obligations | Reconcile personal, household, business and civic funds. Record counterparty, reason, price, time, debt and settlement for purchases, taxes, payroll, gifts, barter, rent and credit. | Trace a fare and a wage through both accounts. An insolvent employer owes wages or loses coverage. Reload cannot repeat payment. | Partial | Focused | Pending | Pending |
| 105 · Explain exceptions | Connect inspector, journals and audit reports to the same events. Include pre-housing duties, ownership changes and the last completed action. List every legacy shortcut with a replacement phase. | Select a moving carriage and trace builder, purchase, horse, passengers, driver, fare, purpose and maintenance. Unknown facts stay visibly unknown. | Partial | Focused | Pending | Pending |

**Exit check** — No unexplained visible person, duplicate assignment or silent transaction in the reviewed scenes. A known legacy source stays on the open list until replaced and retested.

## 3. T • Establish baselines and catch regressions

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 106 · Reference worlds | Freeze comparable seeds for camp, homestead, Match Day, the existing 12,197-person benchmark and the [six-city trial](Civilization.md). Record hardware, resolution, speed, weather and camera. | Repeat warm and cold runs. Distinguish simulation time, rendering time, loading and saving. Keep results comparable with [A–D measurements](ScaleAudit.md). | Partial | Focused | Pending | Pending |
| 107 · Integrity checks | Detect duplicate IDs, impossible schedules, unsupported yields, missing payments, orphan animals, driverless traffic, inaccessible rooms and oversubscribed resources. | Introduce one controlled fault per category in test data. Each report identifies the first offending event, owner, map and time. Legitimate temporary crowding passes. | Partial | Focused | Pending | Pending |
| 108 · Observation independence | Replay the same inputs paused, accelerated, followed, offscreen and after reload. Compare inventories, births, journeys, labour, payments and ownership. | Move the camera away during delivery and return after a season. No extra output, skipped care, duplicate wages or altered arrivals. | Partial | Focused | Pending | Pending |
| 109 · Performance targets | Measure median, 95th and 99th percentile frame and simulation times, simulated days per minute, peak memory, save size and load latency. Agree target hardware and budgets from these results. | Profile crowded interiors, border changes and high-speed play at 1080p and 4K. Document bottlenecks and proposed tolerances before optimization. | Partial | Focused | Pending | Pending |

**Exit check** — Every subsequent milestone can be compared with the same workloads. A screenshot FPS counter alone cannot establish a cause.

## 4. M • Wilderness to settlement

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 110 · Survey the land | Reveal water quality, seasonal water, soil, slopes, stone, clay, ore, woodland age, grazing, fish, game, flood and frost risks through scouting. Include distance and safe return routes. | Compare dry ridge, forest valley and wet lowland. Block a trail, move camp and compare reported and actual travel and yields. | Partial | Focused | Pending | Pending |
| 111 · Assemble families | Expand presets into editable named parties with kin, ages, health, knowledge, dependants, owners, tools, seeds, fitted clothing, food, cash, animals and vehicles. Preview weight, bulk, care and shortages. | Pack the same families on foot and by wagon. Overloads require trading something off. Unload once and reconcile every tent and tool. | Partial | Focused | Pending | Pending |
| 112 · Origins and purpose | Give wilderness explorers, homesteaders, merchants, religious communities and refugees different inventories, obligations and goals. Share the manifest design with sponsored colonies in S. | Try a merchant without buyers, a communal granary without donors and refugees without aid. No automatic sale, tithe or extra cargo. | Partial | Focused | Pending | Pending |
| 113 · The first night | Assign real routes to gather water, collect fuel, cook, pitch shelters, tether animals, care for dependants, sleep and stand watch. Record changes before anyone owns a house. | Follow a family to dawn. Interrupt setup with rain or illness. Reconcile packed gear, sheltered sleepers, watch hours and exposure. | Partial | Focused | Pending | Pending |
| 114 · Living off the land | Make fishing gear, hunt, trap, forage, cut wood and collect materials. Account for access, skill, weather, injuries, fatigue, load limits, processing and failed outings. | Deplete a patch. Fish and plants recover at appropriate rates, game can move, exhausted ore stays exhausted. A broken last axe permits only feasible hand work. | Partial | Focused | Pending | Pending |
| 115 · The first homestead | Let households claim reachable land, share labour, build walls and roofs, fence gardens, plant seeds, preserve food, make basic tools and establish remote homes without specialist shops. | Follow one shelter from tent to habitable house. Account for timber, earth, tools, water, hours and waste. Stop construction before the roof and verify exposure. | Partial | Focused | Pending | Pending |
| 116 · A hard winter | Forecast edible portions, fuel, daylight, shelter, clothing, hay, breeding stock and spring seed. Allow rationing, sharing, relocation, evacuation, rescue and abandonment with real costs. | Compare normal planting, late arrival, early frost, disease and failed harvest. Test an isolated camp and a paid relief party delayed by weather. Account for survivors and abandoned property. | Partial | Focused | Pending | Pending |
| 117 · Voluntary growth | Let repeated need support barter, loans of animals, shared barns, cooperatives and household crafts. Track camp, homestead, hamlet, village, town, city and capital by actual functions and regional role. | A family trades barn repairs for grain and later opens a shop. Remove demand and watch it diversify, close or move. A small settlement can remain viable indefinitely. | Partial | Focused | Pending | Pending |

**Exit check** — Test all five independent origins with all eight peoples on viable land through spring and replanting. Repeat on adverse sites. Log time to first meal, permanent shelter and first surplus, plus any deaths, outside aid or seed losses. Merely advancing the calendar is insufficient.

## 5. N • Complete the production economy

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 118 · Inventory every source | Audit all opening stocks, farms, legacy yields, imports, gifts, construction, upgrades, repairs and demo supplies. Give each product a unit, usable quality, recipe, worker, tools, space, time, waste and permitted substitutes. | Disable trade and deplete inputs. Every continuing output identifies a local source or finite reserve. Publish uncovered items by building and recipe. | Partial | Focused | Pending | Pending |
| 119 · Land and tenure | Divide mixed farms between housing, paths, orchards, fields, gardens, barns, pasture and water. Support family, tenant and specialist ranch holdings with rent, rights and shared facilities. | Convert a tenant plot to grazing. Measure lost crops, feed, labour, rent and access. Two tenants cannot farm the same area twice. | Partial | Focused | Pending | Pending |
| 120 · Crops and soils | Schedule planting, irrigation, rotation, manure, fertility, harvest crews, seed retention, flax and winter hay. Account for seasonal field labour. | Eat seed in a famine and measure the smaller spring planting. Compare mixed and grain farms under identical drought. | Partial | Focused | Pending | Pending |
| 121 · Livestock | Track poultry, sheep, cattle and other herds through acquisition, breeding, age, disease, care, shelter and loss. Account for eggs, milk, manure, wool, meat and hides. | Compare keeping a cow with butchering it. Reconcile future milk, meat, feed and by-products. No instant replacement. | Partial | Focused | Pending | Pending |
| 122 · Ranches | Give each horse an origin, owner, age, training, temperament, condition and assignment. Require pasture, handlers, tack, farriers, recovery and adequate breeding stock. | Follow a foal to draft training and sale. A working mare cannot simultaneously serve a distant ranch. A shortage of tack delays dispatch. | Partial | Focused | Pending | Pending |
| 123 · Food and storage | Add milling, baking, dairying, butchery, brewing, drying, smoking and cooperage. Size cellars, pantries, warehouses, barns and yards physically. Include preservation, rain, pests, spoilage and documented losses. | Track grain from field through bread, tavern and concessions. Leave a load exposed. Show edible days remaining separately from protected seed and fodder. | Partial | Focused | Pending | Pending |
| 124 · Raw materials | Connect logging, sawmills, charcoal, quarries, clay pits, ore and coal mines, precious metals, smelting and smithing. Produce lumber, fuel, fittings, nails, tools, horseshoes, arms and armour. | Exhaust a seam and halt iron deliveries. Show which jobs can use salvage, wooden substitutes or hand tools and which must wait. | Partial | Focused | Pending | Pending |
| 125 · Clothing and leather | Connect wool, flax, dyes and hides to spinners, weavers, tanners, tailors, cobblers, saddlers and repairers. Fit uniforms, coats, bedding, shoes, saddles and harnesses to actual wearers. | Track a coat through fitting, sale, wear, mending, resizing and second-hand transfer. A harness order competes for leather. | Partial | Focused | Pending | Pending |
| 126 · Household and civic goods | Supply furniture, pottery, lamps, candles, paper, books and school supplies through carpenters, potters, chandlers, scribes and binders. Reuse suitable offcuts, rags, wax and tallow. | A school lacks books and a family needs a bed. Trace both orders, delivery, payment, use and repair. No furniture appears during an upgrade without a source. | Partial | Focused | Pending | Pending |
| 127 · Construction | Apply physical inputs to starter housing, private expansion, public works, bridges and services. Reserve work areas, schedule builders and track upkeep, demolition and recoverable salvage. | Build a clinic, stall it for want of roofing, resume and then demolish it. Reconcile public spending, reusable materials, debris and worker hours. | Partial | Focused | Pending | Pending |
| 128 · Businesses | Support home orders, dedicated shops, cooperatives, independent floor leases, shared yards, live-in owners, apprentices, procurement and succession. Prices include labour, quality, scarcity and haulage. | Follow a tailor from part-time work to a rented floor. Close the business below. Access, rent, orders and stock remain independent. | Partial | Focused | Pending | Pending |
| 129 · Coachworks and solvency | Connect wheelwrights, coachbuilders, joiners, smiths, upholsterers and leatherworkers. Handle deposits, payroll, taxes, upkeep, supplier credit, default, closure, refunds and asset resale. | A merchant commissions a carriage. Delay the axle, make the supplier fail, then complete or refund the order. Trace each input, wage, debt and eventual buyer. | Partial | Focused | Pending | Pending |

**Exit check** — Follow the merchant's carriage, a coat, a meal and a civic building back to raw materials. For each good reconcile opening quantity + production + receipts with closing quantity + dispatches + use + losses. A reservation changes availability only. Match each paid transfer on both accounts and distinguish outstanding debts.

## 6. O • Transportation as a working industry

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 130 · Choosing a mode | Compare walking, handcarts, pack animals and riding horses by reach, payload, speed, cost, return trip and skill. Let households decline unaffordable travel. | A narrow woodland path accepts a pack animal while a wagon must detour. A foot courier can beat a cart on a short errand. | Partial | Focused | Pending | Pending |
| 131 · Road fleets | Distinguish farm carts, open freight wagons, covered migration wagons, heavy teams, private carriages, public coaches and scheduled stagecoaches. Use real ownership, seating, mass, volume, traction and turning geometry. | Compare a full coach with a freight wagon. Bulky timber can fill space before reaching the weight limit. Extra horses require equipment and handlers. | Partial | Focused | Pending | Pending |
| 132 · Stable to road | Walk a named owner-driver or hired driver to the stable, collect the right animal, harness, board, drive, unhitch, return and get paid. Show seated driver, hands, reins, passengers and changing cargo. | Watch from street, follow, overhead and first person. Remove the driver and the vehicle stays put. Verify everyone appears once after dismounting. | Partial | Focused | Pending | Pending |
| 133 · Animal care | Run real stable, depot, inn and ranch routines for watering, feeding, mucking out, shoeing, fatigue, recovery and long stays. | Keep a team at an away depot for a season. Reconcile feed, handlers, payment and condition. An unfit horse rests or is replaced legitimately. | Partial | Focused | Pending | Pending |
| 134 · Arrival and parking | Reserve actual loading yards, stalls, rails, carriage spaces, drop-off points, walking paths and turning room at homes, markets, depots, inns and stadiums. | Fill the match yard. Later guests queue, park remotely and walk, divert or miss the start. Release spaces on departure and care for waiting horses. | Partial | Focused | Pending | Pending |
| 135 · Traffic | Route by road surface, grade, daylight, weather, congestion, opposing traffic, bridges, load and rest. Prevent clipping and deadlocks. | Block a bridge for heavy loads. Compare arrival times and reroutes. Reopen it with queues on both ends and verify eventual progress. | Partial | Focused | Pending | Pending |
| 136 · Water transport | Build and crew ferries, river barges and sailing vessels. Require draft clearance, docks, storage, equipment and workers at both ends. | Transfer grain from wagon to barge to buyer. Close a dock mid-route. Preserve cargo ownership while waiting or returning. | Partial | Focused | Pending | Pending |
| 137 · Passenger and freight services | Support scheduled stops, connections, shared loads, booked seats, actual fares, freight rates, tolls, wages, feeding, overnight stays and empty returns. | A missed connection changes the passenger's plans. Compare the operator's receipts with all trip costs, including the return leg. | Partial | Focused | Pending | Pending |
| 138 · Breakdowns | Model wear, lost cargo, axle failure, road assistance, staffed repairs, replacement parts, towing and cancellation across borders. | Save beside a broken wagon. Follow the repairer from workshop to road and home. Settle expenses once, even after a failed recovery. | Partial | Focused | Pending | Pending |

**Exit check** — In The Coach Yard, compare the same journey by courier, commercial wagon and private carriage. Follow the departing and returning teams. Count receipts, packages, occupants and resting animals at both ends.

## 7. P • Proportions, buildings and usable interiors

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 139 · Building register | Enumerate every catalogue entry, upgrade, rotation, lot size, architectural style and mixed-use variant. Record plot, floor area, headroom, entrances, occupants, equipment, storage, work posts, utilities, goods access and exits. | Compare the register with the live catalogue. Any unclassified variant remains open. Show usable area lost to walls, stairs, furniture and loading. | Partial | Focused | Pending | Pending |
| 140 · Full floors | Build usable upper floors and cellars with actual stair openings, landings, supports, ventilation and natural light. Retain intentional lofts, courtyards and tall workspaces. | Convert the stone cottage loft into bedrooms and a landing. Walk the tallest and shortest occupants through without clipping. Block the stair and revoke access to upstairs beds. | Partial | Focused | Pending | Pending |
| 141 · Visibility | Offer automatic following, selected floor, hide floors above, roof and wall cutaways, basement view and restore exterior. Keep picking, lighting and camera collision consistent. | Follow someone from cellar to attic, change floors manually, then leave. Hidden objects cannot intercept clicks. Time and occupancy are unchanged. | Partial | Focused | Pending | Pending |
| 142 · Homes | Fit kitchens, dining, washing, pantries, bedrooms, nurseries, home workshops, yards and storage to income and plot. Add apartments, rented rooms, carriage houses, stables and quarters for employed household staff where justified. | Compare House Walk before and after expansion. Trace owners, tenants, leases, deliveries, beds and shared doors. Compare population and land cost on identical streets. | Partial | Focused | Pending | Pending |
| 143 · Commerce and hospitality | Separate customer floors, counters, staff areas, stockrooms, offices, rented upper floors and loading. Connect tavern bar, tables, terrace, kitchens and inn bedrooms to real service paths and persistent queues. | Follow an order from kitchen to patio. Close a doorway or lose a server. Queue, service and reachable seats change and recover after reload. | Partial | Focused | Pending | Pending |
| 144 · Farms and industry | Lay out farmhouse, barns, pens, pasture, feed, machinery, raw goods, workstations, finished stock, staff facilities, yards and fire access at actual scale. | Load a heavy wagon, unload fodder and evacuate a workshop. Nobody crosses a wall, animal pen or operating machine to shorten the trip. | Partial | Focused | Pending | Pending |
| 145 · Civic and specialist buildings | Review schools, clinics, keeps, worship spaces, government, shelters, transport facilities and every remaining specialist site. Include emergency routines, supplies, sick beds, shift handovers and safe exits. | Close a clinic floor during an incident. Reassign beds and staff, redirect arrivals, then reopen with a reconciled queue. | Partial | Focused | Pending | Pending |
| 146 · Both Skyball venues | Preserve the neighbourhood arena and professional stadium. Fit full squads, locker rooms, player tunnels, officials, tiered seating, aisles, vendors, concessions, access and parking to each venue's use. | In Match Day follow both teams from changing to play, spectators from homes or inns, and vendors to suppliers. Missing players delay play. Missing food closes affected concessions. Follow everyone out. | Partial | Focused | Pending | Pending |

**Exit check** — Each register row needs normal use, shortage, closure, emergency, recovery and reload evidence. Review street, overhead, follow, eye-level and isolated-floor views. Check doors, stairs, beds, seating, controls and equipment with actual body sizes. A building's effective capacity is limited by its reachable facilities, available labour and supplies. Separate safe physical access from longer-term comfort.

## 8. Q • Individual lives and family generations

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 147 · Household time | Coordinate sleep, water, washing, cooking, shopping, childcare, lessons, work, seasonal chores, queues and leisure. Give day and night workers time to travel and recover. | Follow parent and child for a day. A late shift changes who cooks and who rests. A caregiver away from home cannot feed a child there. | Partial | Focused | Pending | Pending |
| 148 · Relationships | Develop friendship, rivalry, courtship, marriage, shared households, pregnancy, birth, care and kin support from actual encounters and choices. | Follow two households through a birth and lost income. Identify caregivers, costs and consequences for siblings and work attendance. | Partial | Focused | Pending | Pending |
| 149 · Growing and learning | Link childhood, school, apprenticeship, mentoring, migration, employment, promotion and retirement to life stage, skill, practice materials and time. | A master becomes ill. An apprentice handles simple repairs and defers harder orders. Show who taught each skill. | Partial | Focused | Pending | Pending |
| 150 · Possessions and housing | Track wealth, property, rent, clothing, bedding, furniture, tools and lighting by fit, ownership and condition. Support borrowing, sharing, repair and used goods. | Follow a winter coat and a family tool through shortage, repair and handover. Appearance and comfort reflect actual possession. | Partial | Focused | Pending | Pending |
| 151 · Crowding and recovery | Derive ordinary sleeping capacity from usable fitted beds. Permit short stays where safe temporary bedding fits. Track privacy, fatigue, duration, individual morale, family strain and recovery. Compare additions, adjacent land purchase, leased floors, splits and migration. | House Walk compares an overnight guest, a prolonged shortage and a family recovering after expansion. Show costs, household decisions and separate morale histories. No universal six-person cutoff. | Partial | Focused | Pending | Pending |
| 152 · Illness and loss | Include disability, adapted work, clinical care, retirement, death, funerals, bereavement, dependants and replacement of essential workers. | A smith dies with open commissions. Reassign care and work, settle claims, record grief and follow recovery over time. | Partial | Focused | Pending | Pending |
| 153 · Estate and memory | Pass on land, debts, vehicles, businesses and rights under explicit ownership rules. Preserve family trees, journals, apprenticeships, migrations, festivals and memories. Skills require teaching. | Follow three generations through a move. Find the original wagon, a taught craft and a continuing agreement after reload. Repeat Founders’ Day after a failed harvest and again after recovery. | Partial | Focused | Pending | Pending |

**Exit check** — A player can explain why a household moved, who owns its belongings and how the move affected those left behind. No journal entry claims an event that did not happen.

## 9. R • Race, culture and integration

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 154 · Separate traits | Keep body size, growth and lifespan distinct from learned skills, religion, family practice, personal taste and architectural preference. | Raise children of similar ancestry in different communities and compare learned practices. Every occupation remains open when the individual can perform it. | Partial | Focused | Pending | Pending |
| 155 · Local traditions | Implement the eight optional starting practices below from M's shared survival systems. Let families learn, substitute and abandon methods. | Compare the same origin, terrain and weather with each tradition. Identify actual labour, materials and fallback choices. | Partial | Focused | Pending | Pending |
| 156 · Fit and accessibility | Fit clothing, tools, furniture, beds, stairs, vehicles, saddles, workplaces and mixed-size shared spaces. Include growth and disability. | A child outgrows clothing, a larger tenant needs a bed and a smaller driver needs a reachable footrest. Trace adjustments to makers and stock. | Partial | Focused | Pending | Pending |
| 157 · Public culture | Model diets, worship, holidays, communal meals, craft traditions, family observances and blended neighbourhood architecture. Use actual venues, attendance, contributions and time away from work. | A mixed district chooses a celebration. Compare menu, attendance and work lost under plenty and shortage. | Partial | Focused | Pending | Pending |
| 158 · Mixed communities | Preserve multiple family origins, teaching and migration. Test all ancestry eligibility combinations and mixed households across generations. | Exercise all 255 nonempty eligibility masks and all 28 distinct pairs. Check access, family continuity, styles and a migrant adopting a local practice. | Partial | Focused | Pending | Pending |

### Starting traditions to test in M and deepen in R

| People | Land, food and daily work | Shelter and fallback when conditions change |
|---|---|---|
| Humans | River fishing, greens, grain and beans, shared ovens and harvest crews | Timber frames on high ground. Use sod, windbreaks and stored fuel on treeless plains. |
| Dwarves | Locate springs, terrace roots, cultivate fungi on acquired organic matter | Dry stone and ventilated hillside rooms. Use surface earth shelters when rock or ventilation is inadequate. |
| Elves | Gather nuts and fruit, fish, tend woodland gardens and coppice | Woven shelters and shaded drying racks. Use reeds and ground gardens until mature trees can support elevated paths. |
| Gnomes | Fish traps, seed saving, compact beds, drainage and small repairs | Hand-built workshops. Use gravity channels or buckets when pumps lack fittings. Glazing requires a supplier. |
| Halflings | Kitchen gardens, poultry, grain strips, berry preserves and shared baking | Turf homes on drained slopes. Raise floors and stores when groundwater rises. |
| Orcs | Move herds, gather grain, hunt within game stocks and grow fodder | Corrals, hide shelters and shared watches. Reduce herds and fish where grazing is scarce. |
| Goblins | Wetland plants, fishing, fast-growing beds and recovering usable parts | Reed roofs and raised walks. Build cisterns on dry ridges and hand tools where salvage is absent. |
| Draconians | Collect runoff, tend dryland crops, herd livestock and sun-dry food | Shaded courtyards and broad clearances. Insulate, heat and smoke food in cold wet valleys using real fuel. |

**Exit check** — No people require imports to survive on suitable land. Check 40 independent starts, eight sponsored starts, all 28 mixed pairs on three landscapes, additional seeds, different arrival seasons and at least one adverse winter per tradition. Report failures and trade-offs separately from survival.

## 10. S • Regional civilization

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 159 · Land and distance | Review playable widths, usable farmland, catchments, travel time, border placement, map streaming and save cost against current region sizes. Compare larger contiguous land with connected maps before choosing defaults. | Lay out a village, metropolitan core, stadium and rural suppliers. Compare doubled width and height with the same population and infrastructure. Measure actual usable area and trip times. | Partial | Focused | Pending | Pending |
| 160 · Independent neighbours | Give each map separate ownership, producers, demand, reserves, accounts, weather, employment and service obligations. Advance unobserved towns from the same records. | Leave a ranch unseen for a season and then through a prolonged drought. Reconcile births, deaths, feed, local use and exports. | Partial | Focused | Pending | Pending |
| 161 · Trade and brokers | Price real surplus after local needs and commitments. Support brokers, competing bids, partial orders, credit, collateral, repayment, default, and cancellation. | Ask a horseless town for horses. A broker identifies a real ranch, team and route. Cutting the upstream link prevents delivery. | Partial | Focused | Pending | Pending |
| 162 · Connected journeys | Keep one identity across road, river, sea, depot, border and final recipient. Record loading, custody, losses, delays, onward transfers, returns and receipts. | Save before dispatch, mid-crossing and at delivery. Load towns in reverse order and verify one shipment, one payment and no duplicate stock. | Partial | Focused | Pending | Pending |
| 163 · Build a colony | From an existing map choose site, purpose, route, season, willing families, dependants, owner, funding, repayment terms, stock, tools and teams individually. Preview consequences at both ends. | Send the only smith and a farm family. Source labour, reserves and property change before arrival. Reject unavailable equipment and show which work will stop. | Partial | Focused | Pending | Pending |
| 164 · Journey and independence | Replace timer-only sponsored travel with actual routes, rest, consumption, weather, breakdowns, diversion, recall and arrival. Separate new wards from independent towns. Support paid aid, evacuation and resettlement. | Sever the road before winter. Recall partway, rescue or survive locally. Allow the daughter town to sponsor a third and send aid back to the original town. | Partial | Focused | Pending | Pending |
| 165 · Movement and opportunity | Connect wages, vacancies, housing, fares and schedules to commuting, migration, visiting relatives, tourism and regional leagues. | Follow a visiting family and away squad through transport, paid lodging, a match and return. Check local work missed and visitors counted once. | Partial | Focused | Pending | Pending |
| 166 · Regional relationships | Let specialization, competition, infrastructure funding, capital functions, relief obligations and political trust emerge from actual exchanges and public decisions. | Break the bridge between grain and mining towns. Observe prices, jobs and food change on both sides. Negotiate repair, supply materials, reopen and reconcile three towns. | Partial | Focused | Pending | Pending |

**Exit check** — Complete repeated sponsorship in both directions where eligible. Reload all three settlements across a shortage and recovery. Every export has an actual source and every arrival an accounted departure.

## 11. T • Scale and simulation integrity

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 167 · Scale ladder | Test an isolated family, 100 residents in detailed interiors, 1,000 in a trading village, 10,000 in a working city, 50,000 around a hub and 100,000 across a metropolis. Treat 500,000+ as regional research. | Report the highest sustainable load per hardware profile, first bottleneck and failed targets. No population ceiling follows from this table. | Partial | Focused | Pending | Pending |
| 168 · Distant simulation | Reduce drawing and repeated computation by distance. Preserve individual identity, elapsed work, travel, purchases, care, wear, shortages and family events. | Run the same season near and far. Compare event records and balances against phase 108. Reject unexplained differences even if frame time improves. | Partial | Focused | Pending | Pending |
| 169 · Endurance | Repeat crossings, alternating map order, autosaves, interrupted loads, long winters, business closures, crowding and generational turnover. Measure memory growth, save size and restore time. | Run several linked cities through seasons and a separate long family replay. Check no lost identities, unbounded queues, drifting totals or corrupted recovery saves. | Partial | Focused | Pending | Pending |
| 170 · Balance and release targets | Compare time to first meal, surplus and shelter, winter survival, wages, rents, food prices, trip share, attendance, density and morale recovery. Compare against prior A–D measurements and phase 109 budgets. | Publish measured performance and economic outcomes beside approved targets. Retest larger homes on identical streets and larger towns on identical hardware. Document unresolved misses. | Partial | Focused | Pending | Pending |

## 12. U • Player experience and final verification

| Phase | Deliverable | Acceptance demonstration | I | T | G | V |
|---|---|---|---|---|---|---|
| 171 · Explain the world | Finish searchable resident, animal, vehicle, family, company, room, stock, route and settlement histories. Give plain explanations of costs, waiting, shortages, ownership, available remedies and expected timing. | Start with an empty bakery, trace the delayed flour to a failed crossing and locate the responsible buyer, carrier and supplier. | Partial | Focused | Pending | Pending |
| 172 · Complete the tours | Deliver the visit catalogue below with guided routes, real starting conditions, failure and recovery examples, pause, resume, replay and return. | Open every visit through the visible menu in the release EXE. Compare what it promises with what is actually on screen. | Partial | Focused | Pending | Pending |
| 173 · Accessibility and learning | Update First Settlement, tutorials, tooltips, search, settings, remapping, readable scaling, contrast, captions and camera controls. Keep explanations optional and preserve personal settings. | A new player finds visits, follows a worker, changes floors, explains a delay, saves and returns using keyboard or mouse at multiple aspect ratios. | Partial | Focused | Pending | Pending |
| 174 · Base-game review | Run the founding-to-descendant test from the introduction. Review ongoing exceptions, verification evidence, release notes, clean install, build identity and save safety. | Rebuild and launch the actual Windows EXE. Check all visits, replay the integrated scenario and present unresolved issues for human acceptance before declaring completion. | Partial | Focused | Pending | Pending |

### Visit the World • Proposed catalogue

Keep existing visits available while adding the new scenarios. Each visit uses the ordinary simulation, with disclosed starting assets and no extra production or scripted success after launch.

| Visit | What to follow or interrupt |
|---|---|
| First Winter | Compare seed, preserved meals, warmth and rescue through spring |
| The Homestead | Build from a camp with household labour and a broken tool |
| House Walk | Compare lots, full floors, crowded homes, expansion and recovery |
| Living Street | Follow eight peoples through daily routines and shared spaces |
| Night Watch | Follow a guard through sickness, relief, pay and sleep |
| The Storehouse | Trace a real market delivery, spoilage and restocking |
| Harvest and Foaling | Compare grazing with crops and follow a foal to training |
| Workshop Row | Trace a torn coat and broken wheel to paid repair |
| The Coach Yard | Follow a named driver from the stable through parking and home |
| Merchant's Journey | Commission a carriage, lose a supplier and find a substitute |
| Match Day | Compare both venues, real teams, vendors, spectators and departures |
| Founders’ Day | Compare a prosperous feast with a poor harvest and later recovery |
| Two Foundings | Sponsor, recall, settle and compare source and destination |
| Neighbours / Neighboring Towns | Trace an interdependent trade route through a bridge closure |
| Architecture | Walk the full catalogue, compare styles, body sizes and cutaways |
| The Great City | Follow one household through a large working region and back |

## Carryover register • All 42 earlier phases

Each row identifies the primary follow-up and the evidence needed to close the earlier obligation. Existing passing cases remain regression tests. Record a result against each row during implementation. Phases 107–109 and 167–174 apply across the register.

| Earlier phase | Follow-up phases | Evidence still required | I | T | G | V |
|---|---|---|---|---|---|---|
| 53 · Land survey | 110, 155 | Survey quality and accessible yields across terrains | Partial | Focused | Pending | Pending |
| 54 · Founding party | 111–112, 163 | Custom party, equipment and single transfer of ownership | Partial | Focused | Pending | Pending |
| 55 · First night | 101, 113 | Simultaneous camp duties and dawn reconciliation | Partial | Focused | Pending | Pending |
| 56 · First week | 114, 124 | Access, injury, return loads and recovery after depletion | Partial | Focused | Pending | Pending |
| 57 · First homestead | 115, 127 | First habitable home with no established building trade | Partial | Focused | Pending | Pending |
| 58 · First winter | 116, 164 | Failed harvest, delayed rescue, evacuation and replanting | Partial | Focused | Pending | Pending |
| 59 · From camp to village | 117, 128 | Reciprocal help and a craft reverting to family work | Partial | Focused | Pending | Pending |
| 60 · Audit the population | 99, 146 | Complete visible actor census in every visit | Partial | Focused | Pending | Pending |
| 61 · One life across maps | 100, 162 | One cross-border person through lodging and return | Partial | Focused | Pending | Pending |
| 62 · Working time | 101, 147 | Night coverage, paid shifts, travel and genuine rest | Partial | Focused | Pending | Pending |
| 63 · Service and space | 102, 139–146 | Reachable facilities, closure and restored capacity | Partial | Focused | Pending | Pending |
| 64 · Explain any activity | 97, 105, 171 | Real reasons for actions from camp through city life | Partial | Focused | Pending | Pending |
| 65 · Material accounts | 103, 118 | Resolve every untraced stock source and reservation | Partial | Focused | Pending | Pending |
| 66 · Harvest and recovery | 110, 114, 124 | Resource-specific recovery and exhaustion | Partial | Focused | Pending | Pending |
| 67 · Storage and handling | 123, 143–144 | Physical storage, handling and exposed losses | Partial | Focused | Pending | Pending |
| 68 · Construction and repair | 115, 127 | Starter, civic and private construction, repairs and salvage | Partial | Focused | Pending | Pending |
| 69 · Exchange and prices | 104, 128–129 | Complete local exchange and reconcile both parties | Partial | Focused | Pending | Pending |
| 70 · Mixed holdings | 119, 144 | Tenant holdings and competing uses of the same land | Partial | Focused | Pending | Pending |
| 71 · Seasons and soil | 120, 170 | Soil, seed and labour sensitivity over seasons | Partial | Focused | Pending | Pending |
| 72 · Herds and flocks | 121, 133 | Animal lifecycles, care and product timing | Partial | Focused | Pending | Pending |
| 73 · Horses and ranches | 122, 132–133 | Foal to working horse, sale and long-term depot care | Partial | Focused | Pending | Pending |
| 74 · Food resilience | 116, 123 | Food resilience through winter and spring under drought | Partial | Focused | Pending | Pending |
| 75 · Household enterprise | 117, 128 | Home enterprise, cooperatives and public orders | Partial | Focused | Pending | Pending |
| 76 · Production chains | 118, 123–129 | All production chains, substitutes and by-products | Partial | Focused | Pending | Pending |
| 77 · Skills and succession | 149, 153 | Costed teaching, retirement and succession | Partial | Focused | Pending | Pending |
| 78 · Premises and ownership | 128, 142–144 | Independent tenants, yards and floor access | Partial | Focused | Pending | Pending |
| 79 · Viability and closure | 104, 129 | Insolvency, outstanding orders and asset resale | Partial | Focused | Pending | Pending |
| 80 · Fleet and ownership | 130–131 | Specialist transport classes and real fit | Partial | Focused | Pending | Pending |
| 81 · Staff and harness | 132–133 | Physical stable routine and visible driver | Partial | Focused | Pending | Pending |
| 82 · Loading and parking | 134, 146 | Parking, loading, waiting and remote walking | Partial | Focused | Pending | Pending |
| 83 · Roads and water | 135–136 | Heavy traffic restrictions and crewed waterways | Partial | Focused | Pending | Pending |
| 84 · Cost of a journey | 137–138 | All journey costs, custody and breakdown recovery | Partial | Focused | Pending | Pending |
| 85 · Persistent neighbours | 160, 168–169 | Unobserved towns through prolonged shortage | Partial | Focused | Pending | Pending |
| 86 · Offers and contracts | 161 | Broker sourcing, extended loans and failed contracts | Partial | Focused | Pending | Pending |
| 87 · Journeys between maps | 162 | Cross-mode custody and reload at every boundary | Partial | Focused | Pending | Pending |
| 88 · Sponsor an expedition | 111, 163–164 | Custom sponsorship, departures and actual travel | Partial | Focused | Pending | Pending |
| 89 · Independent settlement | 164–166 | Independent accounts, repeat sponsorship and return aid | Partial | Focused | Pending | Pending |
| 90 · Time at home | 101, 147 | Family timetables including stairs, queues and missed care | Partial | Focused | Pending | Pending |
| 91 · Belongings and comfort | 125–126, 150 | Fitted possessions, wear, reuse and transfer | Partial | Focused | Pending | Pending |
| 92 · Family decisions | 142, 151–152 | Family and individual effects before and after relief | Partial | Focused | Pending | Pending |
| 93 · Public life | 102, 143–146, 165 | Trace services, teams, vendors and fans end to end | Partial | Focused | Pending | Pending |
| 94 · A living history | 153, 166, 174 | Generational records, festival recovery and inherited obligations | Partial | Focused | Pending | Pending |

**Completion rule** — Phase 174 closes only after the carryover register, building register, production chains, identity audit and measured release checks have evidence. Flag genuinely deferred work explicitly and obtain player review of gameplay compromises. A green test count by itself cannot close these obligations.
