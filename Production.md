# Fantasy Observer | Production review

The original GDD, simulation and interface requirements and Art Direction PDF govern production review. A passed implementation check is evidence for a specific behavior. It cannot establish visual equivalence, balance or full game completion. Review the same live city across planning, walking, day, dusk and disruption.

## Current build

P6 through P66 extend the original five builds. Start fresh with FO-LANDG in Meadow-v16. [Alder Vale](Alder-Vale.md) covers the controls. Older sections below record what each build introduced. See the current [handoff](docs/observer/TASKS.md) for the latest verification folder. Measurements apply to the recorded test hardware and town.

## Gameplay priority

The owner considers the current visuals sufficient to proceed with gameplay. Prioritize player decisions, autonomous responses and clear feedback in Alder Vale. The following art notes remain a record of the comparison.

## Visual acceptance

Compare all ten views at street level and from above. The gallery uses the original companion PNGs at full resolution and unedited engine output. Free Build starts empty. These review towns and camera positions are automated examples of what can be built. Open the earlier build below a comparison to inspect the same view where available. Terrain now rolls within the playable area, with automatic grading around sites. The paintings still have softer silhouettes, richer foliage, more expressive faces and greater variation in street life. Copperdeep still uses one playable floor, canopy homes repeat on a grid and the ferry serves a narrow channel. A normal-speed interactive art and performance review remains open. The synchronized orbit is an offscreen fixture and excludes window presentation.

### Village review sheet | PDF pages 4 and 13

The gallery uses ten original art plates. Click a still for full resolution. The Play button advances 20 fixed camera stops at five frames per second. This checks visibility during approach. The city is paused, so the sequence cannot measure live motion quality or frame pacing.

| Check | Decision | Evidence and next check |
| --- | --- | --- |
| Hilltop | Revise | In vale_hill the mill and crossing are easy to find. The refuge dominates the farm and the livestock is small at this distance. Check the cottage landmark with a first-time player. |
| Gate and garden | Pass for this seed | The final approach shows the whole porch, front path, gable and chimney. A route from the crossing reaches the occupied plot. The same home and door survive restore. |
| Dusk and planning | Revise | vale_walk19 and vale_return use the same camera. Diamond panes pick up the light. Compare vale_plan and vale_lanterns at normal speed. Check reduced effects, larger text and non-color cues together. Tracks turn at junctions, but road placement remains on a grid. |
| Variation and age | Revise | The roof test checks the added tiles against unchanged underlying vertices. Compare vale_heir to vale_walk19. More variation in adjacent silhouettes and garden layouts would reduce visible repetition. |
| Neighborhoods and harbor | Revise | The foundry walk adds depth to Copperdeep. Its upper level is scenery. Canopy terraces remain regular, and the river harbor lacks the coastline of page 8. |
| People and materials | Revise | Faces blink and hold individual expressions. Crowd gestures, cloth, tree edges and rock faces remain more geometric than the paintings. Check walking residents, guard motion and trade at normal speed. |

## P1 Graphics and interface

Use the bottom tool belt in Free Build. City opens L streets, C defense, H history and J creator. Select Inspect and click a site for details. The new preview render path adds varied architecture, roads, lighting, river crossings and seasonal foliage colors. The 4K path composites a native interface over a scene capped at 1440p equivalent. See vale_overlook, vale_lane, vale_dusk and vale_plan. The river yields to construction, hills surround the flat placement grid and the art remains stylized. Static captures do not measure interactive FPS or establish full PDF parity.

## P2 Treasury and city management

Open Treasury with F or click the balance. Start with 20,000 crowns or select unlimited funds. Road drags quote the changed cells. Public site costs, taxes, funding, borrowing, bonds, wages, private property accounts, hardship and relief run in Free Build. Click a home or firm with Treasury open to inspect its accounts after midnight. Daily postings include customs. Projections batch up to 30 days after day 120. See finance-check.json and vale_finance.png. P2 used Meadow-v10. Pricing and fiscal policy are initial tuning.

## P3 Specialized buildings and services

Civic > More services opens thirteen individually sited facilities with construction costs and upkeep. Placement reserves only the footprint on open or unclaimed land. An adjacent road enables autonomous construction and hiring. Inspect a facility for served demand, local access and staffing. The services trial disconnects and restores a library and checks reserve food conservation separately. The automated report passed. Opening a screenshot during compression locked the PNG, so the ZIP was repacked from the completed review directory and checked separately.

## P4 Goals and civilization progression

Open Goals with O. Optional petitions offer advice and rewards. Direct study, fund discoveries and sponsor the Great Forge. Honors tracks happiness, prestige and dated achievements. P4 originally recorded one score. P9 separates district coverage and local records. The replay completed a petition on day 5 and finished the wonder in historical projection. See vale_ambitions.png and ambitions-check.json.

## P5 Households and civic life

Open Council with P and click a home after the first week. Change charter, vote, offer training, toggle mutual aid or regulate migration. Workers can change jobs, strike or move from Haven. Opt-in disputes affect trade and migration. Skills and friendships belong to households. Historical projection holds street movement and jobs fixed and batches household reviews annually after day 120. See society-check.json and vale_society.png. P5 used FO-LANDB and Meadow-v11.

## Acceptance checks against the original design

Use the sibling [Art Direction PDF](../fantasysim-items/2026/Requirements/Fantasy_City_Builder_Art_Direction_v0.1.pdf) and [GDD](../fantasysim-items/2026/Requirements/Fantasy_City_Builder_GDD_v0.2.md). Compare the following evidence in the latest review directory when reviewing these areas.

| Area | Reproduce in Free Build | Scope of the check |
| --- | --- | --- |
| Art | Compare vale_overlook, vale_plan, vale_lane and vale_evening with pages 3, 4, 7, 10, 12 and 13. Use OBSERVER_NATIVE=1 for native scene detail at 4K. | native-orbit.json measures synchronized rendering with camera motion. Evaluate live pacing, atmosphere, crowd density and legibility separately. The art uses procedural geometry. |
| Finance | In F > Bank & property, give a private firm credit, settle, then transfer ownership. Review the 30-day projection. | banking-check.json tests recovery, public and private accounts, an ownership round trip and replay. The forecast assumes stable net income. |
| Institutions | Compare vale_landmarks with the catalog. Adjust funding and disconnect a library. | services-check.json reports staff, eligible demand, coverage, costs and recovery across the surface and canopy. Check silhouettes at normal zoom. |
| Progress | In O, choose Further study, Wonders or Pledges. Record two cities under City records. | legacy-check.json exercises new studies and completion dates. The local chart ranks the last twelve manual records, including repeated snapshots from one city. |
| Society | In P, open Journals after midnight and follow a resident. In Diplomacy try overlapping trade, culture and research agreements. | journals-check.json and diplomacy-check.json verify local sharing, disputes and replay. lantern-check.json measures 10,000 residents on controlled street layouts. Citywide history projection preserves street snapshots. |

## P6 Illustrated streets and native rendering

Compare vale_overlook, vale_plan, vale_lane, vale_evening and vale_dusk. The channel is recessed, the build plane stays level and new landmarks include arched crossings, trees, dormers and shutters. Residents, carts, icons, stone paving, clay courses, sky shading and lamp spill have richer detail. Set OBSERVER_NATIVE=1 before launching to bypass scene scaling. Native orbit rendered 64 measured frames at 3840 x 2160 on RTX 4090 with median 1.04 ms and p95 2.49 ms. This synchronized offscreen test excludes presentation, input, and simulation time. Live performance and comparison to the illustrated PDF remain human checks.

## P7 Banking and financial recovery

Open F > Bank & property and select a home or firm. Switch lenders, take out or settle credit, buy a private firm or sell to a household. Watch the flow of profits and losses. The 30-day forecast extrapolates current net income less arrears. Restructure at 1500 unpaid crowns, request aid and restore credit. See banking-check.json and vale_banking.png.

## P8 Civic landmarks and service coverage

See vale_landmarks.png for the full set of staffed civic sites. A separate 1,252-resident trial measures each specialty against eligible demand and available staffing. Operating costs fell from 55 to 42 crowns per day when funding fell to 75 percent. The library lost service after road removal and recovered when reconnected. See services-check.json.

## P9 Studies wonders and city records

O > Further study adds six fields. Pledges can run concurrently and grant titles. A temple hosts the Hanging Gardens, a guild the Hall of Guilds and an academy the Moon Observatory. Studies and wonders change service capacity and record honors in history. Compare the last twelve manually saved snapshots in City records across local cities. See vale_legacy.png and legacy-check.json.

## P10 Resident histories and regional diplomacy

Open P > Journals after midnight to inspect individual memories, food sharing and friendships or follow a resident. P > Diplomacy offers simultaneous agreements, counteroffers, disputes and arbitration with three states. FO-LANDC sessions use Meadow-v12. The 10,000-person trial saved and replayed 10,000 journal pages at midnight in a 5,060,888-byte save. The measured midnight tick took 15.25 ms. The separate 96-tick movement benchmark recorded a 4.90 ms median and 5.52 ms p95 after indexing staffed jobs. The RTX 4090 native 4K offscreen orbit recorded 1.20 ms median and 3.24 ms p95. Gameplay balance, player acceptance of the art and live display pacing remain open.

## P11 Street life and river valley

Against Art Direction pages 3, 4 and 7 the first capture showed a rigid row of idle people, bare banks and white peaks obscuring the sky. The second pass grouped actual residents by frontage, lowered the ridge and planted both banks. Compare vale_market, vale_banks and vale_lane. Middle drag now allows an eye-level street angle. Occlusion at corners uses scene depth. Soft geometry and painterly detail still need comparison in play.

## P12 Market square and lantern light

Develop a second commercial property with at least 2x2 cells on the same road network to create a fountain court. Press Z to visit the nearest square on your level. V hides controls and R resets. Compare vale_court and vale_festival with pages 7 and 10. I moved hanging lamps to the rear of the court and refined the approach after a post obscured the fountain. The jets, pennants and light cast by buildings are part of live play.

## P13 Illustrated tools and road planning

Compare vale_plan against PDF page 12. The road tray previews both buildable surfaces. Drag to see dashed frontage, route edges, endpoints and the actual tile count and crown quote beside the cursor. The base bar retains the total and cancellation hints. Road construction still follows the tile grid.

## P14 Blue spires and the farming village

Compare vale_capital, vale_moonbridge, vale_spires and vale_mill with pages 3 and 4. New town views use real estate placements and the immersive camera. Amber lamps replaced bright cyan markers on bridges after the first review. M visits a mill. The terrain remains flatter than the painted capital.

## P15 Copperdeep and the elven canopy

Compare free_copperdeep and free_boughs with pages 5 and 6. Use F7 and F8 in the same Free Build city. Mine lifts gain a copper wheel. Decks have branching supports and gold vine rails. Homes change architecture with their level. The reference has more vertical streets and varied platforms. Fixed an overhanging lift trim and reduced hidden flower vertices before verification.

## P16 Mounted streets and the ferry quay

Use N on a connected surface road. Left and right request turns, up cancels, Space stops or starts the horse, and Esc returns. The simulation keeps its previous clock setting. Stone crossings add a gate when clear. The Last Ferry adds the working cargo boat, crane and lighthouse when there is room. Compare vale_ride and creator_quay against pages 11 and 8. Run scripts/Compare-Art.ps1 -Review 20261220-110044-271 -Baseline 20261220-101747-679 to recreate the local gallery. Omit -Baseline on machines without P10. Confirmed all 24 embedded PNGs match their source bytes.

## P17 River vegetation and light

Compared the final landscape, gate flowers, sky, lantern court and neighborhood captures against the previous build. The first foliage pass failed the 1,250,000 vertex limit. Concentrating folded foliage along the river restored the existing budget. Open target/reviews/20261220-110449-525-art-review.html for ten pairs and four earlier views. Verified all 24 embedded images byte for byte. The native orbit median was 2.8403 ms over 64 synchronized samples on this machine. Review performance during live play separately.

## P18 Rolling terrain and branching woodland

Compare vale_capital, vale_plan and vale_overlook with P17 and pages 3, 4 and 12. Slopes now reach into the playable map. Building and planting level their sites without new tools. The surface camera and picking ray sample the same triangle heights as the land. Fewer hidden flower faces and simpler outer tree crowns kept the original woodland budget.

## P19 Gabled streets and orchard courts

Compare vale_gables, vale_mill and vale_market against pages 3, 4 and 7. Street homes use offset wings, dormers, swept eaves, entrance arches and flower boxes. Orchard trees carry layered sprays. The home test now covers 96 variants within the existing vertex limit.

## P20 Residents at street level

Press U near a street to frame an actual resident in their current position. The city clock keeps running if already playing. Zoom in for faces and clothing. The first still frame caught a raised boot on a stationary resident. Idle poses now keep both feet grounded and animate separate gestures. Compare vale_faces and vale_ride with pages 7 and 11.

## P21 Soft light and orchard detail

Compare vale_faces and vale_gables with the previous milestone. Smooth surface directions now shade faces, clothing and orchard foliage. Packing directions into tagged color channels preserves the six-float mesh format. Verify both the rotated and mirrored cases before changing vertex decoding. Compare-Art now includes 13 views. Checked all 37 gallery images against the source artwork, current captures and P17.

## P22 Grazing fields in Alder Vale

Y visits the closest developed surface farm measuring at least 3 by 3. Cattle and sheep graze beside crops. This is visual detail with no effect on food or staffing. The first screenshot exposed a hidden farm, so the camera now keeps the targeted field visible. The regression test uses actual renderer occlusion. Compare vale_pasture with page 4 and vale_faces with page 7. Open target/reviews/20261220-112653-431-art-review.html or run scripts/Compare-Art.ps1 -Review 20261220-112653-431 -Baseline 20261220-110449-525. Checked all 39 embedded images against the originals. Further review should focus on rigid crop rows, building spacing, painterly material detail, facial expression, crowd variety and rolling streets.

## P23 Village faces and painted stone

Compared vale_faces, vale_gables, vale_capital and vale_pasture with P22 and pages 3, 4 and 7. Added rounded stone courses, reflected daylight, glazed roof details, curved caps and chimneys, varied eye and brow shapes, hair, tailoring and individual crop heads. Close grass highlights looked too strong in the first review.

## P24 High gardens and foundry walks

Compared free_copperdeep and free_boughs with pages 5 and 6. Copperdeep has a lit foundry gallery above its northern arcade. Tall trees carry lookout rings in clear areas, with smaller branching trees in deep home gardens. Removed duplicate rear planters to keep the original vertex ceiling. The paired garden beds still showed repeated cones. Grass highlights are softer in vale_pasture.

## P25 Blossoms and working wharves

Compared free_boughs, creator_quay and vale_court against pages 6 to 8. Five-petal flowers replace cones on canopy parcels. Ferry foam follows speed and settles at the landings. Stacked cargo, cloth rolls and customs flags use free dock rows. Individual fruit uses rounded normals. The navigable channel remains narrow compared with the painted harbor.

## P26 Customs at street level

Compare lantern_cargo with page 7. A porter carrying a bound pack stands by a spoked cart at the actual depot. The wagon follows the cargo ledger and sheds its sacks on unloading. Customs gates turn to span the road. Lanterns and baskets follow the relaxed hand on stationary residents. The cast moves between simulation stops and does not yet mime individual exchanges.

## P27 Citadel cliffs and country lanes

Compared vale_spires and vale_capital with pages 9 and 3, then lantern_cargo against P26. The inner citadel stands above the moat on a stone terrace. Stairs meet the street-level gate. Guards have crested helms, grips and shields. Ruts follow the 16 possible dirt lane connections. The simulation still routes on cells. The painted cliff extends beyond the site and the painted roads have longer curves.

## P28 Lantern light and living faces

Compared vale_lanterns with the previous build and page 10. Amber spill reaches the opposite curb, people pick up nearby light and paving reflects the lamps at grazing angles. Window light stays local. Check diamond panes in vale_faces with the painted market on page 7. Residents blink on individual cycles and shift gaze and expression. Widened the stronghold view for more clearance above the flag.

## P29 The garden cottage journey

Pages 4 and 13 ask for a repeatable village journey. Compare vale_hill, vale_walk00 through vale_walk19 and vale_return. The first close framing cropped the roof and path. After two revisions the final approach includes the chimney cap and front gate. Verified a route from the crossing and the same entrance after restoring the city. The 20-frame gallery sequence moves the camera with the simulation held. Dusk changes lighting only.

## P30 Retiling after inheritance

The PDF page 13 variation check uses the P29 cottage after 31 projected years. The first patch hid behind the dormer. The revised courses appear on the outer slope. Surface cottage parcels with an ID divisible by three show fresh tiles after a deed passes to an heir. H > Households reports the acquisition day. This is cosmetic and adds no cost or new management task. The 24 added vertices leave the original cottage intact. Replayed the camera control logic with a test harness. Run scripts/Compare-Art.ps1 -Review 20261220-122106-439 -Baseline 20261220-112653-431 for twenty comparisons with all ten original plates and the village sequence. Verified all 77 embedded images byte for byte. See the village review sheet above for remaining work.

## P31 Food supply and market relief

In Alder Vale open L > Food or click a missed meals alert. Visit short homes and inspect supply, routes and baskets. Leave local supply in charge or authorize up to 24 or 96 meals after each serving. Orders use the treasury and staffed markets. During a relief round shoppers take only what their families need for the next meal. The paired village test saw missed meals with local supply alone and none with relief. It checked deterministic restore, food conservation and midnight posting. A separate test covers a severed road, a five-crown budget and paused synchronization. See lantern_food.png and Alder-Vale.md. Prices and caps are initial tuning. Imports enter market stock directly without foreign wagons. Historical projection holds street meals still. Start fresh with this build.

## P32 Work shifts and evenings out

In P > Journals follow a resident or change the city between six and eight hour shifts. Starts rotate between 06:00, 08:00 and 10:00. Farm attendance earns extra meals every four ticks while storage permits. Baseline production and services still run on assigned staffing. Shopping takes priority. Fed residents can visit a connected market from 16:00 on short shifts or 18:00 on regular shifts and head home at 21:00. Inspect shows their current activity. Projection holds street time.

## P33 Household needs and migration

P > Households shows the latest live midnight review. Actual meals, road access, savings, a staffed local clinic and school, and evenings out affect happiness and weekly confidence. Willing households can welcome a newcomer. Host grants pay 40 crowns on successful arrival. After three strained reviews an unemployed guest can leave at weekly review. Check Migration and Mutual aid to adjust existing policies. Historical projection holds household needs still.

## P34 Competing farms and shops

F > Competition lets you inspect household invoices, business offers, orders and revenue. Staffed firms in the same road district compete on price and queues. Scarcity and rival counts affect the next offers. Toggle fixed rates to charge two crowns per local supplier. An absent supplier costs four outside. Cash settlement affects profits and taxes independently of physical food collection. A projected finance batch uses one price review.

## P35 Council hearings and civic decisions

P > Hearings or an alert opens cases about bread, medical access, industry, schooling and welcoming neighbors. From day two the council gives three days to choose, then resolves the issue without spending public funds. The next case can open 14 days after a ruling. Decisions affect happiness and prosperity for ten days. Some fund study or transfer money to poorer homes. Family grants cannot create food. Historical projections use the latest street conditions.

## P36 Civilization and lasting traditions

Open O > Civilization. Maintain a working settlement to become a Borough, Chartered city, Regional capital and Civilization. Each new stage retains earlier conditions. Earn 7, 30, 180 and 730 days of progress respectively. A bad day costs one day of progress. Choose Stewardship, Guilds or Learning before promotion. Each permanent award adds 20 prestige and increases capacity at the relevant staffed sites. Promotions appear in history exports. The latest household review now contributes a quarter of the base city happiness score before hearing effects. Historical projection uses the latest live household review. Balance and long-session pacing remain open. Reviewed vale_journals, vale_households, vale_competition, vale_hearings and vale_ages. The legacy trial with later unlimited funds recorded promotions on days 8, 38, 383 and 4131. See legacy-check.json.

## P37 Daily accounts and a working village

F1 > Start village now connects seven homes, a farm, a market and a workshop on the same street. Residents prefer nearby stocked markets. The seed 46 starter reached Borough on day 8 and missed no portions over the first fortnight. The previous layout had no suppliers and all seven homes were in hardship by day 120. Projections now post every day and carry fractional taxes forward. F shows the thirty-day operating trend, including the effect of tax above 15% on cottage income. Repaying a private account blocks another draw until tomorrow. The regular-funds trials replace the unlimited overrides. Run cargo run --locked --release --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example balance for the tax comparison with live streets through day 15. The larger layout at 75% funding stayed solvent at 15% and 20% tax, but 25% put 43 homes in hardship by day 365. These are layout-specific results.

## P38 Paid wonders and a regular treasury campaign

Start with F1 > Start village and follow the route in Alder-Vale.md. O > Wonders offers Regular, Rush and Paused. After the 800-crown commission each staffed crew costs 10 per day and an optional second shift costs 30 more. Crews leave 1000 in reserve. From Chartered city onward at most a quarter of households may be at financial risk. Both normal and rush playthroughs used seed 46, 20,000 starting crowns, full service funding, a Free Borough pledge and 20% tax after day 100. In campaign-check.json the 58-home town cleared Civilization on day 4131 at regular pace or day 2671 with rush, spending respectively 29,200 and 58,400 on crews. Projected reserves stayed at or above 11,303 without borrowing or arrears. Rapid expansion missed 24 portions and a two-day housing delay missed 19. Both recovered by day 31. The 30% tax stress branch put 53 homes at risk. The campaign runs live to day 31, projects history, checks deterministic restore and resumes one live day. This measures a specific strategy, not general balance across seeds. See vale_campaign.png and the small mine timing in the review. In generations-check.json the 1000-year mine run took 528155 microseconds versus 80437 in the P36 review. This is a single small-settlement comparison. Large projected cities may take longer.

## P39 Get groceries home before the meal

Shoppers account for baskets already headed to a stall, prefer enough stock for the family, include the return distance and can stop on their way home or retry at another stall. Arrivals at serving time count once. Stock still changes hands only on pickup and delivery. Seed 46 missed 24 portions in rapid expansion and 19 with staged housing before this change. The regular treasury village grew from seven to 58 homes with zero missed portions during days 8–30 in both openings on seeds 46, 7, 23 and 91. Repeat with cargo run --release --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example growth. Genuine shortfalls and disconnected roads still need supply or relief.

## P40 Faster daily settlement in Generations

A Generations jump reuses the street layout, job list and supplier assignments while quotes stay fixed. The first projected day handles any remaining live changes. Stock, quotes, wages, interest, taxes, institutions and civilization still settle daily. No state is shared across jumps. The UI now shortens the 730-day batch above 123 households to keep Stop responsive. Archive and save limits are unchanged.

Repeat with cargo run --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example projection. Median of three local release runs per case, timing only City::project with regular funds. One home over 1,000 years took 641.4 ms before and 114.2 ms after. The 54-home neighborhood over 100 years went from 570.5 to 77.3 ms. With 288 homes over ten years it went from 480.3 to 61.5 ms. Saved CRCs matched in all three cases. Six successive 370-day jumps with policy changes matched one-day saves byte for byte. The four paid growth reports also matched P39. These are historical projection timings. Live simulation and rendering run separately.

## P41 Feed neighborhoods across freight lifts

Lifts move farm carts between levels. Each separate walking district needs a staffed market. Dispatch now ranks next-meal shortages ahead of reserves and accounts for pantries, shoppers and inbound loads. Households share first servings before collecting reserves. In nine seed 46 layouts the first twelve meals went from 102 missed portions in total to zero. All 36 combinations of farm level, largest neighborhood and seed (46, 7, 23, 91) passed with no imports, borrowing, arrears or unlimited funds. Run cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --test supply -- --nocapture.

## P42 Recover deliveries during lift outages

Before this change a canopy lift closure after crossing held the cart on the destination level. A closure before crossing could stall the entire farm. Carts now route from their actual tiles, divert to a reachable staffed market with room or hold picked cargo. Unpicked reservations release when disconnected. L > Food distinguishes a broken freight connection from a local shortage.

Tested underground and canopy lift closures at reservation, pickup and after crossing. All six save and restore comparisons agreed with uninterrupted play. During a separate six-meal isolation starting before the first delivery, missed portions without imports fell from 445 to 290 in the canopy trial, all in the isolated district. Underground isolation missed 235. Emergency orders brought both to zero for 696 and 564 crowns respectively, including the order for the upcoming meal. Restoring the lift or adding passenger stairs separately returned the final meal to zero misses without imports. Regular treasury throughout. Repeat with cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --test supply -- --nocapture.

## P43 Aging and population in Free Build

Roadmap section 14 adds P43–66. Open P > Households > Population. Live midnights age residents. Children consume food and join the workforce at 18. Initial adults have staggered ages. The starting lifespan is 80 years with active duty delaying removal. A new adult takes over a home without an adult. Historical jumps still freeze the street. Funded tests covered a natural birth on the 32nd midnight, replay, food conservation and an accelerated old-age death.

## P44 Live families and inheritance

P > Households > Families shows the current head, spouse, children and inherited balance for the selected home. Adults in the same home can marry after seven live midnights. Births require a willing household, a couple with at least one partner under 46 and space. Adult children inherit first, then a spouse or another adult. Cash stays in the shared household account. A living deed follows succession when the street head still owns it. Historical jumps retain their independent title history. The funded test followed a birth and accelerated adulthood and old age to verify the heir, savings and save restore.

## P45 Housing demand and rehousing

P > Households > Housing reports appeal, overcrowding, unmet beds and waiting families. Missing beds reduce joy and host preference. Families displaced by demolition wait off map and take priority when homes finish. Staffed services and space rank simultaneous openings. Builders skip the normal shortage delay while families wait. Rehousing preserves ages and household ties with new street IDs. Accounts, job history and journals remain tied to the former address or IDs. The funded test saved after demolition and confirmed identical moves to the served neighborhood on reload.

## P46 Education and skilled careers

P > Households > Careers tracks five occupations. Staffed schools and educational institutions distribute lessons within reach. Skilled work takes 70 employed days or 35 days plus 14 lessons. Mastery needs 70 days and 35 lessons. A skilled or master worker earns one or two extra crowns when selling exports and adds twice that to sales. Public pay reflects skill and funding. Historical jumps freeze lessons and practice. A funded village comparison measured 11 vs 12 crowns per day at day 39, then 13 for a master farmer at day 74 and identical replay.

## P47 Household wealth and social mobility

P > Households > Wealth shows last live midnight cash per resident, class changes and the cash share of the richest fifth of homes. The bands start at 0, 8, 30 and 100 crowns. These describe cash reserves and exclude property and debt. With Mutual aid on, affluent homes can share up to eight crowns of daily surplus with a household after two poor days. A funded test redistributed existing household cash to simulate concentrated wealth, verified movement both ways, conserved the total and checked the disabled policy and save replay.

## P48 Public safety and household reports

P > Households opens Town life. Keep the inspected home visible while switching between the six reports. Live property theft removes six crowns. A connected funded watch house reduces exposure and gathers evidence. A town hall accelerates hearings. Successful claims recover the stolen amount. Expired and reassigned claims close unpaid. This first justice model covers property cases without individual offender trials. The funded test compares a broken and restored watch route against an unguarded branch and replays a pending case.

Run cargo run --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example life for a full street year without historical jumps. Seed 46 initially logged 77 thefts and no births. A first annual birth window and 120–210 days of precautions after a case now yield four births, two deaths, seven marriages, 21 unguarded thefts and 35 residents in that village. Minimum treasury 19,946 crowns, no missed meals, 12 save checks. This is one starting layout. P43–48 are live systems. Full historical continuity remains P65. After demolition, waiting groups retain household ties and ages but receive fresh street IDs upon placement. See the six vale_population through vale_justice captures. P49 is next.

## P49 Textile production across districts

F > Economy shows flax from staffed farms, cloth woven by industry and coats finished at markets. Each stage handles one family batch per live midnight across connected freight routes. Stores hold twelve batches. Oldest unfilled orders take priority. A household gains five joy for fourteen live days. Select a firm to diagnose missing inputs. Transfers use district connectivity, without separate visible wagons. A funded village test interrupted the farm road, observed stalled weaving and recovered after reconnection with matching save replay.

## P50 Regional markets

F > Economy > Regional trade shares the Copperdeep road gate and border. Enable imports for mills missing flax or export surplus coats after local orders. Private accounts settle at changing quotes. Tested purchases, sales, border closure, price recovery and deterministic reopening on regular funds.

## P51 Enterprise lifecycles

Select a business and open F > Economy > Enterprises. Profitable firms can reinvest 120 crowns after 35 days to attract customers or earn an industry premium. Repeated payroll shortfalls close the firm. Recapitalization or restored export access can reopen it. A funded workshop expanded, failed, saved and restarted on both replay paths.

## P52 District relief institutions

Civic > More services offers two new 2x2 sites. Soup kitchens ration uncommitted farm meals to hungry homes on the same road network after granary relief. Night shelters lend up to 12 beds to overcrowded local households during live reviews. The funded trial checked bed use, meal conservation, disconnection and recovery after save and reload.

## P53 Department budgets and repairs

F > Economy > Departments cycles roads, care, schools and safety through 100%, 50% and 150% of the city rate. Cuts reduce costs and coverage. Road maintenance arrears slow farm carts to 75% or 50%. Restore full city funding and set roads to 150% to clear arrears. The paid trial saved 12 crowns in six days, delayed a shipment, then matched baseline costs and delivery time after repairs.

## P54 Economic cycles and bridge funding

F > Economy > Economic cycles shows the live demand score, household hardship, idle firms, trade access and debt pressure. Prosperity at +35 raises cottage pay by one crown per home. Recession at -8 cuts it by one. At -12 with at least 4,000 debt, arrears or receivership, private credit freezes and cottage pay falls by two. A 200-crown bridge payment goes to up to ten firms with the least cash. It supports demand and unfreezes private credit for ten live days. Wait 30 live days between payments. Restore exports and reduce debt for lasting recovery. The historical projection uses the current rate and does not advance the live cycle.

Compared funded crisis and recovery paths with save replay. Reviewed the five new economy captures and both service views. Seed 46 ran 365 live days with zero missed portions, a 19,946 crown floor and 12 save checks. Growth seeds 46, 7, 23 and 91 replayed with no missed growth meals and projected cash at least 11,301. See target/life54.txt and target/paid54.txt. Start a fresh town. P55 Cultures follows.

## P55 Peoples and shared traditions

P > Peoples reports human guild fairs, dwarven forge craft and elven grove tending. Local staffed seats add up to six household joy. Libraries add up to four through shared stories in mixed districts. Select a home for attendance. The paid test cut and restored library access and replayed the recovery.

## P56 Magical professions and mana

P > Peoples > Magic cycles personal casting, powered healers and powered scholars. Hospitals and groves boost health, academies research. Casters recover one personal mana per live midnight and spend two, or use six from L > Utilities after critical loads. Seven rites double skill. A funded two-academy trial saturated a main, widened it and removed the source with matching save replay.

## P57 Hearth faith and annual vigil

P > Peoples > Festivals sponsors a temple vigil for 60 crowns every 365 live days. Attending households gain two joy. Adults teach children the lantern custom, raising their seven-day festival bonus from six to eight. The funded test compared annual and paused observance and replayed a second vigil. Another restored road access to a temple.

## P58 Neighboring governments

P > Peoples > Neighbors tracks Haven and Copperdeep as regional populations, towns and reserves. Councils meet weekly and leadership changes after 84 live days. Builders invest sooner and stewards extend aid sooner. Exports, river agreements and the freight gate affect prosperity. Closing the pass halted Copperdeep growth while Haven continued. Restoring access and replaying recovered growth. Neighboring towns are simulated in the report, without additional editable maps.

## P59 Alliances and rival claims

P > Diplomacy > Alliances offers an 84-day exclusive charter for 90 crowns with Haven or Copperdeep at 55 goodwill and an open route. Returns depend on towns, reserves and access. An excluded rival loses goodwill and suspends regional exchange. Mediate for 45 crowns to reopen access. The funded test checked exclusion, settlement, mediation, expiration and identical replay. Distant powers retain their existing treaties.

## P60 Optional conflict and reconstruction

P > Diplomacy > Frontier controls a seven-day campaign against Copperdeep. War starts off and requires both enabling war and ordering a march. Staffed castles, citadel supplies and a Haven alliance support commanders. A ceasefire preserves the current frontier. A victory can secure a crossing if Claim land was selected. Defeat risks losing one. Peaceful purchase needs 65 goodwill, open trade and 420 crowns. Control affects tolls on the regional road. Sieges and four or more points of damage block customs and textile trade. Repairs cost 20 crowns per point per live day. This is strategic control of the ford and pass. Homes and property on the 96x96 map stay intact.

The funded trial compared peace, purchase, siege defeat, early ceasefire and a supplied citadel victory, including save replay and paid reconstruction. Reviewed six captures from vale_peoples to vale_frontier. Growth seeds 46, 7, 23 and 91 replayed with zero missed growth meals and projected cash at least 11,301. Seed 46 ran 365 live days with 12 save checks, no missed portions and a 19,946 crown floor. See target/paid60.txt and target/life60.txt. Regional towns and crossing ownership are modeled through reports. Live household, faith and frontier developments remain separate from historical projection pending P65.

## P61 Seasonal agriculture

F > Economy > Seasons or P > Peoples > Seasons forecasts weather in five-day periods. Four 90-day seasons align aging, anniversaries and annual reviews to the 360-day design calendar. Surface harvests respond to rain, drought, autumn yields and frost. Underground farms keep normal output. Authorize covers and irrigation at three crowns per farm on adverse live days to restore field output to at least 95%. Tested winter payments, replay, birth, inheritance and food conservation.

## P62 District emergencies

P > Peoples > Crises tracks river fever, flash floods and mana storms separately. Set severity, frequency and automatic dispatch for each hazard. A crew costs 60 crowns. Clinics and hospitals, shelters and academies reduce local harm. Untreated households spend savings on the emergency. The funded trial compared containment, untreated losses and recovery across a reload.

## P63 Council factions and rebellion

P > Peoples > Politics shows the household and guild ballot, current chair and tax resistance. Sustained heavy levies can unseat the chair and halt household tax receipts. Concessions divide 60 crowns among up to six poor households for fourteen days of calm. Lower taxes to address the cause. Tested elections, strike, aid, reform and replay with a normal treasury.

## P64 Living goals and achievements

O > Living goals unlocks six parallel challenges as the town grows, diversifies, enters winter or faces crises, regional competition and tax unrest. Streaks reset after setbacks. Each achievement keeps its date and adds ten fame. Enabling unlimited funds disqualifies the treasury challenge only. Tested funded emergency recovery, replay and a full import-free winter through the first morning of spring.

## P65 Living history and rewind

H defaults to Living. Advance a day, month, year, decade or to a wedding. Each jump runs every street tick, including births, meals, succession, work and regional responses. Stop between ticks, compare cash and population or rewind the most recent jump before leaving H. Pin today for a durable save. Switch Mode to Ledger for fast long projections with street activity held. Living can take much longer in large cities. A funded year matched ordinary play exactly, including save restoration and rewind.

## P66 Scale and balance

The simulation now skips redundant registry cleanup on live ticks, checks unfinished plots in one pass and uses packed route visitation flags. Freight favors a shorter estimated trip when district urgency and stall inventory including inbound loads are tied. Two funded six-district towns at 10% and 15% tax saw seven-day median costs after opening fall from 523 to 423 and 528 to 401 ms per live day. Opening missed portions changed from 4 to 8 and 34 to 9, all at tick 192. Waiting at home and weighting distance ahead of reserves both performed worse overall.

Run cargo run --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example scale66 -- 60 25. Each city ran 60 live days, 25 Ledger years and a live day after restore. Seeds 46 and 91 peaked at 1,193 and 1,197 residents with 19,184 and 17,984 crown floors and no further misses during those 60 days. Both matched after replay. Archived saves were under 1.12 MB, restores under 8 ms and peak process working set under 16 MB for the headless example. Ledger extrapolated 6.42 and 9.41 million crowns with street conditions held. Treat those surpluses as projections. Longer live trials and human review remain open.

The full 360-day village run held at least 19,946 crowns with 12 reloads and no missed meals. Four growth campaigns replayed with no missed growth meals and a projected floor of 11,301 crowns. Unlimited funds stayed off. See target/scale-gaps.txt, scale-after.txt, scale-long.txt, paid66.txt and life66.txt in target. Capture coverage adds Seasons, Crises, Politics and Living goals. Inspected these four captures and history_family. Route targets passed. Seasonal weather affects agriculture while terrain art remains unchanged.

## R1 Independent food supply review

L > Food > Last shortage cycles through affected addresses from the most recent missed meal, even after a delivery or reload. Next short home checks current stock. The report now identifies incoming carts and disconnected farms after workers lose access. In an independent automated start on seed 73, cutting the road left seven homes short. Restoring one road tile restarted local delivery without imports and replayed identically from a save.

Verified with normal funds, strict Clippy and locked workspace tests. 248 tests passed in target/p67-test.log. See sim/tests/independent.rs.

## R2 Extended seasonal balance

Seasons now charges three crowns per outdoor field on adverse days. Underground farms already produce at full rate and are exempt. Four matched five-year live runs on seeds 46 and 91 compared autonomous villages with farm aid and automatic crews. No meals were missed, cash stayed at or above 19,946 and all 80 quarterly reload checks matched the following day. In the severe, frequent trial, 42 crew dispatches cost 2,520 crowns and prevented 5,304 crowns of household losses. Farm aid cost another 2,520 without changing missed meals in this well-supplied village. The previous large-city opening risk remains.

Verified with normal funds, strict Clippy and locked workspace tests. 249 tests passed. See target/p68-test.log, endurance-final.txt and paid68.txt under target. Four growth replays had no missed growth meals. Run cargo run --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example endurance -- 5.

## R3 Windows playtest readiness

Unzip the entire Windows playtest and run Play.cmd. Saves and world packages use FO-LANDD, with fresh local storage in Meadow-v13. Pinned history and the source timeline now use verified staged writes and separate previous-good backups. Recovery reports when a backup was used. Forking and returning clear the temporary rewind point.

Verified with normal funds, strict Clippy and locked workspace tests. Strict Clippy and 250 tests passed including keyboard grayscale startup, injected storage failures and history recovery. Day 89 restart and cycle isolation, replay and route checks passed. Four funded growth trials and the 360-day village had no missed growth or village meals. See target/paid69.txt, target/life69.txt and target/reviews/20261220-211104-817.zip. The extracted executable in target/packages/20261220-211232-699 reproduced all 187 PNGs byte for byte. ZIP checksum verified on this Windows host.

## R4 Design and release audit

Roadmap section 15 defines R4–R13. The design audit in docs/observer/Road-to-1.md maps every A–F review and V01–15 trial to existing controls, evidence and gaps. Standalone playtesting remains available while release gates are open.

Verified with normal funds, strict Clippy and locked workspace tests. 250 tests and four funded growth runs passed. See target/pr4-test.log and target/paidr4.txt.

## R5 Council response to tax pressure

P > Peoples > Politics > Change policy cycles manual control, automatic aid and tax reform. At pressure 7 the council can share 60 crowns with the poorest homes while keeping 500 in reserve, or permanently lower high taxes to 10%. Aid buys 14 days. Late bills block automatic payments. A matched 30% tax trial produced a strike, a paid truce or a peaceful rate cut depending on the policy.

Verified with normal funds, strict Clippy and locked workspace tests. 251 tests passed including funded policy comparison and restored replay. See target/pr5-test.log.

## R6 Graduated city administration

F > Economy > Departments shows daily administration. Each home beyond 64 adds one crown per day. Each beyond 160 adds another. Difficulty toggles Demanding for two additional crowns per home daily. Returning to Standard stops the surcharge on the next bill without canceling debt. Two matched Ledger years verified the exact cash difference and live recovery after restoring normal difficulty.

Verified with normal funds, strict Clippy and locked workspace tests. 252 tests passed including funded difficulty and save checks. See target/pr6-test.log.

## R7 Reroute market shoppers

Shoppers already walking to market now reconsider when a cart arrives. They switch only for a shorter trip with sufficient unclaimed food. The same two rapid builds that missed 8 and 9 portions now missed zero across seven days with no extra starter food. Existing lift disruption and recovery checks passed.

Verified with normal funds, strict Clippy and locked workspace tests. 253 tests passed. See target/pr7-test.log and target/scale-r7.txt.

## R8 Metropolitan scale

Work allocation checks age, duty and district once per resident. Run cargo run --locked --release --manifest-path ../observer-sim/Cargo.toml -p observer-sim --example metro with 2 or 19 rows per level. The funded seven-day city reached 11,700 residents in 3,344 homes across 76 districts with 9,219 crowns minimum, no arrears, imports or missed portions. The final day replayed exactly. Headless median tick time was 5.34 ms versus 0.48 ms for 1,241 people. The weekly review took 22.17 ms. The 10 MB save restored in 46 ms. Peak process memory including two copies was 80.4 MB. Interactive performance at this size remains unverified.

Verified with normal funds, strict Clippy and locked workspace tests. 253 tests passed. See target/pr8-test.log and target/r8-2.log and target/r8-19.log.

## R9 Cultural patronage

P > Peoples tracks each tradition through 90 live days of actual attendance. Pay 300 crowns to back one tradition. Guild fairs add one crown per export job, Forge craft recovers two more portions per successful repair and Grove tending raises the minimum outdoor harvest to 85%. Attendance must continue for the benefit to apply. Changing sponsors costs another 300.

Verified with normal funds, strict Clippy and locked workspace tests. 254 tests passed. A funded 95-day mixed town rejected early spending, compared export income with the Forge alternative, switched sponsors and replayed after reload. See target/pr9-test.log.

## R10 Contextual first steps

F1 now changes its English or German advice as the city develops. It shows the next step from first housing to staffed farms and shops, incoming food, treasury arrears and goals. Missing meals take priority and lead directly to the Last shortage control. The guide updates after repairs.

Verified with normal funds, strict Clippy and locked workspace tests. 255 tests passed including the funded disruption guide, localized widths and keyboard grayscale opening. Independent human observation remains open. See target/pr10-test.log.

## R11 Optional bells and captions

F1 > Bell cues cycles off, soft and clear on Windows. Captions announce arrivals, market delivery, missed meals, recovery and achievements even when silent. Static captions removes the animated timer. The optional playback thread uses generated sounds and a bounded queue. Device trouble leaves visual cues available.

Verified with normal funds, strict Clippy and locked workspace tests. 257 tests passed including funded silent play and waveform checks. A muted Windows media probe loaded the sound. Listening and device variation need human review. See target/pr11-test.log.

## R12 Extended beta and large city rendering

Four ten-year villages completed 160 quarterly replay checks. Both rapid cities had no missed portions across 30 live days. The 11,699-resident rendering trial caught a 512 MiB allocation exceeding the 256 MiB device limit. Dynamic meshes now split at triangle boundaries. Large cities simplify distant buildings and skip offscreen figures while keeping all residents active. The 1080p offscreen benchmark matched headless state at pause, 1x and 12x. At 12x the 95th percentile update plus frame took 50.7 ms on this PC. This excludes display latency.

Verified with normal funds, strict Clippy and locked workspace tests. 257 tests passed. Run scripts/Beta.ps1 -Years 10 and observer-preview with terrain.json followed by --metro-check. See target/beta/20261220-213322-086 and target/metro-final.json. These are automated trials.

## R13 Windows candidate 0.2.0-rc.1 and release hold

Extract the complete Alder-Vale-0.2.0-rc.1.zip and launch Play.cmd. This candidate uses FO-LANDE and Meadow-v14 to isolate the new controls and saved state. Public 1.0 remains on hold. See Playtest.md for independent evaluation. Certification needs human onboarding, extended play, accessibility and audio feedback, a second recipient, clean installation and representative hardware. Review remaining design commitments in docs/observer/Road-to-1.md before a final release decision.

Verified with normal funds, strict Clippy and locked workspace tests. 257 tests, strict Clippy, replay, route targets, four funded growth runs and a live village year passed. See target/reviews/20261220-214027-312.zip and target/packages/20261220-214212-493/candidate.json. The extracted executable reproduced 187 PNGs byte for byte and matched headless play with 11,699 residents in the offscreen 1080p trial. Frame p95 including updates was 28.8 ms at 1x and 39.5 ms at 12x. SHA256 verified. The ten-year beta evidence is in target/beta/20261220-213322-086.

## R14 Street works and forge access

L > Street > Phase paving upgrades a straight dirt road every 12 ticks. Reserve one mined stone per tile plus a spare. Crew fees of three crowns per tile are final. Sell the spare once or recover it on completion. Cancellation returns unused stone and preserves finished tiles. Inspect a short-staffed forge for cut stair access.

Verified with normal funds, strict Clippy and locked workspace tests. The first reload rejected a booked dirt road. Corrected the reservation check. Four concurrent copies of the funded trial match serial save bytes. Tested cancellation, completion and restored forge staffing.

## R15 Regional merchant circuit and river voyages

P > Peoples > Neighbors shows a moving regional chart of seeded terrain and growing towns. Set a trade gate and connect a staffed shop. Weekly orders pay it 12 crowns. Copperdeep sets aside 18 until delivery. The train crosses the wrap and waits out closures. River Lark records voyages with drought limits. Only the rolling chart unloads sectors. Foreign cities remain aggregate simulations.

Verified with normal funds, strict Clippy and locked workspace tests. Checked wrap, border interruption, reload, payment and drought limits.

## R16 Gate recovery and emergency lift reserve

Managed freight lifts charge five crowns to start and hold five mana for a safe descent separate from ten drive mana. After an outage check L > Utilities for the landing and rearm status. A closed market can be bypassed or repaired and allowed to pack down.

Verified with normal funds, strict Clippy and locked workspace tests. Exercised eight gate fault branches, alternative buyers, both road remedies, empty treasury and loan recovery, single emergency descent and restoration. Freight safety is simulated without passenger animation.

## R17 Expedition heir and revival deadline

C > Expedition > Name heir home identifies a resident before sponsorship. Pay 60 crowns initially and 20 on repeat. Return the relic for eight research. Revival requires a recovered body and eight essence before the third day expires. Probate transfers the purse once to the chosen household or guild fallback. See The-Breach.md.

Verified with normal funds, strict Clippy and locked workspace tests. Compared peaceful and risky play. Reloaded immediately before expiry and exercised revival and inheritance. One party and one seam per city remain the scope.

## R18 Independent stacked household leases

Inspect a settled home. F > Leases sets an optional municipal rent of one to three crowns daily after food and tax. Change floors at the same address to manage each lease. Inaccessible homes and households short of cash owe no back rent. Freight lifts cannot replace foot access.

Verified with normal funds, strict Clippy and locked workspace tests. Compared six crowns of rent with a control. Closed canopy stairs with an active lift. Checked reload, reopening, demolition and undo.

## R19 Inherited ancestry in living families

Look in Population and Families for inherited human, dwarf and elf roots. Children retain both parents’ backgrounds after relocation. Mixed heritage supports story sharing at libraries. Neighborhood headcounts continue to track settlement origins. Projected history remains separate.

Verified with normal funds, strict Clippy and locked workspace tests. A live mixed loft family had a child. After eviction and reload both branches rehoused the child with inherited roots intact and matching finance.

## R20 Animated archive scenes

Open the exported history book and choose the miner, departure or return. Pause, scrub and replay scenes. Switch between follow and overview. The book reconstructs dated events schematically. It cannot recover exact movement from an unrecorded past.

Verified with normal funds, strict Clippy and locked workspace tests. Funded 3,650-day archive and chronology tests passed. Headless Chrome exercised the three scenes and controls. Real-time WebM export of 111 pages produced 211 distinct decoded frames.

## R21 Resident council offices

P > Households > Advisors lists skilled candidates from the selected home or workplace. City list widens the search. Appoint or replace working adults in agriculture, markets, workshops, health and education. Each officer reports local staffing, site gaps and change since appointment. These are unpaid advisory seats with no power to spend or change policy. Loss of a home vacates the office. Rehoused candidates keep their training.

Verified with normal funds, strict Clippy and locked workspace tests. Funded schooling, eligibility, multiple-seat prevention, treasury isolation, save and dismissal tests passed.

## R22 River Lark reservoir and navigation

P > Peoples > Neighbors manages River Lark storage for 160 crowns. Balance snowmelt, rain and drought against irrigation at Haven. Keep flow at five for cargo above four crates. Slow filling or release water to move a stranded ship. Short irrigation can cost Haven residents. The model covers one watershed.

Verified with normal funds, strict Clippy and locked workspace tests. Tested full and gradual filling, a held manifest across reload, resumed navigation after release and rejection of invalid stored volumes.

## R23 Parallel road network rebuilds

When pedestrian and freight routes differ, cities with at least 2,048 lots can rebuild both networks concurrently. Each reads the same map and publishes its result after both walks finish. The city falls back to serial routing if the operating system cannot create the worker.

Verified with normal funds, strict Clippy and locked workspace tests. Compared serial and parallel route maps and serialized state after four changes to stairs and freight lifts. This check covers the two network walks only.

## R24 Protect saves during Windows file contention

Saving stops if an existing primary cannot be read for backup. Close the application holding the slot and retry. A readable corrupt primary can still be replaced while retaining a good backup.

Verified with normal funds, strict Clippy and locked workspace tests. Held real Windows locks separately on the primary and backup and checked exact save bytes, staging cleanup and retry. Disk-full tests still use injected errors.

## R25 Alder Vale Windows candidate 0.2.0-rc.2

Extract the local ZIP and start Play.cmd. Start fresh with FO-LANDF in Meadow-v15. Review docs/observer/Road-to-1.md and items Roadmap section 16 for R14 through R25. The release remains on hold. Regional simulation covers a moving chart and one watershed. Three animated archive events are reconstructions. Counselors give advice only.

Verified with normal funds, strict Clippy and locked workspace tests. 269 tests passed. See target/reviews/20261221-054849-610.zip and target/packages/20261221-055057-230/candidate.json. SHA256 verified. All 189 extracted captures matched byte for byte. The offscreen 11,699-resident trial matched headless play with p95 frames of 35.1 ms at 1x and 39.2 ms at 12x. See target/beta/20261221-054548-942 for four ten-year campaigns, 160 quarterly replays, zero missed meals and no arrears. Final label and capture adjustments passed full source verification.

## R26 First settlement and landscape

Start Play.cmd on 0.2.0-rc.3 with a fresh 124 by 124 valley. Follow 23 gold prompts or skip with Esc. Zoning leaves the river open between bridges. Clear waterfront homes and shops can gain scenic piers and boats. Hills keep their grade beneath roads, walkers and stepped lots. Dwarf and elf households develop the mine and canopy automatically. Select a starred level to visit or pause growth under Land. Manual tools remain available.

Verified with normal funds, strict Clippy and locked workspace tests. 274 tests passed. See target/reviews/20261221-061353-927.zip and target/packages/20261221-061536-238/candidate.json. SHA256 verified and all 194 extracted captures matched byte for byte. The 11,376-resident replay passed with p95 frames of 30.8 ms at 1x and 41.9 ms at 12x. See target/beta/20261221-061122-251 for four funded three-year campaigns, 48 quarterly replays, zero missed meals and no arrears.

## R27 Funded tutorial and family neighborhood playtest

The original strip attracted no dwarves and the clinic was partly blocked at 1024 by 768. The revised 26-step route includes an extra frontage tile, responsive framing and guided Mine, Canopy and Surface visits. Family projects can use planted trees, respect reserved street sites and report interrupted access under Land. Stars remain for repairs until a site is cleared.

Verified with normal funds, strict Clippy and locked workspace tests. 278 tests passed. Mouse hit tests at 1280 by 720, 3840 by 2054 and 1024 by 768 reached 38 residents with 19,662 crowns. Both occupied levels had passenger and freight access. After save and reload, 30 more days passed without missed meals or arrears. Focus loss, skip, low funds, protected trees, outages and demolition were tested. See target/reviews/20261221-062552-366.zip and target/packages/20261221-062706-827/candidate.json. All 201 extracted captures matched byte for byte. SHA256 and the 11,376-resident replay passed.

## R28 Teach Free Build drags with visible controls

First settlement keeps the normal toolbar, prices and icons visible. Only the outlined gameplay action and Skip are enabled. Roads and zones use the Free Build mouse handler, brush preview and actual endpoints. Hold the left button, drag and release inside the outline. Partial drags leave unfinished tiles marked. Overlap painted cells to finish a gap. A click or Enter cannot paint a road or zone. The clinic and inspection use a single target square.

Verified with normal funds, strict Clippy and locked workspace tests. 279 tests passed, including short, reversed, overlapping, interrupted and out-of-bounds strokes and the funded 30-day continuation at three window sizes. See target/reviews/20261221-063312-883.zip and vale_farm_drag.png for step 8. The extracted package matched all 202 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-063432-394/candidate.json.

## R29 Carved halls and living canopy galleries

Mine homes have recessed arches, glowing windows and basalt chambers. Rock galleries follow the excavated edges. Canopy homes wrap lit galleries around living trees with plank walks to the landing. First settlement and Free Build share the landing view. Refresh the mine as projects grow and show survey marks during construction. Existing simulation rules and costs remain in effect.

Verified with normal funds, strict Clippy and locked workspace tests. 281 tests passed including parcel bounds, landing visibility and funded 30-day continuation. See target/reviews/20261221-065809-617.zip and vale_digs.png and vale_grove.png. The extracted package matched all 202 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-065925-160/candidate.json.

## R30 Visit tree homes and mine entrances from the street

Surface shows the real elven homes, walks and residents above the street. With Inspect active, scroll over a tree home or click it to rise to the gallery. Pan and orbit there or scroll out to descend. Canopy remains available for editing. Click a mine entrance to visit its underground landing. Each lift adds a copper wheel.

Verified with normal funds, strict Clippy and locked workspace tests. 282 tests passed including funded graduation, treetop zoom from a raised camera, descent and direct mine entry with unchanged city state. See target/reviews/20261221-071623-914.zip and vale_skyline.png, vale_treetop.png and vale_headframe.png. The extracted package matched all 205 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-071743-224/candidate.json.

## R31 Pulse lesson targets, narrate steps and score the town

Tutorial controls and remaining tiles pulse while paused. Backtick toggles steady outlines. F11 cycles audio levels and F12 toggles Windows tutorial narration. An original instrumental loop accompanies forest, town and mine ambience. Selection and placement have distinct sounds. Covered knees stay inside gowns with tucked boots and a shorter lift.

Verified with normal funds, strict Clippy and locked workspace tests. 286 automated tests passed including funded graduation, steady and pulsing hit targets, audio transitions and gown clearance across 128 phases. The separate muted Windows device test passed. See target/reviews/20261221-091005-924.zip. The extracted package matched 207 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-091122-873/candidate.json.

## R32 Bundle neural tutorial narration and remove ambient hiss

Ship 27 offline English tutorial clips rendered with Kokoro v1.0 af_heart. Use scripts/Render-Voice.py for regeneration. Preserve F12 replay and cancellation. Remove continuous filtered noise from town, forest and mine loops while retaining individual events and the original music.

Verified with normal funds, strict Clippy and locked workspace tests. 287 tests and a separate muted Windows playback check passed. All 27 MP3s decoded. Above 5 kHz ambient energy fell by 46 to 57 dB across the three loops. See target/reviews/20261221-095459-480.zip. The extracted package matched 207 captures and passed SHA256 verification and the 11,376-resident replay. See target/packages/20261221-095614-495/candidate.json.

## R33 Open Alder Vale on Home with local save slots and settings

Home shows a preview village, Continue for the newest verified save, two new game choices and six local slots. Slot one keeps the original save. Confirm replacement and quit. Settings persist display, audio, gameplay and eight shortcut assignments. Cloud saves remain deferred.

Verified with normal funds, strict Clippy and locked workspace tests. 288 tests and the muted device check passed, including a new menu round trip with damaged primary recovery. See target/reviews/20261221-101320-908.zip. The extracted package matched 209 captures, passed SHA256 verification and replayed 11,376 residents. See target/packages/20261221-101451-269/candidate.json.

## R34 Line developed riverbanks with stone retaining walls

Homes and shops now get curved bridge masonry, a paved edge and coping where their private landings clear foliage. Other banks retain the natural treatment. No save format or simulation changes.

Verified with normal funds, strict Clippy and locked workspace tests. 289 tests passed. See target/reviews/20261221-102551-006/vale_quay.png. The verified package matched 210 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-102747-575/candidate.json.

## R35 Give idle residents daytime visits along nearby streets

Stagger neighbor visits between connected homes during daylight and rotate doorstep gatherings. Reserve household shoppers and staff. Use existing trip and save state. The 42-home morning test had 24 of 148 residents walking at 10:30.

Verified with normal funds, strict Clippy and locked workspace tests. 290 tests passed. Compare vale_neighbors_walk and vale_neighbors_later at 4x under target/reviews/20261221-104103-848. The package matched 212 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-104450-793/candidate.json.

## R36 Plant trees across vacant zones and residential gardens

Plant trees by click or drag on open land, vacant zones and finished home gardens. Skip blocked tiles, preserve underlying paint and allow construction after removal. Use varied woodland models and fit garden trees to the raised plot surface.

Verified with normal funds, strict Clippy and locked workspace tests. 291 tests passed. See vale_planting under target/reviews/20261221-105849-148. The package matched 213 captures and passed SHA256 and the 11,376-resident replay. See target/packages/20261221-110058-748/candidate.json.
