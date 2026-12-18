# Fantasy Observer | Design and requirements v0.1

*A Fantasy City Builder*

Working concept for discussion • December 18, 2026

**Approved direction • Review 46**  |  Observer Engine uses Rust and wgpu. Windows desktop first. Phase G tests the procedural asset pipeline and stylized, hand-painted fantasy look before the first playable village. Browser delivery through WebAssembly and WebGPU depends on G12. This revision covers design only.

## 1. The promise

Draw a road to a mountain, encourage a dwarven settlement, and watch a mining town grow inside the cliff. Follow the ore cart down to a shared market and see what the town has done to the city around it.

The player is a city planner. They decide where growth can happen, pay for public works and respond to problems. Households choose homes, businesses choose sites, and guilds choose contracts. The player can inspect any of those choices.

**From the brief** • Player-drawn roads, automatic development, mixed and specialized districts, distinct peoples and habitats, a working economy, adventurers and creatures, a gentle start with room for mastery.

**Proposed defaults** • Single-player PC sandbox, one persistent city, pause and variable speed, optional threats, indirect control of adventurers. These are design choices to test. All numbers below are prototype targets.

## 2. First play session

| Time | Player decision | Visible result |
| --- | --- | --- |
| 0 to 5 minutes | Connect a town hall to the valley road. Paint homes and a market. | A moving cart arrives. Houses appear on eligible frontage. A stall opens using imported food. |
| 5 to 10 | Zone fertile ground for farms. Inspect a food shipment. | A farm hires residents. Local deliveries replace costly imports. |
| 10 to 15 | Accept a dwarven delegation. Connect a rocky slope and designate a dwarven residential district. | A hillside entrance appears. The first households commute into town. |
| 15 to 25 | Open a mine and zone workshops. Follow a late food cart. | Ore traffic slows deliveries on the shared road. The market shows when it expects its next shipment. |
| 25 to 30 | Upgrade the road, build a bypass or move future workshops closer to the mine. | Compare travel times, stockouts and the treasury before and after the change. |

Allow players to keep building after the tutorial. A player who declines the delegation can continue growing a surface town.

## 3. Planning tools

### Land use and development

| Use | Grows automatically | Demand signal | Main constraint |
| --- | --- | --- | --- |
| Residential | Cottages, burrows, tree homes, halls | Households looking for homes | Access, habitat, food and employment |
| Commerce | Stalls, shops, inns, taverns | Unmet purchases and visitors | Customers and deliveries |
| Agriculture | Homesteads, fields, pastures | Food and fiber orders | Soil, water and freight access |
| Extraction | Mines, quarries, woodcutters | Raw material orders | Deposits, forest health and access |
| Workshops | Mills, smithies, breweries, enchanters | Orders for finished goods | Inputs, skills, traffic and disturbance |
| Civic sites | Player places wells, bridges, gates, guard posts and guild halls | Coverage gaps | Capital, staffing and upkeep |

Start with homes, commerce and farms. Reveal extraction and workshops together. Later allow homes above shops. Mixed land use and a mix of peoples are independent settings.

### A zone has four independent choices

1. **Use** determines which activities can develop.
2. **Community** defaults to open. Choose a single people, a saved group such as Humans + Elves + Dwarves, or a custom list including Orcs and Goblins. A preference favors applicants. A restriction limits eligibility. Start with open and restricted only.
3. **Habitat** defaults to automatic. Surface, canopy and underground sites have different access rules. A dwarf can rent a surface cottage. A deep hall requires suitable rock and an entrance.
4. **Intensity** starts at village scale. Later allow town and city densities if freight and public services can support them.

For housing, community applies to incoming households. For commerce it applies to operators. Customers, workers and through traffic remain welcome by default. A change governs future vacancies. Preview affected lots and preserve existing occupants. Keep diplomatic alliances separate so a treaty change cannot silently invalidate a neighborhood.

### Development rules

Check legal use, space, road or path access, habitat and community eligibility first. Rank eligible sites by expected travel cost, local services, affordability and preferences. Show the strongest blocker when none qualify. Show why a winning site was chosen. Delay closure after a temporary shortage and display a recovery timer.

### Graphical feasibility • Phase G

Before milestone A, evaluate G01–G12 from the Development Roadmap. Use the approved ten images as style references. The G10 village includes a working windmill, ten to twenty modular cottages, river, bridge, fields, livestock, fences, lanes, animated vegetation and a day/night cycle. Keep the same building entrances while moving between planning and street views.

Retain generator revisions, seeds, locked parts and authored modifications. Use curated character bases and animation where appropriate. Run rendering-independent simulation tests alongside graphics work. G11 evaluates desktop scale. G12 considers a browser edition separately. The P identifiers below refer to the original playable requirements, distinct from the roadmap preparation tasks.

## 4. The first playable build

Use one valley, one road connection to the outside world, farmland, a rocky slope and two peoples. Reuse validated village assets where available. Use simple stand-ins for unrelated tests. Each row is a feature that can be demonstrated independently.

| ID | Requirement | Acceptance check |
| --- | --- | --- |
| P01 | Pause, resume, accelerate and inspect the city. | While paused, inspect a cart and plan a road without spending upkeep or moving goods. |
| P02 | Draw dirt roads with cost previews, snapped junctions, demolition and cobblestone upgrades. | Crossing roads create a usable junction. Upgrading retains adjoining lots. Removing a link triggers rerouting or a warning. |
| P03 | Paint and erase land use along roads. | Occupied lots cannot overlap. A disconnected parcel shows its missing link. Reconnect it and watch it develop without repainting. |
| P04 | Simulate private development. | With demand, money and access, homes and shops appear without manual placement. Extra zoning alone cannot create customers. |
| P05 | Apply open, human, dwarven or combined eligibility independently of land use. | A human household cannot take a vacant dwarven-only lot. Changing it to open admits either people. |
| P06 | Support one hillside entrance serving underground homes. | Residents reach surface jobs through the entrance. Blocking the only exit shows stranded households and stops impossible commutes. |
| P07 | Bootstrap the economy. | Starting supplies, arriving households and outside trade allow the first farm and market to open without circular dependencies. |
| P08 | Track food, ore and tools. | A farm supplies a market. A mine supplies a smith. A smith exports tools. Delivered units leave the source inventory exactly once. |
| P09 | Route workers and carts over a capacity-limited network. | In the busy-road scenario a bypass reduces delivery time. A disconnected cart never delivers through empty terrain. |
| P10 | Charge for construction, road upkeep and emergency imports. Collect taxes and trade income. | Opening treasury plus income less expenses equals closing treasury. A preview shows the recurring cost of an upgrade. |
| P11 | Explain demand and shortages. | Selecting an empty lot or struggling market reveals a cause, highlights the relevant location and suggests a remedy. |
| P12 | Save and reload a city. | Save during a delivery. Reload with the same zoning, occupants, balances, cargo and destination. The delivery completes once. |

**First milestone** • Build P02, P03, P04, P05 and a simplified P06 with mock demand. Verify that changing the road or district changes the settlement. Add economic simulation only once this feels satisfying.

## 5. Depth to add in stages

### Second playable build | The forest

Add elves, mature trees, canopy housing and a stair or lift connecting to surface paths. Preview lost homes and access before clearing trees. Test a timber shortage where logging is cheap but reduces canopy capacity. Allow conservation, imports and a longer route around the grove. Give the player layer visibility controls and a way to trace an entire trip across layers.

### Third playable build | The dungeon

A spider nest threatens a trade route. The player can fund a bounty, pay for patrols or divert carts. Adventurers meet at a tavern, buy supplies and decide if the reward is worth the risk. Resolve the expedition offscreen and show a report. Success restores access and brings silk to workshops. Failure increases demand for healing and leaves the bypass useful. With threats disabled, the same site offers voluntary exploration for silk.

### Longer-term candidates

| System | Planning decision |
| --- | --- |
| Gnomes and halflings | Fit compact workshops into busy blocks or preserve fertile hills for burrows and gardens. |
| Orcs and goblins | Create independent towns, trading partners or mixed districts. Assign hostility by faction and events. |
| Warriors, rogues, clerics, wizards and druids | Fund protection, scouting, healing, magical transport or forest restoration according to local needs. |
| Horses, oxen and ships | Choose fast couriers, heavy carts or port freight. Account for stables, fodder and loading queues. |
| Castles, walls, moats and dragons | Balance defense against gate congestion, upkeep and the cost of rebuilding. |
| Public services | Compare wells and aqueducts, sanitation, fire response, temples, schools and magical wards by travel time and capacity. |
| Government | Set tax rates, grant district charters, negotiate trade agreements and manage relations between guilds. |

## 6. Make complexity optional to inspect

Every alert should answer three questions. What happened? Why here? What can I change?

**Example** • The west market ran out of food. The farm has 42 units ready, but carts spend most of the trip waiting at the east gate. Selecting the warning opens the route. The player can widen the gate, add a second crossing or stock a warehouse nearby.

Show citywide trends for housing, food, jobs and treasury first. Offer overlays for traffic, fertility, habitat and service reach. Detailed panels show stock history, travel times, rent, migration and business profitability. Automate job assignment and ordinary deliveries. Introduce one new decision at a time.

## 7. Playtest and decision log

- Can a new player attract a household and feed it within ten minutes without spoken coaching?
- Can the player explain why a hillside lot is empty and make it develop?
- Can two players solve the same traffic problem differently and verify the result?
- After thirty minutes, does the player want to expand the same city? Ask what they would build next.
- Record where players guessed, which overlays they used and whether a favorite neighborhood emerged.

| Decision still open | Recommended starting point | What would change it |
| --- | --- | --- |
| Full underground map or entrances? | Entrances with inspectable interiors | Players want to design tunnel routes and second entrances more than surface expansion. |
| Hard restrictions or preferences? | Open by default, explicit restrictions available | Players repeatedly block growth accidentally. Test a preference option. |
| How much combat? | Optional threats and guild contracts | Playtests show players want to direct battles even when that interrupts city planning. |
| How large should cities become? | Benchmark a small town before promising a metropolis | Measure simulation speed, route recalculation and readability at increasing populations. |

## 8. Template for future requirements

Copy this for each feature. Keep examples of content separate from rules that apply across the whole game.

- ID, priority and milestone
- Player decision and intended benefit
- Preconditions and default behavior
- Rule and visible outcome
- Costs, tradeoffs and failure recovery
- Explanation shown to the player
- Acceptance check with a starting state, action and observable result
- Dependencies and questions to test
