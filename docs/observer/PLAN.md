# Fantasy Observer | Desktop development plan

See [Proportions and neighbouring towns](Regions.md) for milestones A through D, phases 26–52. Continue with [From first settlers to a living region](Settlers.md) for phases 53–94, including milestones E through K.

Read the current block in [TASKS.md](TASKS.md) for the active review and [START-HERE.md](../../START-HERE.md) for session prompts. This replaces the Phase 0 launch brief. Work on the existing custom Rust and wgpu Observer Engine. Windows desktop is the primary target.

## Management screen layout

Use the [desktop UI design standard](../../../fantasysim-items/2026/Requirements/Fantasy_City_Builder_User_Interface_Design_v0.1.md#management-layout) when adding or revising management screens. Follow Royal Treasury and [Lantern Street](../../Lantern-Street.md). Navigate on the left, choose changes in the middle, and explain current conditions and review changes on the right. Keep global status above and the familiar toolbar below. Open the middle for map selection when needed. Browsing must never arm an edit.

## Finding properties | January 1

Buildings beside People is the main directory for the current town. Keep the Atlas for property ledgers and regional reporting and Neighborhood life for sports and events. Evaluate lookup speed, map legibility and inspection in a mature town during independent play.

## Player experience | December 30

Follow [FO-A through FO-I](FO-review.md) and the [independent observation sheet](../../Playtest.md). The priorities are city building, visible fantasy identity and observation. Keep public release on hold pending independent play, clean-machine evaluation and a decision on the unmanaged shortage gate. Use specific observed failures to select fixes before expanding simulation depth.

## Housing relief | December 30

Implemented temporary hosting, leased camp expansion, weekly private and Hearth gifts, emergency migration and market competition. Keep support limited by local capacity and budgets. The extra shelter and charity rules cover disaster displacement. Private rents remain optional. See Alder-Vale.md for eligibility and Civilization.md for comparative trials.

## Integration | December 30

See [Integration trials](Civilization.md#integration-trials). Next address shelter overflow in years two and six. Compare short-term hosting, extra paid beds and earlier exceptions to the vacancy check for unsheltered families. Track exposure, camp costs and work after day 30 across additional seeds. Keep tight budgets and tests for jobless destinations.

## Refuge | December 30

See [Refuge trials](Civilization.md#refuge-trials). Next compare destination vacancies and available jobs before displaced households depart. Track housing, repeated moves and employment for 90 days after arrival. Separate the effects of grain storage and levees across additional seeds, including an unfunded response.

## Disasters | December 30

See [disaster recovery trials](Civilization.md#disaster-recovery-trials). Next follow displaced families from their original address to stable housing and employment. Compare rebuilding in place with migration, check for repeated moves and track new arrivals at reconstructed homes. Investigate the high low-employment exposure across several seeds and response policies before increasing risk.

## Opportunity | December 30

See the [25-year comparisons](Civilization.md#opportunity-trials). Next compare exposed and protected districts across several seeds with identical economic settings. Track missed work, food access, emergency bills and recovery by household. Investigate rising business balances after year 21 alongside extended unemployment before raising operating costs again.

## Mobility | December 30

See the [25-year comparisons](Civilization.md#mobility-trials). Next test unequal starting districts, limited job access and changes in fortunes across several seeds. Investigate high firm balances and the difference between cash poverty and physical food shortages. Keep the isolated street recovery test and the first lease test in the review.

## Generations | December 30

Read the [ordinary and stress results](Civilization.md#generations-trials). Next test housing supply at maturity and count reasons for delayed first leases. Include lower household reserves and several seeds. Keep job loss and meal shortfalls visible alongside formal hardship. Monitor Windows stability across repeated runs.

## Local livelihoods | December 30

Read the [employment and production trials](Civilization.md#local-livelihoods-trials). Recheck the Windows trial failure under matched build conditions. Trace late-life household turnover and investigate retained business profits, especially differences across road networks and towns. Repeat with poorer starts and more seeds.

## Household prosperity | December 30

Read the [paired trials](Civilization.md#household-prosperity-trials) and the player guide. Next investigate employment dips during growth, local supply for furnishings and services, and population decline after the peak. Compare lower discretionary charges and poorer starts across seeds before tuning recruitment.

## Fiscal recovery | December 30

Read the [fiscal recovery trials](Civilization.md#fiscal-recovery-trials). Check local orders, four-week balances, scouting and reciprocal alliance priority with the service_orders, planning, muster and alliance filters. Next investigate food distribution and long-term savings across seeds, including towns that qualify for mutual aid.

## Regional strategy | December 30

Review the [matched twenty-year trials](Civilization.md#regional-strategy-follow-up--december-30-2026) and [player controls](../../Alder-Vale.md#regional-alliances). Next trace employment and the long-run drain on treasuries. Review victory risk and alliance duration across seeds. Use the muster, crisis_aid, supply and alliance filters and inspect connected_allies in settings_offscreen.

## Six-city endurance | December 30

Read the [trial results and reproduction steps](Civilization.md). The corrected 20-year run passed every annual checkpoint. Investigate repeated campaign losses and treasury concentration, then profile larger settlements using the weekly development setting. Keep the full-clock trial opt-in.

## Regional alliances | December 30

Read [Regional alliances](../../Alder-Vale.md#regional-alliances). connected/alliance.rs handles directional shipment memory, lingering resentment, expiry votes and weekly multilateral relationships. Daily border reviews decide renewal before mobilization. Weekly regional decisions follow local elections and exclusive pact matching. Verify with the alliance and muster filters and inspect connected_allies.png. Compare council forecasts with the actual vote if leadership changes near expiry.

## Peace accords | December 30

See [Peace accords](../../Alder-Vale.md#peace-accords). connected/peace.rs owns daily pressure, negotiations, four weekly transfers and relief. The corridor stores the agreement in map ID order. The Atlas samples the most weary front weekly. Site disruption in connected/land.rs only affects undeveloped outposts. Run the muster filter and review connected_peace.png. Compare both maps after a treaty and check how the recovery window affects the next election. Human review of the 45% threshold and duration remains open.

## Field campaigns | December 30

See [Field campaigns](../../Alder-Vale.md#field-campaigns). Connected logistics advances columns each tick before the daily border review. One pass slot per endpoint reserves returning as well as outbound troops. A company needs a traversable market approach and supplies before departure. Injury and recovery both resynchronize the workforce for save validation. Run muster tests and inspect connected_muster.png. Human review should compare week-two levy strength, interrupted routes and repeated clashes against a peaceful trade control.

## Frontier defense | December 30

Read [Frontier defense](../../Alder-Vale.md#frontier-defense). Local weekly recruitment lives in wilds/militia.rs. The daily connected review in connected/border.rs allocates the remaining volunteers by risk, settles claims and advances campaigns before dispatch. Each pass shares a single security record across directions. Defense offers and commercial alliances have separate consent. Test with the muster filter and review connected_muster.png. Human review should compare switching sides, interrupted campaigns and scarce troops across several passes.

## Regional security | December 30

Read [Route security](../../Alder-Vale.md#route-security). The connected book owns one camp per trading pair and one shared insurance balance. Both dispatch paths decide cover after reserving cargo. Trade settlement resolves a raid on successful progress to tick 360. Remaining goods count against inbound capacity and the original payment is still due to the seller. Closure and storage checks run before progress.

Run `cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib security` for theft, peaceful and sanctioned towns, two-way claims, insurance, guard contracts and patrols. The two-way fixture crosses 30 grain and 30 tools in opposite directions. Ten premium crowns are available to both claims together. It verifies both surviving quantities, combined treasury value and the saved camp after switching towns. Inspect connected_security in settings_offscreen. The capture shows five grain stolen and five crowns reimbursed.

The current design models camps between maps. No settlement tile is occupied. Test whether the first processed load exhausting the pool leaves later claims too exposed and compare alternative allocation methods before changing policy. Faction targeting and prices await player review.

## Road wardens | December 30

See [bounty board and caravan guards](../../Alder-Vale.md#bounty-board-and-caravan-guards). Run `cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib warden -- --nocapture`. The seed 46 village reaches seven natural sites in the repeat-work fixture. Over 120 peaceful days, a switch to threats, a blocked return and 60 further days, the two copies converge with ten surveys and nine hunts. No extra site is consumed. The two-map freight check exercises advance payment, one rider reservation, a severed road, visiting hires, return cargo and early release from an unguarded delay.

The town clock governs local wages and seven-day coverage. The realm clock governs travel between towns. Review competing demand from multiple trading partners and watch for local spending crowding out construction or new commissions.

## Guild commissions and rescue policies | December 30

Read [Careers and cave rescues](../../Alder-Vale.md#careers-and-cave-rescues). Validate a partial armory unlock and reload, blocked stretcher, gear debit, den arrival and live map. The existing mine breach remains separate.

Run the extended comparison with `cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib year_of_contracts -- --ignored --nocapture`. Each trial starts with the same village layout and Guild, advances 365 periods of 720 ticks and reloads every 30 periods. Grants alone use seeds 46, 47, 48 and 97. Dues alone use 97. Repeat each with threats off and on.

| Policy | Trials | Contracts completed / posted | Rescues / injuries | Final guild balance per trial |
| --- | ---: | ---: | ---: | ---: |
| Grants, peaceful | 4 | 28 / 28 | 0 / 0 | 148 |
| Grants, hostile | 4 | 20 / 28 | 12 / 12 | 140 |
| Dues, peaceful | 1 | 6 / 6 | 0 / 0 | 3 |
| Dues, hostile | 1 | 4 / 6 | 3 / 3 | 3 |

Across ten trials the Guild policy produced 26 relic commissions, 22 patrols and 20 courier escorts. It completed 58 of 68 jobs and recalled ten after evacuation. The earlier relic-only comparison completed 62 of 62. Job mix and funding changed, so the difference cannot be attributed to danger alone.

These small settlements have a single funding association. Across the four grant seeds the outcomes repeated. The separate rival_sponsors test develops homes, commerce, industry and farms beside a Guild and Forge. It confirms both sponsors win work over 120 days and catches a changed sponsor. Counts describe recovery and completion. Fatal encounters are outside the frontier model.

## Frontier contracts | December 30

See [guild expeditions](../../Alder-Vale.md#guild-expeditions). Weekly association review can spend earmarked merchant or artisan funds once per site. Search, retreat, injury and payday belong to street ticks. Volunteers are itinerants and their purses track external bounty payments. Keep the existing mine expedition separate. Check wilderness replay after injury and inspect the vale_guild graphics capture. Player review should compare peaceful and hostile calendars and obstruction of the only open contract.

## Civic associations | December 30

See [funding and festivals](../../Alder-Vale.md#civic-associations-and-festivals). Live local midnights read attendance after the culture and temple reviews. The association funds are earmarked outside accounts. Dues and grants transfer money out of local accounts. Charity returns two crowns. Service construction charges only the town share. Festival and sponsorship costs consume the earmarked balance directly. Existing service validation and undo cover the whole placement.

Run the associations unit tests, community_and_frontier_controls and settings_offscreen. Review vale_associations.png. Future balance checks should compare grant concentration and project affordability across mixed populations, sustained hardship and longer institutional histories.

## Town government | December 30

See the [design audit](Road-to-1.md) and [player guide](../../Alder-Vale.md#elect-a-council-and-negotiate-aid). Member.government owns the optional 28-day mandate, ballot totals, partner ID, duration and last twelve decisions. The Atlas displays eight. A meeting uses world days divisible by seven after crisis aid and before supply delegation. Local grants transfer cash within a city. Reciprocal offers use an immutable snapshot. Settlement posts opposite outside balances. Manual towns stay outside both mechanisms.

Run the government and diplomacy unit tests, commerce_journey and settings_offscreen. Compare the three-town election after an active-map switch and inspect connected_government.png. Remaining risks include persistent exclusion of higher map IDs, frequent mandate ties and repeated grants to enterprises without a recovery path. Use connected_cabinet.png to inspect a 28-day alliance. Named governors use a stable passport. The weekly participation survey informs confidence votes and diplomatic affinity. New delegated purchases observe sanctions and alliance asking prices. Test succession_keeps_identity, local_institutions_compete, treaty_breach_and_reconciliation and alliance_prices_and_sanctions. More general treaty clauses and individual campaign choices remain open.

## Business districts | December 30

Keep business history in the enterprise book at the plot root. Track wear from zero to six, the highest built stage and whether a local cooperative has taken over. Compute the district discount from a snapshot before the daily review so an earlier investment cannot trigger another discount that day. Search same-layer roots within six Manhattan steps and require a shared road component. Prices and accounting remain in crowns.

Three failed payroll reviews can close a business. A conventional trade restart can still occur after seven days. A qualifying private site can convert once after fourteen idle days with crew hiring enabled. Credit the existing account through the outside ledger and retain all obligations. No new zoning, authored content or map migration is required. Test the same street with the four vale_trades captures and check the Enterprises panel.

## Neighborhood evolution | December 30

Run maintenance at live midnight before pricing and development decisions. An unpaid rent, delinquent mortgage or disconnected address adds a point of wear, capped at six. Each point reduces the home quote by 15 crowns and the local rating by one. Occupied properties must clear wear before improving. Owner and investor repairs settle through outside accounts. Outside landlords maintain their own units. Store nonzero wear and cumulative repairs and refits in the housing ledger.

Use the existing seven-day turnover clock and family queue. Evicted units under development are boarded for four days and scaffolded for the final three. Preserve the plot and terrace and keep the address unoccupied until normal construction resumes. Demand can fund a grade-one replacement through the outside developer. Demolition clears site records. Surface presentation reads grade, wear and turnover from the simulation. Street finishing leaves road classifications and freight rules unchanged.

The offscreen review includes matching views of a village at days 2 and 330 and separate controlled cases for wear, vacancy and refitting. The hardship fixture redistributes household savings on a jobless street.

## Property development | December 30

Development is a separate opt-in within private housing. Settle owner loans before collecting rents, without also charging rent on sale day. Outside lenders fund the principal. Round deposits, fees and installments up to whole crowns. A voluntary offer covers 90% of the current quote and must cover outstanding principal plus financed fees. Forced sales after seven short installments are non-recourse. Preserve occupants, apply a 30-settlement repurchase delay and count resales separately from evictions.

Track one rental address per debt-free owner. Pair owners in descending cash order with available current rentals in ascending price order, up to 240 daily rents. Credit local landlords after all household decisions. Subsidies go toward the same payment. A tenant buyout pays the landlord the full quote, and a unit entering turnover sells back at 90%. Municipal leases exclude local deeds. Equity includes the primary home less remaining debt plus rental value. Ceasing development does not cancel debt, rental income or existing upgrades.

Rate each 10 by 10 block by floor and connected road district. Begin at 50, add 8 per staffed shop, 10 per school or clinic and 3 per improvement, subtract 6 per staffed industry, 5 per crowded home and 4 per delinquent address. Clamp to 0 through 100. Reassess before midnight settlement. Add twice the difference from 50 and 60 per grade to the home quote. Monthly upgrade eligibility is staggered by address. Require at least 50 or a crowded home. Retain grades through resale and clear them on demolition.

Run the ignored property_year trial with release tests to check three towns over 360 days. Check cash and goods each day and rotate through serialized saves monthly.

## Housing markets | December 30

Use an optional Finance housing ledger per city. Settle at live midnight after ordinary finance and before the wealth snapshot. Municipal leases and private tenure exclude each other. Private rent is one crown plus one per 30 appeal points, one for town housing pressure and the basket premium over four crowns, capped at eight. Pay outside landlords and builders through the existing outside balance. Sort subsidy requests by cash per head and address. Require no arrears and protect debt plus 500 crowns.

At purchase retain 30 crowns per resident plus 14 daily rents. The household owns the current unit until it is removed. The assessed value plus 30 rents sets both the purchase quote and the subsequent equity estimate. Social class uses liquid cash plus home equity. Cash poverty and Gini exclude home equity. Enable property development separately for financing and resale.

After seven missed settlements put the unit into turnover at construction stage five for 5040 ticks. Use normal displacement, travel and rehousing so displaced residents cannot simultaneously work in town. Ground leases keep their original waiver rules. Allow volunteer migration from an active housing market without requiring dynamic crises. Compare basket plus mean rent across quoted markets, four opportunity points per crown, and prioritize missed payments alongside persistent poverty.

Run housing_market tests in release with ignored trials included for the three-town year and the controlled jobless street comparison.

## Dynamic events, inequality and migration | December 30

New crisis activations start in dynamic mode. A missing events record preserves scheduled mode. Switching modes resets event timing only. Daily rolls use map identity, seed and calendar day, so loading a checkpoint does not reroll exposure. While stable and outside the 21-day recovery buffer, adverse weather has a 6.5% daily failure risk unless seasonal cover is funded. The independent range of the same roll reserved for weak orders is 0.7%, rising to 4% when homes miss payments. Weather takes priority over industrial shortages. Use the existing price, delivery, employment and recovery rules.

Count one blocked shift when at least half the active workshops requesting materials cannot source local or imported inputs. At 15 such shifts a day for three consecutive days, a persistent shortage can trigger one orders slump. A day below threshold clears the latch and advances an ongoing shortage slump into recovery. The limits allow for 30 shifts per live day.

Midnight snapshots supply equally weighted household cash per head, integer Gini on a 0 to 100 scale and the percentage below eight crowns per head. Dynamic relief uses the larger of missed household payments and chronic poor home count, plus missed meals and closures. Prioritize longer hardship before wages, cash and address.

Dynamic origins require a five-point opportunity gain for weekly volunteers. Double the gain in lodging comparisons and add three points per poor day up to seven days to the individual's willingness to move. Existing protections for workers, families and displaced groups remain. The dynamic_year release test checks daily conservation and twelve serialized map switches over 360 live days.

## Economic crises and recovery | December 30

Each connected town may enable a deterministic 180-day cycle under Markets. Save its phase, per-site extraction balances and recovery timers, lowest populated daily prosperity, grant totals and mutual aid choice. Older saves start with no cycle. Stagger the first failure by map ID. Crop shocks affect production and grain pricing. Respect seller price floors and existing cart terms. A separate slump reduces external orders for shops and manufacturers. Track private firms through three losing reviews and reopen temporarily closed sites in recovery, subject to normal insolvency rules.

On each shared day, settle carts before matching emergency grants and reviewing delegated purchases. Rank recipients by household hardship, missed meals and closures during shocks, recovery or resource exhaustion. Rank healthy donors by uncommitted cash after debt and reserves. Both must participate, have households, use normal funds and keep customs open. Pair each town at most once. Move up to 12 crowns per need unit, capped at 60 per day and available surplus. Distribute up to half by ascending household wages, cash and address, at most six per home. Keep local outside accounts balanced and do not create inventory.

The release test crisis_year runs three delegated villages for 360 days, rotating the active town through serialized checkpoints every 30 days. Check daily funding, goods conservation and balanced transfers. The controlled crisis_aid fixture tests a qualifying transfer independently of the long run.

## Regional supply resilience | December 30

[Player guide](../../Alder-Vale.md#protect-reserves-and-negotiate-supplies). Each realm member stores a supply policy and the first issue from its last daily review. Defaults preserve manual trade. Reserves protects normal exports, while Delegate adds one-trip purchasing and selling between consenting towns. Existing agreements run first. After daily production and scheduled dispatch, rotate buyer order and review grain, tools, coats, stone, ore, resin and wares. A buyer can open one new shipment per good per review. Skip any existing player line for that direction and cargo, including paused orders. Skip conflicting reverse shipments and active reverse contracts.

Sellers keep the larger of their own coverage target and the export reserve. The ask is 2, 3 or 5 crowns depending on whether the available surplus covers three, two or fewer lots. Buyers bid up to 7 with no stock, 5 when at least half their target is missing and 4 otherwise. Where both towns have Markets on, the normal dispatch quote must also fit the bid. Rank acceptable offers by price, quantity and map ID. Use the normal cart settlement path and lock terms at pickup. Do not renew automatically. Each deal is capped at 40 units, and all delegated purchases combined are capped at 200 crowns per town per day after financial reserves. A cart can resume only on its original route. Held cargo occupies capacity and remains paid, but delegates count only moving loads toward shortfalls. A replacement has its own cost. Both consignments may arrive.

### Closure and recovery checks

Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib supply_` for reserve, consent, price selection, budget floor, pause, handoff and interrupted-cart checks. Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib supply_year -- --ignored --nocapture` for two workshop towns supplying an agricultural partner with Markets and Crews. The trial serializes and changes the active town every 30 days.

| Period | Tool units dispatched to Agriculture |
| --- | ---: |
| First 30 days | 38 |
| Next 60 days with one supplier closed | 61 |
| Final 270 days after reopening | 269 |

No new shipment used the closed supplier during the interruption. The trial checks each day's negotiated spending and monthly finance, grain and textile balances. It measures dispatched quantities. It does not guarantee that every local need was met. A separate in-transit test checks delivery from the alternative supplier and later completion of the original paid shipment.

## Adaptive commerce | December 30

See the [trade controls and cargo guide](../../Alder-Vale.md#manage-stock-and-ship-more-goods). The new agreement key records cargo by name and accepts the earlier boolean tools field. Fixed quantities remain the default. Each direction has independent buyer and seller settings. A loaded cart retains its quantity, payment and settlement rule during edits. Goods share the 100-unit outbound carrier limit. Due fixed orders keep priority over adaptive requests, then relative shortfall determines priority for simultaneous auto requests. Inbound reservations are separate for each destination and cargo.

Tool planning uses the previous seven days of actual farm use rounded up, with staffed farm demand as a floor. The receiving target covers the review period plus transit. Sellers protect two days or their manual reserve, whichever is larger. A town participating locally in Auto tools caps production at a week of demand or its largest active reserve, plus one affordable shipment per valid export agreement and a ten-unit batch allowance. Inbound tools reduce free space. Existing surplus runs down through use or sales.

Stone, ore and resin feed workshops of the corresponding craft. Wares are merchandise from makers or shops. Coats come from retail stock. Only stock in the trade market's freight district can leave. Each new cargo has a 96-unit receiving bin per trade market. Imports enter local production at the usual material or clothing review. The textile balance includes dispatched coats and coats released from the bin to shops. Local market demolition removes the bins along with local stock. Auto coats estimates one order per household every fourteen days. Auto industrial orders estimate up to 30 processing cycles per matching site per day, capped at 96. These are capacity estimates. Only the tool production system uses a rolling consumption history.

### Verification

Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib connected::trade` for settlement, inventory and reload checks. Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib industry_decade -- --ignored --nocapture` for ten simulated years with a monthly reload and town switch. The previous trial used fixed tool orders. The new trial enables Auto tools on both sides and leaves the grain terms unchanged.

| Ten-year result | Fixed | Adaptive tools |
| --- | ---: | ---: |
| Grain delivered | 5,150 | 5,150 |
| Tools made | 9,187 | 7,215 |
| Tools delivered | 4,585 | 3,593 |
| Closing stock in Agriculture | 992 | 1 |
| Closing stock in Workshops | 995 | 22 |

Both towns shipped every year. This experiment covers two small towns with weekly contracts. The low closing stock in Agriculture merits monitoring during longer disruptions. The trial measures shipments and inventory, not continuous fulfillment of every farm request.

## Regional industry | December 30

The [player guide](../../Alder-Vale.md#supply-workshops-and-farms) covers setup. Town planning supplies focus to each map's market before its simulation step. Daily orders retain the same combined customer count. Agriculture and Workshops redirect half of the other sector's buyers. The outside market still represents abstract orders per town. The original industry trial moved grain and spare tools between maps. The existing extraction and fabrication stages supply optional components within the local freight network.

Workshop shifts run on the shared day before shipment reviews. The trade market keeps its household reserve. A staffed non-extractor in the same cart network uses one surplus grain per shift, plus one finished component if available and two additional tool slots are free. A batch must fit after inbound tool reservations. The town then equips farms. Auto grain adds seven days of reachable shifts to the destination target. Changing focus preserves stocks and contracts.

### Eight-day controlled trial

Identical layouts with Markets and Crews, linked by grain and tool orders, ended at 1,121 residents each. Different demand changed both staffing and prices. A higher concentration of buyers also left fewer people formally employed in the specialized towns.

| Focus | Farm batches sold | Industry batches sold | Farm / industry price | No formal role | Payroll |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mixed | 223 | 186 | 12 / 18 | 425 | 8,048 |
| Agriculture | 256 | 129 | 16 / 15 | 446 | 7,575 |
| Workshops | 112 | 186 | 11 / 22 | 509 | 7,245 |

Two villages ran ten 360-day years with monthly handoffs, 10-unit weekly contracts and Markets and Crews on. Each year saw shipments in both directions. Workshops received 5,150 grain and forged 9,187 tools, of which 4,585 arrived in Agriculture. Final tool stocks were 992 and 995 out of 1,000. Deliveries fell from 512 in year one to 357 in year ten as storage filled. This fixture has few farms. Fixed orders can oversupply them. Demand-based tool replenishment would be a useful next step.

### Sustained simulation cost

Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib sustained_industry -- --ignored --nocapture`. The test warms up 11,376 residents for two days, then runs six copies with alternating focuses, Crews and Markets over 2,160 shared ticks including three daily settlements. It validates accounts, stock conservation and a full state round trip outside the timed section. Time measures simulation only, excluding rendering and saves.

| Median across three runs per build | Before roster change | After |
| --- | ---: | ---: |
| Total | 14.860 s | 11.965 s |
| Median tick | 6.653 ms | 5.366 ms |
| 95th percentile tick | 8.710 ms | 7.110 ms |

All six runs agreed on each town's population, treasury, spare tools and sector sales. Plot-indexed rosters are temporary. Small settlements retain sparse allocation. Counting already funded posts relies on every district assigning all allocated posts. Debug builds check that invariant after hiring. The three-day benchmark does not cover weekly labour swaps or a seasonal demand change. Test a wider range of freight layouts and worker availability before setting default town policies.

Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib market_metros -- --ignored --nocapture` for the eight-day trial and substitute `industry_decade` for the long trade test.

## Regional markets | December 30

[Player controls](../../Alder-Vale.md#trade-at-market-prices) are opt-in per town. Old files load with standard exports, zero bids and standard settlement for existing loads. Outside orders use separate town catchments. The initial market trial used tools and grain. A market shipment locks its payment rule at dispatch. Delivery splits the single payment between the town and working producers. Pending receipts appear in the next income statement without crediting cash twice.

At daily settlement each sector cycles through orders for 65, 85, 75 and 55 batches per hundred households in staggered 30-day periods. Jobs supply one batch each. Supply relative to orders moves prices toward a sector target. Firms pay workers even for unsold production if they have cash. On Crews, a bid of up to three crowns depends on after-tax margin and a two-payroll reserve. First posts remain protected before wage competition for further hires.

Run these ignored release checks separately for timing.

- `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib market_ -- --ignored --nocapture` runs three metropolitan economies and a decade with annual reloads.
- `cargo test --release --locked -p observer-preview --lib six_metros -- --ignored --nocapture` checks standard settings. Substitute `market_six` for Markets with Crews. Both check the six-town ring against an independent replay with a different active map.

In the eight-day trial, each town ended with 1,121 adults, 425 without a formal role and payroll of 8,048 crowns. The prior Crews trial had 420 without a role and payroll of 7,564. On the final day farms sold 223 of 256 batches at 12 crowns, shops sold all 252 at 15 and workshops sold all 186 at 18. The three identical starting layouts still had identical sector outcomes despite different inventories.

The three-town decade ended with 244 residents, no waiting families, 100 grain delivered, 304,670 public crowns and 296,393 in transfers. The previous Crews trial ended with 558,722 crowns and 545,037 in transfers. The market trial allows a higher buyer ceiling so the shortage order can clear. Both trials simulate annual grain spoilage. The lower closing balance still grows by roughly 24,500 crowns per year. Monitor the reduction in aid alongside the smaller surplus.

The 1920 by 1080 synchronized six-city benchmark uses 68,256 residents and 24 frames per speed. Reusing plot entrances and simplifying single-post assignment reduced median 12x p95 frame time from 25.93 to 22.95 ms across three runs per build with standard rules. Final smoke runs gave these times while other checks were active.

| Final settings | 1x p95 frame | 12x p95 frame | 12x p95 update | Reload |
| --- | ---: | ---: | ---: | ---: |
| Standard | 9.90 ms | 22.84 ms | 19.78 ms | 79 ms |
| Markets and Crews | 12.69 ms | 28.37 ms | 25.15 ms | 72 ms |

This short timing window covers 78 ticks after two days of warmup. It excludes daily settlement and the save pauses. Follow up with sustained traces across midnight and mixed layouts before changing the defaults.

## Connected Realms | CR-A through CR-E

See [player instructions](../../Alder-Vale.md#connected-realms), sibling GDD 8.3, CR01-CR08 and roadmap section 18. The first local implementation uses a separate alternating world bundle with stable member IDs, a shared clock and an in-memory city per member. The active city belongs to Meadow. Each tick runs the remaining cities once before settlement. This favors exact parity over the proposed economic summaries. The [six-city review](Connected-Realms-Review.md) measures parallel city steps and checkpoint costs. Test mixed layouts and longer sessions before increasing the limit.

Check the connected simulation tests and the Atlas menu test, then run the ignored release trial with `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib connected::trade::tests::decade -- --ignored --nocapture`. The two-map trial serializes and reloads each year. Separate disk tests exercise recovery. Use the ignored settings_offscreen test to review connected_atlas and connected_orders. Manual review should cover six developed towns, road visibility at both exits, controller and keyboard usability and the cost of saving large worlds.

## Living Frontiers | LF-A through LF-F

See the [player guide](../../Alder-Vale.md#living-frontiers). Connected maps support multiple surveyed sites, local growth, optional weekly moves and independent councils. Sites use their original surface anchor as a stable key. Checkpoints accept the legacy single site and council. Loading verifies non-overlap and matching blocks. Independent villages control their surface zoning and negotiate mutual aid with their host. They share the map’s transport, services, external treaties and customs gate.

Run the frontier tests in both simulation and preview, including the menu journey. The ignored settings_offscreen test includes lf_council and lf_village. Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib frontier_endurance -- --ignored --nocapture` for the ten-year regional trial. The default suite includes a one-year version.

### Crew hiring and business expansion

The [player guide](../../Alder-Vale.md#hire-crews-and-expand-businesses) describes the switch, wages, growth stages and downsizing. Hiring belongs to each city's enterprise ledger. It defaults to a single worker per site. Employment matching reserves the first position at each active workplace before assigning extra posts by road district. The additional workers use the resident commute, career and payroll paths. Physical output bonuses use actual filled posts. The town counts cash-backed vacancies to score voluntary migration destinations.

Run `cargo test --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib labour` for hiring, payroll, expansion and rebate checks. Run `cargo test --release --locked --manifest-path ../observer-sim/Cargo.toml -p observer-sim --lib connected:: -- --ignored --nocapture --skip decade --skip frontier_endurance` for the crew-enabled metropolitan and ten-year trials. The existing frontier_endurance trial keeps Single hiring. The preview frontier_menu test exercises the Town planning switch.

| Eight-day metropolitan sample, per town | Single | Crews |
| --- | ---: | ---: |
| Residents at the end | 1,121 | 1,121 |
| Adults with formal roles | 136 | 701 |
| Adults without formal roles | 985 | 420 |

The comparison uses the prior single-post trial and the same three two-level layouts. Each crew town ended with zero funded vacancies and 7,564 crowns on its last payroll. Residents with cottage income can lack a formal job. This is a staffing comparison, with little change in population.

The ten-year trial with crews and priority aid initially accumulated 1,102,451 public crowns and paid 1,308 to households. After adding rebates within the existing aid budget, the trial ended with 558,722 public crowns and 545,037 total transfers including rebates. Both runs ended with 244 residents, 100 grain delivered and no waiting families. Public balances still grew faster than in the previous Single trial. The current export model assumes that each additional worker can sell output externally when exports are open. Test limited outside demand before making crews the default.

The six_metros release benchmark with default Single hiring passed replay and checkpoint checks at 68,256 residents. A separate run after the decade test measured 34.41 ms median and 37.89 ms at the 95th percentile for 12x frames. The earlier planning benchmark measured 29.75 ms at the 95th percentile. This run also measured 338–545 ms saves and a 133 ms reload. Investigate the timing difference with a controlled same-session comparison before drawing conclusions about its cause.

### Previous town planning trials

The [player guide](../../Alder-Vale.md#plan-the-town-economy) explains the opt-in policies. Planning state belongs to the connected member. Weekly zoning uses actual district demand and existing construction. Daily surplus aid transfers funds from town cash to household accounts and updates operating spending. Production bonuses require staffed sites. Trade priority uses relative grain shortage after incoming cargo for simultaneous adaptive requests.

These earlier trials used the single-post staffing model. The simulation tests also cover depleted tools, unequal shortages competing for ten grain, low reserves and negative operating income.

- With aid enabled on all three maps, the ten-year trial transferred 156,904 crowns to households and ended with 152,426 in public treasuries, compared with 309,330 in the previous run. Year one ended at 67,798. Public balances still rose. The trial kept Mixed focus and weekly town zoning off to isolate aid from new construction. Final population was 245, Map 2 recorded two arrivals, the annual housing queues were empty and 100 grain were delivered.
- The eight-day trial enabled growth and aid in three two-level towns, each starting with 1,120 residents. All three approved two projects and ended with 1,121 residents, 985 without formal jobs. This counts adults without assigned roles, including people with cottage income. Mixed, Agriculture and Workshops ended with 586, 16 and 843 tools, respectively. The workshop town supplied the agricultural town. This short run checks the first weekly review and highlights limited job capacity. It does not establish sustained population growth.
- The separate six_metros release benchmark passed at 68,256 residents. Six maps at 12x measured 26.66 ms median frame time and 29.75 ms at the 95th percentile. Saves took 195–340 ms, switches 281–371 ms and reload 80 ms. This short benchmark uses default policies. Other verification work ran concurrently, so use the result as a smoke test.

### Previous automatic housing and grain trial

The updated regional trial enables Auto homes in the trading towns and Auto grain on both sides of their grain agreement. The first review must skip a fully supplied market. Each year the fixture records the loss of the buyer’s trading-market stock before a review to test recovery. This simulated spoilage is confined to the test. The original fixed-order trial below used different demand conditions.

The release run on 30 December 2026 passed ten yearly reloads in 170.16 seconds. Two permits cost 24 crowns. A household was waiting at two midday checks out of 3,600, never on consecutive days. All ten annual samples had empty queues. Map 2 received two people. The region ended with 245 live residents, four village blocks and 309,330 treasury crowns. The route delivered 10 grain each year after the simulated loss. An initial one-year run without spoilage required no imports.

The run demonstrates recovery under light migration with clear roadside land. Check dense districts, several simultaneous arrivals, scarce land and sustained deficits separately. Treasury balances continued to rise.

### Original regional trial results

On 2026-12-30 the release simulation advanced three linked maps by 2,592,000 ticks in 171.46 seconds. One map hosted two villages, including an independent council with an aid pact. The other two maps traded grain and permitted migration. Each yearly checkpoint switched the active town and checked clock offsets, household population against live residents, goods conservation, treasury reconciliation and departures against arrivals plus travelers.

| Year | Live residents | Village blocks | Town and council crowns | Grain delivered to date |
| --- | ---: | ---: | ---: | ---: |
| 1 | 211 | 4 | 81,625 | 520 |
| 5 | 240 | 4 | 176,602 | 2,570 |
| 10 | 241 | 4 | 295,391 | 5,150 |

One family was waiting for housing at every annual sample. Map 2 recorded one incoming person across the decade. This scenario checks accounting and persistence under light migration. It leaves sustained migration, housing recovery and long-term treasury balance open for further testing.

## Player feedback

Keep the default executable independent of storefronts. The game library accepts an optional platform implementation from a separate distribution. F9 reports and images go only to fantasyobserver.com. Keep identity optional and handle failed verification without losing the draft.

## Road to 1.0

Use section 15 of the items Development Roadmap and [the design audit](Road-to-1.md). Record funded evidence at each step. Section 16 follows the R13 hold with R14 through R25. Section 17 covers R26, the larger valley, guided settlement, riverbanks, slopes and resident-led growth. R27 tests the whole guided town through both family settlements, repair and funded play. See the current audit for residuals. Review all six rows before revisiting the hold.

## Release evaluation

R1 checks an independently designed disruption and recovery in an empty funded town. R2 compares five live years with and without interventions and verifies seasonal billing on all three levels. R3 exercises Windows packaging and current-build recovery. Keep section 13 human observation, clean-machine checks and representative scale trials open. An automated playthrough cannot assess enjoyment or discoverability.

## Living civilization

Review completed milestones in the [P43–P66 roadmap](../../../fantasysim-items/2026/Requirements/Fantasy_City_Builder_Development_Roadmap_v0.1.md) section 14. Use P43–48 for population, family, housing, work, wealth and public safety, P49–54 for economic management, P55–60 for fantasy societies and P61–66 for continuity and scale. Production.md records delivered scope.

## Simulation priority

AV14–16 apply to all future milestones. Give the player a consequential choice such as a location, policy, service or risk. Residents and institutions handle routine decisions, resource use and recovery. Prefer observing a resident, explaining a shortage or tracing a consequence over adding more placement tools. Keep optional fine control separate from the default path. Check that progress continues away from the camera and survives save and load. Generations defaults to Living. Ledger advances historical events independently of movement ticks. See [Generations](../../Generations.md) for projection limits. Keep measured small-settlement results separate from large-city estimates.

## Production review after A through F

The owner rejected the earlier milestone labels as a measure of full design completion. Use [Production](../../Production.md) and the sibling 2026 Requirements, including Art Direction pages 3, 4, 7, 10, 12 and 13. Work in Alder Vale. Review graphics and interface, treasury and economy, public institutions, goals and progression, then autonomous civic life. Test each stage before its main commit. Preserve manual art and gameplay review.

## Current production follow-up

Read P6 through P66 in [Production](../../Production.md) and the latest tracker. Preserve the timed native orbit, institutional reach, credit recovery, local scores, journal replay and overlapping treaties when expanding the game. The owner has moved the priority to gameplay. Test management decisions and autonomous recovery in fresh cities. Art parity is still open and can wait. Keep measurements for individual fixtures distinct from general population limits.

## Decision order

1. Apply the owner's latest explicit decisions and record changes in the affected requirements and tracker.
2. Use the sibling [Requirements §2](../../../fantasysim-items/2026/Requirements/Fantasy_City_Builder_Requirements_v0.1.md) and [Roadmap §13](../../../fantasysim-items/2026/Requirements/Fantasy_City_Builder_Development_Roadmap_v0.1.md). Use this plan for integrated work and the tracker for implementation status. Keep tuning values distinct from requirements.
3. Read relevant chapters of the live GDD, TDD, Simulation Design, Data Architecture, UI and Procedural Asset Generation under the same items directory. Preserve the broader design, including optional exploration, layered habitats, mana, diplomacy, optional threats, succession, scenario creation and history. Use the original art PDF and concept archive for visual review. Feasibility is a dated risk assessment.
4. Game docs/observer/baseline is an immutable historical snapshot. Old milestone guides, screenshots, task logs and review numbers do not override current decisions. Never infer a complete product feature from an isolated test.

## A extension | A working neighborhood

A17–A24 form the implemented foundation. Keep Alder Vale as the playable surface. East Ford contains useful tested logic and example scenarios. Reuse applicable logic without bringing its starting camp, fixed roster or approval flow into Free Build.

| ID | Deliverable | Observable acceptance |
| --- | --- | --- |
| A17 | Fresh start and property integrity | Enforce AV01–04 and AV11. Remove obsolete FO-LAND1 conversion and its migration test when updating storage. Verify current-only load, corruption rejection, bounds, occupancy, entrance removal, undo and redo across development. No map conversion service. |
| A18 | Growth and demand explanations | Explain unfilled strips, space, frontage, service shortfalls and disconnected districts. Preview the needed rectangle and entrance for one special building. Distinguish residents, capacity, pending sites and required new sites. A 2×2 farm patch should explain how to expand. |
| A19 | Residents, jobs and trips | Give households and workers stable identities. Connect home, available job and reachable workplace. Follow a selected resident through a work or shopping trip. Keep counts, routes and visible activity consistent when zooming or pausing. |
| A20 | Real farm to market loop | Let the first households establish food production without a circular prerequisite. Use a documented starter allowance or explicit external supply if needed. Track production, reservation, pickup, transit, receipt and consumption. Reconcile stock at every transfer. A capacity counter alone cannot feed a household. |
| A21 | Industry and civic services | Show an actual workshop job and output with a named local use. Model reachable clinic and school service, staffing, capacity and unmet needs. Define reusable service data so other specialties can be added without new zone brushes. |
| A22 | Disruption and recovery | Interrupt a delivery, explain the local shortage and reconnect or reroute. Goods stay with their custodian. Test repeated commands, cancellation and current-format reload during closure. Restore service without phantom deliveries or a second charge. Preserve automatic work and test the relevant A06 accounting separately. |
| A23 | Street readability and input | Vary frontage, yards, farm complexes and shop silhouettes. Review ground contact and overlapping pedestrians at intersections. Exercise rotated placement, side roads, camera cutaway, scaled people, readable HUD and whole-property highlight. Measure AV10 on this map. |
| A24 | Integrated demonstration | Automate the scenario below, include the new replay and captures in Verify, and record source checks and remaining Gate A evidence. Provide one playable release and one short review request for the entire chunk. |

### Reproduction and exit

1. From fresh paused land, lay a road and branch, zone three-deep homes, shops and workshops, one 4×4 farm and an undersized farm. Place a clinic and school over existing residential paint. Also test reserving a site before connecting its entrance. Undo and redo one. Confirm zero elapsed time. Capture the plan.
2. Resume. Follow an identifiable worker, a food consignment and a purchasing household on the same network. Show stock, staffing and any deficit. A second isolated district must not receive this service. Capture a street and an inspected property.
3. Cut the only freight route during transit. Save using the current build. Reload, reconnect and verify one receipt and recovery. Compare normalized outcomes across headless, paused, accelerated and camera-varied execution. Verify occupied property restoration and conservation separately. Capture the cause and recovery.
4. Repeat on a populated map including the A08 100-resident workload. Record hardware, seed, quantities, frame and input latency distributions, slow samples, load and recovery times. Compare against a baseline on the same hardware. Keep East Ford metrics labeled separately.
5. Check original A01–A08 residuals, X dependencies and TDD V01, V04 and V06 including the small sale and stair fixtures. Record automation, visual review and newcomer housing/food observation separately. Leave unobserved gates open. Do not skip into B to work around a broken city loop.

## B | Three Neighborhoods

The [layered town](../../Three-Neighborhoods.md) belongs in one Free Build world. Test surface, mine, canopy and upper-floor growth together. F4 cycles levels. Keep the prepared B01–06 routes only as automated fixtures. Keep the empty Free Build start. Verify V02 wrapped caravan admission and eviction and V03 independent access. Compare 24 and 1,000 residents across save, closure and recovery. Inspect authority and lease at the same address on all four levels. Require player feedback on readability and traversal before advancing. Gate A newcomer observation remains separate.

## C | Lantern Street in Free Build

The owner requested C01–C08 directly in Alder Vale. AV13 records the decision. Use [the street guide](../../Lantern-Street.md) and the latest tracker entry. Keep schedules, customs and utilities in the same city simulation. Review V05 and V07 with the mixed population trial and four captures. For Gate C, observe a player tracing both beneficiaries and both lots, then clearing a route two ways. Keep slower hardware profiling and earlier human observations open.

## D | The Breach in Free Build

AV14 integrates [The Breach](../../The-Breach.md) into the existing city. The player places a complete castle and chooses the survey site. Local workers patrol, prepare shelter or pack supplies automatically. The internal parts serve simulation, rendering and tests. Keep peaceful progress available. Verify the same response with the party watched and off camera, including ongoing construction, gate access, interrupted routes, recovery, revival and estate exclusivity. For Gate D watch a player follow the discovery from digging to exploration, keep building while the party travels and return to the same encounter. Keep previous human reviews open.

## E and F | Historical simulation and creation

[Generations](../../Generations.md) adds household succession, regional history, provenance and branching to Free Build. [Creator](../../Creator.md) adds optional authoring and a repeatable starter village. Keep the unedited city empty and paused by default. The current desktop implementation supports one editable supply, interval and title rule chain with two settlement templates, local package copies, illustrated historical playback and recovery. Assess any expansion of the editor against the simulation priority. The automated gates cover one local guest instance, injected storage failures and a fixed-tick endurance run. Keep production release pending independent player and hardware observations.

## Engineering boundaries

Use the game Cargo workspace. Simulation owns authoritative state, stable IDs, seeded decisions, fixed ticks, explicit units and deterministic replay. Keep graphics and camera out of simulation. The preview owns window, input and rendering. The headless runner verifies the same rules. The content loader validates sibling definitions without rewriting them. Never identify residents by disposable mesh or count a plot once per cell.

Keep manifests and shared contracts under the lead. Run focused checks during development and one integrated verification after merging changes. Use START-HERE for commands and evidence. Preserve recovery from interrupted current writes. Cross-version support remains suspended until the owner reactivates it.
