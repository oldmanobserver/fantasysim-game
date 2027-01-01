# First settlers through K | Build review

This review covers two implementation passes through [phases 53–94](Settlers.md). Each entry below identifies a tested change. The roadmap also describes broader acceptance criteria that remain open.

## Play the build

Open New Game → Founding expedition. Choose an origin, family count, ancestry mix, packing, landscape and site. Select Set out and inspect the camp while paused. Resume to see who gathers, who stays behind and what is consumed. Compare the same site with refugees and homesteaders. Free play still starts empty.

For a quicker review use the eight starting points on the expedition screen.

- First Winter starts after 270 simulated days. Inspect stocks before advancing.
- Night Watch lets you follow a guard. Check the resident and their shift.
- The Storehouse, Harvest and Foaling and Workshop Row let you inspect goods, animals and production at their respective sites.
- The Coach Yard shows the regional coach route. Compare the assigned driver with the household receiving pay.
- Two Foundings starts with a family on the way east. Resume and compare both maps after arrival. To try your own expedition, select an unsettled site on the regional map from a camp with a spare family or a developed settlement with volunteers and supplies. Check what leaves the source before saving and reloading.
- Founders’ Day opens at a staffed tavern. Guests walk over, consume available food and remember the feast. Inspect the pub and check an attending guest’s journal.

## Follow-up verification

The locked workspace run passed 951 tests with 41 ignored. After the final market and capture changes, the preview library passed 357 active tests again. Workspace formatting and strict Clippy passed. The optimized Windows build returned matching results with 12,197 residents in the metro check. The ten starting views were inspected at 1280 × 720. The first review led to a stocked market for The Storehouse, separate food and merchandise counts and lighting that reflects the local hour.

Run `fantasy-observer.exe --visit-check target/visit-check` from the repository using the executable in target/release. The numbered images follow the eight expedition visits in menu order, then Match Day and House Walk. This exercises the menu actions and checks for complete, nonblank PNGs. It does not establish that every animation, camera angle or individual is correct.

## Scope and outstanding acceptance checks

| Area | What still needs review or implementation |
| --- | --- |
| Founding | The family and packing options are presets. Survival tests cover 40 origin and ancestry combinations on one site, eight sponsored starts and 28 mixed pairs on three landscapes for a week. Reaching spring can include hardship. Check more seeds, long winters, rescue and evacuation. |
| E | Extend resident identity checks to every worker, visitor, closure and off-duty routine. Check the same person in street, overhead, follow and indoor views. |
| F–H | Audit opening and civic construction costs, remaining legacy sources and alternative recipes. Complete tenant farming. Local carriers can show generic packages. Inspect each building and upgrade with real stock, shift changes, blocked deliveries and recovery. |
| I | Check vehicle scale, reins and seating in every view. Dedicated handcarts, heavy teams, riding classes, stable walks, parking and longer term depot horse care need more work. |
| J | Sponsored expeditions use timed journeys. Relief wagons use routes. Extend brokers, loan terms and custom manifests. Verify repeated two-way sponsorship and inactive towns through prolonged shortages. |
| K | Test long family histories after migration, inheritance of skills and assets, and trace every match participant through locker rooms, concessions and departure. Verify festival recovery after failed harvests. |
| Release | Compare seasonal frame times, memory, save size and household recovery across multiple linked cities. A focused phase test alone cannot establish every acceptance condition in the roadmap. |

## Follow-up changes by phase

| Phase | Commits | Work tested |
| --- | --- | --- |
| 53 | `99c4781` | Reveal survey estimates through accessible scouting and gathering routes |
| 54 | `7c88991` | Configure founding families, exchange rations for seed and inspect the roster |
| 55 | `dca5151` `3e0f2bd` | Unload cargo by weight, water livestock and relieve unfit sentries. Retain last three camp duty changes and their start hours |
| 56 | `b961d15` | Deplete accessible brush for fuel and spend actual logs when splitting |
| 57 | `ddbfb4f` | Build shelter walls from finite local materials and align family sleeping positions |
| 58 | `cb8ac54` | Rescue stranded camps through paid relief at reachable staffed markets |
| 59 | `350fff7` | Make paid barn repairs restore deteriorating storage and save wood at a bench |
| 60 | `b6bd535` `063ab19` | Audit live athletes and cross-border travellers by map and resident. Compare exact walker identities at a fixed camera when hiding the subject |
| 61 | `836133d` | Follow Skyball residents on court and release their spectator seats |
| 62 | `7c49b87` | Protect daytime rest and the return walk after night patrol |
| 63 | `8b4f5c0` | Route event crews to gates and require attendance for available seats |
| 64 | `0419d3a` | Show camp duty history, current staffing and player activities in follow mode |
| 65 | `75278ed` `7c1d11a` | Preserve paid shipments through demolition and audit custody on reload. Allow declared scenario stock to use normal parcel accounts |
| 66 | `1d0a48d` | Restrict timber harvest to windfall before tooling and respect protected land |
| 67 | `e4563f6` `6523e74` | Split sheltered grain from exposed surplus and charge travelling food spoilage. Show food separately from merchandise and open The Storehouse at a stocked market |
| 68 | `2126985` `f3cae3b` `518aea5` | Wear only the working axe and fund seasonal shed maintenance. Constrain harvesting and harvester maintenance to staffed shifts. Consume measured construction material at private handover and preserve moving businesses |
| 69 | `eae82a7` `d0da336` `02381f5` `1e6be78` `df4b6de` | Compare landed costs and require one present hauler per lot. Follow paid local orders to actual collection and delivery by a named resident. Route goods with named carriers and display their load. Record receiving receipts and expose active hauls and recent transactions in parcel inspection. Keep cargo on its carrier after demolition and account for lost consignments |
| 70 | `9e41392` | Use expanded farm acreage and keep planted ground out of livestock deals |
| 71 | `d7d3dba` `f3cae3b` `f51a68b` `2b75831` `60698ec` | Reset stale crops after missed winters and rotate depleted fields. Constrain harvesting and harvester maintenance to staffed shifts. Carry tended field work over night for staggered food collection. Prioritize a first cartload of tended food and retain lift district night reserves. Prioritize rapid cart loading only when one shipment cannot feed the district |
| 72 | `9b70450` | Cut hay for winter, protect barn reserves and constrain births to stalls |
| 73 | `16ca367` | Keep unique animal records across breeding, sale, depot assignment and reload |
| 74 | `74813bf` | Use mixed food reserves and surrender seed only against a shortfall |
| 75 | `c3abbed` | Assign repeat tailoring work to available household members and record commissions |
| 76 | `84397aa` `89f5e57` | Carry material quality through commissions and recycle offcuts into paper and fuel. Supply local spinners from staffed flax gardens and unsown field margins |
| 77 | `a14d6ce` | Allow graduates to mentor and reserve teaching shifts for training |
| 78 | `3250825` `cabed48` | Respect individual floor storage and exclude incoming loads from repeat demand. Allow independent municipal leases on commercial, farm and workshop floors |
| 79 | `d0a0a18` `e82b127` | Protect interrupted firms from liquidation and restrict estate auctions to funded receiving rooms. Extend limited supplier credit to repeat buyers and collect only available cash |
| 80 | `f935686` `09d1a41` | Require a physical coach or wagon, tack and trained draft horse for service. Fund private carriages from household accounts and assign short tool carts and covered relief wagons |
| 81 | `83de44e` `5bfc0ed` | Consume finite feed and rest working teams between assignments. Hold named drivers through post-trip stable work and separate stops from rest breaks |
| 82 | `880ed7e` | Reserve occupied approach lanes and unloading bays during vehicle interpolation |
| 83 | `76eb30d` `cf5c9de` | Account for terrain, light and team rest in road travel and delivery estimates. Resolve street contacts using reachable positions when foot traffic backs up |
| 84 | `42e9195` `27ee178` | Strand broken teams until the home yard can supply repair parts. Send a named repair worker along the actual road and pay on return |
| 85 | `e06b49c` | Track regional team custody in idle yards and on journeys across reloads |
| 86 | `9571090` | Price partial grain shipments against real surplus after local reserves |
| 87 | `2324d21` | Record the receiving lot, price, source and actual arrival of regional grain |
| 88 | `6d3ff54` `0dc95b2` | Choose full or light provisioning, funding and founding family before departure. Transfer equipped sponsor wagons and trained teams intact to the receiving depot |
| 89 | `368129e` `088a8e6` | Recall travellers in real time with remaining cargo and retain founder origins across towns. Deliver paid emergency meals by staffed wagon along roads and surveyed trails |
| 90 | `d5e6a6c` `0153c0b` | Reassign meal preparation when a cook leaves and exclude offsite caregivers. Clear outing flags when bringing the test family home for lunch |
| 91 | `ca4f301` | Spin actual farm fibre and settle clothing purchases from household funds |
| 92 | `722f385` | Buy actual local beds and show household fit, costs and recovery in journals |
| 93 | `e1d3534` `ec981c2` | Give Match Day a residential south frontage for genuine attendance. Route competitors to the grounds before play and reserve them through the final whistle |
| 94 | `1d6e1ff` `b8f555d` `fc4270c` `6e0ff6b` | Hold Founders Day at staffed taverns with walking guests, provisions and lasting memories. Verify the guest journal after loading and resuming. Exercise eight expedition visits, Match Day and House Walk through the release renderer. Capture visits with the town's actual time of day |

## Original pass commits

| Phase | Commit | Change |
| --- | --- | --- |
| 53 | `55c2f10` | Survey seasonal land resources and show estimates on inspected sites |
| 54 | `17fe4b7` | Equip named founding families and reserve their identities and cargo |
| 55 | `b6a5aef` | Assign camp watches, first-night duties and dawn consumption |
| 56 | `52d52df` | Gather finite food and timber along accessible paths with gear and fatigue |
| 57 | `0206569` | Build cabins and gardens, preserve crops and migrate founding households |
| 58 | `a94aa17` | Prepare hay, fuel and dried food for winter and track hardship |
| 59 | `3877190` | Pay founding carpenters in grain for barns and loan draft horses |
| 60 | `e6f789e` | Audit unique camp and town identities and vacant posts in Population |
| 61 | `f77ecbd` | Show map-qualified identities and journeys in resident journals |
| 62 | `7983166` | Route named guards and estate workers with shifts and recovery time |
| 63 | `7bda735` | Distinguish available civic places from nominal capacity using staff attendance access and funding |
| 64 | `f83d57d` | Explain actual tasks blocked travel and household pay in journals and locate watch crews |
| 65 | `17d5c0b` | Account for traceable lots and exclusive reservations |
| 66 | `d782fee` | Harvest renewable patches on staffed parcels and deplete seams |
| 67 | `fbc5864` | Protect parcel stocks by usable floor space and weather |
| 68 | `9936de7` | Wear down tools and build sheds from local timber |
| 69 | `7307143` | Match local stock offers to funded orders and track delivery custody |
| 70 | `614aba6` | Allocate real farm area between growing, housing and grazing |
| 71 | `80bd5bd` | Plant retained seed and measure seasonal harvest and fertility |
| 72 | `930af38` | Move real livestock into cared-for herds with finite feed and births |
| 73 | `2b42943` | Train draft horses and transfer only rested, weaned animals |
| 74 | `a382194` | Dry wild food and share emergency meals with village markets |
| 75 | `f589736` | Pay local households for part-time mending before replacing worn coats |
| 76 | `9731569` | Consume actual inputs for textile, food, furniture and vehicle orders |
| 77 | `ec0df60` | Use working artisans and paid practice materials for complex commissions |
| 78 | `1465526` | Operate separate retail orders per staffed floor with measured storage |
| 79 | `1a442dd` | Settle retail sales and sell idle business assets under real budgets |
| 80 | `b6345ec` | Distinguish regional vehicle capacity, cargo and empty returns |
| 81 | `addd9d7` | Reserve real residents to drive freight passenger and team services |
| 82 | `4c65364` | Queue arriving teams behind occupied loading and parking bays |
| 83 | `078e04b` | Stagger same-lane journeys and report blocked roads or ports |
| 84 | `75bcc1c` | Pay driver households from home treasury on return |
| 85 | `182bc5d` | Inspect actual farm stores and incoming shipments across district switches |
| 86 | `51405b8` | Sell trained horses to staffed farms with handlers space and funds |
| 87 | `e56a65b` | Validate custody of passengers and cargo across region reloads |
| 88 | `d821158` | Sponsor a second map from founding families and trace actual cargo in transit |
| 89 | `6c26ed0` | Fund independent colonies with adult volunteers and actual market supplies |
| 90 | `0c2877e` | Pair available caregivers with children and track the effects of missing care |
| 91 | `cd412cc` | Track fitted coats by wearer, repairs, inheritance and winter comfort |
| 92 | `006e498` | Track bereavement recovery and compare care and crowding in House Walk |
| 93 | `59f0a4a` | Require staffed concessions and actual local Skyball squads before play |
| 94 | `1fb0675` | Preserve family founding history across moves and reloads |
