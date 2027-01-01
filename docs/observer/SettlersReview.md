# First settlers through K | Build review

This is the first playable pass through [phases 53–94](Settlers.md). Each entry below identifies a tested change. The roadmap also describes broader acceptance criteria that remain open.

## Play the build

Open New Game → Founding expedition. Choose an origin, ancestry or Mixed, landscape and site. Select Set out and inspect the camp while paused. Resume to see who gathers, who stays behind and what is consumed. Compare the same site with refugees and homesteaders. Free play still starts empty.

For a quicker review use the eight starting points on the expedition screen.

- First Winter starts after 270 simulated days. Inspect stocks before advancing.
- Night Watch lets you follow a guard. Check the resident and their shift.
- The Storehouse, Harvest and Foaling and Workshop Row let you inspect goods, animals and production at their respective sites.
- The Coach Yard shows the regional coach route. Compare the assigned driver with the household receiving pay.
- Two Foundings starts with a family on the way east. Resume and compare both maps after arrival. To try your own expedition, select an unsettled site on the regional map from a camp with a spare family or a developed settlement with volunteers and supplies. Check what leaves the source before saving and reloading.
- Founders’ Day shows housed families and their journal history. The full festival is still pending.

## Verification

The locked workspace run passed 903 tests with 41 ignored. The separate founding_matrix run passed two additional tests. At seed 46 and tile (38, 48), all 40 independent origin and ancestry combinations reached spring with a midyear camp serialization check. The test permits documented hardship outcomes. Eight sponsored starts also retained population and ancestry through a regional reload. The eight visit states passed save round trips. Formatting and workspace Clippy with warnings denied passed.

The optimized fantasy-observer.exe in target/release reported matched results with 12,197 people in --metro-check. This checks the benchmark scenario. Interactive visual checks and a full review of building proportions are pending.

## Open acceptance work

| Area | Remaining work |
| --- | --- |
| First settlers | Independent parties start with two families of three. Expand party selection, scouting, rescue after sustained shortages and travel detail beyond hourly field updates. Check other seeds, climates and mixed groups. |
| E | Audit every visible worker and visitor against a unique person, including off-duty routines. Complete pre-housing journals and check staffed services through closure and recovery. |
| F–H | Reconcile remaining legacy yields, growth and trade with physical inputs. Trace every delivery through the street view. Audit each building, upgrade and production chain for usable space, access, resources, staff, shortages and recovery. |
| I | Complete workshop ownership and supply of fleets, stable routines and breakdown recovery. Check seated drivers, reins, vehicle scale and cargo visibility in every camera mode. |
| J | Expand manifest choices, recall and failed journeys. Verify repeat sponsorship in both directions and prolonged shortages on inactive maps. |
| K | Complete the supply-dependent festival, review generational outcomes and validate equipment, interiors and movement for every ancestry and body size. |
| Release | Run manual visits, repeated crossings, multi-city seasonal performance and save-size comparisons. Check normal, failure, recovery and reload paths individually against each roadmap entry. |

## Phase commits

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
