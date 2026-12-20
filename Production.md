# Fantasy Observer | Production review

The original GDD, simulation and interface requirements and Art Direction PDF govern production review. A passed implementation check is evidence for a specific behavior. It cannot establish visual equivalence, balance or full game completion. Review the same live city across planning, walking, day, dusk and disruption.

## P1 Graphics and interface

Use the bottom tool belt in Free Build. City opens L streets, C defense, H history and J creator. Select Inspect and click a site for details. The new preview render path adds varied architecture, roads, lighting, river crossings and seasonal foliage colors. The 4K path composites a native interface over a scene capped at 1440p equivalent. See vale_overlook, vale_lane, vale_dusk and vale_plan. The river yields to construction, hills surround the flat placement grid and the art remains stylized. Static captures do not measure interactive FPS or establish full PDF parity.

## P2 Treasury and city management

Open Treasury with F or click the balance. Start with 20,000 crowns or select unlimited funds. Road drags quote the changed cells. Public site costs, taxes, funding, borrowing, bonds, wages, private property accounts, hardship and relief run in Free Build. Click a home or firm with Treasury open to inspect its accounts after midnight. Daily postings include customs. Projections batch up to 30 days after day 120. See finance-check.json and vale_finance.png. P2 used Meadow-v10. Start fresh in Meadow-v11 for P5. Pricing and fiscal policy are initial tuning.

## P3 Specialized buildings and services

Civic > More services opens thirteen individually sited facilities with construction costs and upkeep. Placement reserves only the footprint on open or unclaimed land. An adjacent road enables autonomous construction and hiring. Inspect a facility for served demand, local access and staffing. The services trial disconnects and restores a library and checks reserve food conservation separately. The automated report passed. Opening a screenshot during compression locked the PNG, so the ZIP was repacked from the completed review directory and checked separately.

## P4 Goals and civilization progression

Open Goals with O. Optional petitions offer advice and rewards. Direct study, fund discoveries and sponsor the Great Forge. Honors tracks happiness, prestige and dated achievements. Rankings compares district coverage and lets you record one local score for future cities. The replay completed a petition on day 5 and finished the wonder in historical projection. See vale_ambitions.png and ambitions-check.json.

## P5 Households and civic life

Open Council with P and click a home after the first week. Change charter, vote, offer training, toggle mutual aid or regulate migration. Workers can change jobs, strike or move from Haven. Opt-in disputes affect trade and migration. Skills and friendships belong to households. Historical projection holds street movement and jobs fixed and batches household reviews annually after day 120. See society-check.json and vale_society.png. Start fresh with FO-LANDB and Meadow-v11.

## Acceptance checks against the original design

Use the sibling [Art Direction PDF](../fantasysim-items/2026/Requirements/Fantasy_City_Builder_Art_Direction_v0.1.pdf) and [GDD](../fantasysim-items/2026/Requirements/Fantasy_City_Builder_GDD_v0.2.md). Compare the following evidence in the latest review directory before expanding the feature list.

| Area | Check in Alder Vale | Still open |
| --- | --- | --- |
| Art and interface | Compare vale_overlook, vale_plan, vale_lane and vale_dusk with pages 3, 4, 7, 10, 12 and 13. Orbit from a settlement view down to a street. | Material and character detail, terrain depth and illustration quality still differ from the PDF. Measure frame times while moving the camera at native 4K. |
| Finance | Start without unlimited funds. Compare the balance before and after a road drag, a bond issue and a tax change. Inspect a household and its employer after midnight. | The fiscal controls cover a subset of GV04.3. Private bank lending, business ownership transfers and full bankruptcy recovery need further work. |
| Institutions | Place a library over painted zoning. Supply a road and workers, then sever the road. Compare staff and service reach. | Review the thirteen facilities for distinct silhouettes, scale, useful coverage and operating costs in larger towns. |
| Goals | Open a petition, maintain its condition, inspect the reward and compare a second city with the recorded score. | GV02.2 has a wider vision. This build has three fields of study, one wonder and one local score comparison. |
| Society | Run two live weeks with a connected, employed neighborhood. Check Council for applicants, work changes and friends. Try closing the border before a move. | Household relationships and regional trade friction cover part of the wider design. Large populations, individual social histories and multi-state diplomacy need further work. |

## P6 Illustrated streets and native rendering

Compare vale_overlook, vale_plan, vale_lane, vale_evening and vale_dusk. The channel is recessed, the build plane stays level and new landmarks include arched crossings, trees, dormers and shutters. Residents, carts, icons, stone paving, clay courses, sky shading and lamp spill have richer detail. Set OBSERVER_NATIVE=1 before launching to bypass scene scaling. Native orbit rendered 64 measured frames at 3840 x 2160 on RTX 4090 with median 1.04 ms and p95 2.49 ms. This synchronized offscreen test excludes presentation, input, and simulation time. Live performance and comparison to the illustrated PDF remain human checks.

## P7 Banking and financial recovery

Open F > Bank & property and select a home or firm. Switch lenders, take out or settle credit, buy a private firm or sell to a household. Watch the flow of profits and losses. The 30-day forecast extrapolates current net income less arrears. Restructure at 1500 unpaid crowns, request aid and restore credit. See banking-check.json and vale_banking.png.

## P8 Civic landmarks and service coverage

See vale_landmarks.png for the full set of staffed civic sites. A separate 1,252-resident trial measures each specialty against eligible demand and available staffing. Operating costs fell from 55 to 42 crowns per day when funding fell to 75 percent. The library lost service after road removal and recovered when reconnected. See services-check.json.

## P9 Studies wonders and city records

O > Further study adds six fields. Pledges can run concurrently and grant titles. A temple hosts the Hanging Gardens, a guild the Hall of Guilds and an academy the Moon Observatory. Studies and wonders change service capacity and record honors in history. Compare the last twelve manually saved snapshots in City records across local cities. See vale_legacy.png and legacy-check.json.
