# Six-city endurance trial | December 30, 2026

## Reproduction

Run from the game root in PowerShell with Python 3 and the locked Rust workspace. Choose 1 to 50 full years. The test is ignored by default. Use a distinct log for each experiment.

```powershell
$env:OBSERVER_CIV_YEARS = '20'
$env:OBSERVER_CIV_ZONING = 'off'
cargo test --release --locked -p observer-sim --lib civilization_decades -- --ignored --nocapture > target/civ-housing.log 2>&1
if ($LASTEXITCODE) { throw 'Inspect target/civ-housing.log' }
python scripts/Civilization.py target/civ-housing.log
```

Open target/civ-housing-report/index.html. Set OBSERVER_CIV_AID to on to opt all six cities into mutual aid or off for the original baseline (default). Use a separate log such as target/civ-aid.log. The trial verifies equal aid sent and received each year. Current logs include year-end household and firm cash, plus sums of daily operating revenue, spending, wages and local surplus aid in crowns. Local surplus aid is already included in spending. Operating statements exclude some direct cash movements such as intercity settlement and borrowing. Wages include firm payroll. Do not add the categories together as a cash-flow reconciliation. New dashboards include annual patrols and transferred crowns. Older logs omit those series. Set zoning to `on` (default) to enable weekly development. Allow substantially more time for this setting. Use `--partial` on the report builder for an unfinished log. Only completed years are displayed.

## Design

Six copies of the seed 46 village start with 14 residents and 19,772 crowns each. All have market pricing, hiring, dynamic events, autonomous councils, housing assistance, migration, dividends, delegated supply, threats and claims. Weekly zoning controls proactive town development. Maps 1 and 4 specialize in grain, 2 and 5 in tools, 3 and 6 are mixed. Reciprocal trade within each adjacent pair and three additional directed links form a ring. Maps 1 and 2 contest claims, 3 and 4 seek defense partners, and 3 through 6 authorize campaigns. No later interventions.

Every day runs 720 full connected ticks. Each 360-day checkpoint serializes the region, loads it, rotates the active map, checks all six city worlds for equality and verifies finance and goods conservation. Timings cover simulation steps on a shared machine. Save timings include encoding, parsing and activation. Rendering and disk I/O are excluded.

Region balances are year-end snapshots. Residents exclude households in transit. Regional flows are annual differences of cumulative counters. Each delivered load counts once across its two endpoints. Alliance changes compare daily snapshots and can miss within-day changes. The four distress counts are daily city observations, up to 2,160 per year. They flag any missed portions at the latest meal, adult employment below 75%, any household hardship and any treasury arrears respectively. They do not count individual people or meals. Town and pass event counters are cumulative.

## Save regression

A weekly grant in Map 4 at year seven funded a second job after normal hiring. Replaying the checkpoint showed a stale roster immediately after the council session. Reconcile hiring after firm grants so migration and reload see the same roster. The grant_funds_a_post_before_the_next_tick test covers the threshold. Save checks remain intact.

## Twenty years with housing assistance and weekly zoning off

The corrected run completed 5,184,000 realm steps and 31,104,000 city steps. All 120 city checkpoint comparisons passed. Each city began with the same population and treasury. The following table shows year 20. Employment is the final snapshot. Food counts days with any missed portions in the daily sample.

| Map | Residents | Treasury (cr) | Employment | Food shortfall days | Cumulative arrivals |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 24 | 53,842 | 75% | 12 | 0 |
| 2 | 26 | 602 | 76% | 22 | 2 |
| 3 | 29 | 552 | 86% | 360 | 7 |
| 4 | 28 | 500 | 95% | 360 | 2 |
| 5 | 27 | 532 | 100% | 360 | 4 |
| 6 | 29 | 648 | 83% | 360 | 3 |

- Residents rose from 84 to a peak of 192 in years 11, 13 and 15, then fell to 163. Eleven of 18 migration arrivals occurred in year one.
- Combined treasuries fell from 118,632 crowns to 52,089 in year 14 and recovered to 56,676. Map 1 held 95% at the end. Across 43,200 city-days there were 25,604 food shortfall and 34,563 low-employment samples. Neither the household hardship nor treasury arrears indicator triggered. Cash and formal distress alone miss much of the pressure.
- The two first-year clashes led to one peace agreement with 256 extensions and no lapses. There were 19 alliance formations and four endings. All 15 pairs stayed allied at daily checks after year three. Peace held, but diplomatic choices stopped changing.
- Trade completed 23,353 deliveries alongside 18,224 raids and 54,688 stolen units. Bandit campaigns recorded one win and 3,095 defeats. Peace between cities left freight exposed.
- Simulation time totaled 249.9 seconds. Median yearly cost rose from 10.36 seconds in the first five years to 11.80 in the last five. The corresponding medians of annual 95th-percentile day times were 38.4 and 50.5 ms. The final save was 763,381 bytes and the slowest round trip took 10.1 ms. No sustained runaway slowdown appeared at this population. Timing includes contention with other work.

## Weekly development stress test

Stopped the original pre-fix run after five complete checkpoints. Population rose from 84 to 677 in year one and 2,361 in year five. Yearly processing rose from 37.6 to 407.2 seconds. The 95th percentile day rose from 204 to 1,513 ms. At year five, cash totaled 406,227 crowns, but Map 2 held only 1,260. Employment ranged from 27% to 47% and every city was below 75% on every daily sample in years three through five. Map 5 reached only 103 residents while the other five each passed 440. This is evidence of uneven development and a scaling concern. The different code revisions and overlapping verification work limit precise timing comparisons.

## Housing relief trials

Repeated the Integration scenarios with six cities and eight years apiece. Set OBSERVER_CIV_STRESS and OBSERVER_CIV_AID to on, OBSERVER_CIV_ZONING to off and OBSERVER_CIV_YEARS to 8. Leave OBSERVER_CIV_RENT unset. Set OBSERVER_CIV_PREPARED to on only for the second run. Logs are target/civ-housing.log and target/civ-housing-plus.log. Each completed 48 town reload comparisons. Checked the generated dashboard code with a simulated document for all 72 measures and all eight years.

| Measure | Standard before | Standard now | Grain and levees before | Grain and levees now |
| --- | ---: | ---: | ---: | ---: |
| Unsheltered person-days | 336 | 58 | 362 | 65 |
| Six-bed leases opened | 0 | 10 | 0 | 11 |
| Lodging cost in crowns | 9,740 | 10,412 | 6,409 | 7,454 |
| Household-days waiting from day 30 | 629 | 617 | 628 | 680 |
| Disaster arrivals in people | 104 | 105 | 97 | 129 |
| Local returns in families | 50 | 50 | 40 | 35 |
| Stable at day 90 / reviews | 43 / 60 | 41 / 60 | 33 / 48 | 37 / 48 |
| High strain in city-days | 622 | 702 | 558 | 577 |
| Low employment in city-days | 5,387 | 6,588 | 5,050 | 4,886 |
| Food shortfalls in city-days | 1,927 | 1,828 | 1,062 | 1,274 |
| Closing residents | 289 | 291 | 264 | 290 |

Outdoor exposure fell 83% and 82% respectively. Spending rose 7% and 16%. These are paired deterministic scenarios with several simultaneous changes. Prepared towns had more prolonged displacement even as a larger share passed the stability review. Standard towns recorded 1,201 more low-employment city-days. Next, compare permanent housing construction near available work and measure how often emergency job waivers are used.

**Private rent trial.** Use the standard setup with OBSERVER_CIV_RENT=on and OBSERVER_CIV_YEARS=4. In target/civ-rents.log all six towns quoted rents at each year end. The mean of town quotes was 4.17, 4.83, 4.00 and 4.00 crowns. No aid gap appeared on those four dates. These snapshots cannot rule out shortfalls during the year. The dashboard check covered all 75 measures across four years.

None of the three regional runs recorded guest nights or displacement gifts. Focused village tests exercised these pathways with a qualifying spare room, low family reserves and a funded congregation. A separate low-cash scenario with uneven housing capacity would help assess their frequency.

## Integration trials

Repeated the two eight-year scenarios in Refuge trials with the new admission rules and 90-day reviews. Each includes six towns, 17,280 city-days and 48 town comparisons across annual reloads. Both report dashboards rendered all 68 measures across eight years. Logs are target/civ-integration.log and target/civ-integration-plus.log. The prepared run enables both surplus grain collection and levee maintenance.

| Measure | Camps | Camps, grain and levees |
| --- | ---: | ---: |
| Closing residents | 289 | 264 |
| Disaster arrivals, people | 104 | 97 |
| Rehoused in original town, households | 50 | 40 |
| Unsheltered person-days | 336 | 362 |
| Household-days waiting from day 30 | 629 | 628 |
| High social strain, city-days | 622 | 558 |
| Stable at 90 days / reviews completed | 43 / 60 | 33 / 48 |
| Stable among incoming families / incoming reviews | 15 / 19 | 9 / 17 |
| Displaced again before review | 0 | 0 |
| Worked / observed home-days in first 30 days | 1,537 / 1,997 | 1,409 / 1,637 |
| Worked / observed home-days from days 31 to 90 | 3,079 / 3,660 | 2,461 / 2,940 |
| Low employment, city-days | 5,387 | 5,050 |
| Food shortfalls, city-days | 1,927 | 1,062 |
| Lodging, crowns | 9,740 | 6,409 |

The previous runs saw 196 disaster arrivals each, 35 and 23 local returns, and 6,559 and 6,667 low-employment city-days. Fewer people crossed and more families found local housing under the new rules. Unsheltered exposure increased from 59 and 64 person-days. All exposure occurred in years two and six. Year six alone accounted for 240 and 248 person-days. Check shelter capacity and exceptions for unsheltered households before tightening admission rules.

Reviews start at rehousing. Stable means employment on at least 60 daily observations including the last 14 and no outstanding emergency bill on day 90. Open episodes at the end are excluded from the completion count. Intercity arrivals are counted per person crossing. Local returns and outcomes count household episodes. Changing admission rules also changes the populations being compared. These runs do not isolate causes or measure lifetime outcomes. Separate automated tests cover actual child succession and a synthetic six-generation chain of new households.

## Refuge trials

Eight years, six towns, 17,280 city-days per run. Repeat the disaster stress settings below with automatic lodging in both runs. Leave OBSERVER_CIV_PREPARED unset for the first run and set it to on for the second to enable grain collection and levee renewal together. Both trials were repeated. All annual regional gameplay measures matched across repeats. Each run verified all six towns after every annual reload. Use scripts/Civilization.py on target/civ-refuge-final.log and target/civ-prepared-final.log for the two local reports.

| Measure | Camp policy | Camp policy plus reserves and levees |
| --- | ---: | ---: |
| Closing residents | 322 | 316 |
| Sheltered person-days | 9,035 | 7,086 |
| Unsheltered person-days | 59 | 64 |
| Disaster households rehoused locally | 35 | 23 |
| Disaster arrivals / all arrivals, people | 196 / 217 | 196 / 212 |
| Rehoused home-days with a job / observed | 1,505 / 2,025 | 1,271 / 1,665 |
| Low-employment city-days | 6,559 | 6,667 |
| Food shortfall city-days | 1,915 | 1,135 |
| Reserve meals issued | 0 | 8,014 |
| Sites cleared / still damaged at close | 93 / 3 | 57 / 3 |
| Immediate household losses, crowns | 8,354 | 6,922 |
| Lodging, crowns | 7,544 | 4,538 |
| Levees, crowns | 0 | 2,304 |
| Repairs, crowns | 7,692 | 4,908 |
| Lodging, levees, repairs and crew fees, crowns | 15,236 | 11,750 |

The combined policies cut public spending by 3,486 crowns and food shortfalls by 780 city-days. The spending comparison excludes the opportunity cost of grain and existing service budgets. The test uses the same seeds and changes two policies together. It cannot separate their individual effects. Camps and cabins covered more than 99% of waiting person-days in both trials. The town counts disaster arrivals per person crossing, local returns per family and work per occupied home per day for up to 30 days after rehousing. None of these measures identifies a unique lifetime cohort. Housing after transit and time spent on the road deserve separate follow-up. Both dashboards passed checks for 59 measures across eight years.

## Disaster recovery trials

Two eight-year runs used six towns, the Mobility stress settings below, automatic housing and mutual aid. Each covered 17,280 city-days and 48 annual town comparisons after reload. The first used simultaneous fire, quake and drought dates. The final build varies first dates using seed and membership and starts long drought in the third summer. The comparison changes timing and exposure together. The final local log is target/civ-recovery-aid.log.

| Measure | Initial schedule | Final schedule |
| --- | ---: | ---: |
| Floods resolved | 48 | 48 |
| Sites cleared | 96 | 93 |
| Sites awaiting work at end | 0 | 3 |
| Public repair costs | 7,824 | 7,692 |
| Immediate household losses | 8,300 | 8,480 |
| Incoming person journeys | 3 | 350 |
| Closing population | 215 | 363 |
| Low-employment city-days | 4,221 | 8,393 |
| Food shortfall city-days | 1,713 | 1,975 |

Clearance allows regular builders to finish the property. Three sites still needed work at the second anniversary of the final run and all three cleared by the third. No dispatch fees or grants were recorded in either trial. Separate controlled tests confirmed crew protection, aid restarting repairs and a family migration with savings. The final run recorded 149 arrivals in year two, 112 in year six and 76 in year eight. Arrivals count people per crossing and include voluntary movement. Families already waiting after arrival cannot depart again directly from the queue. Separate returning residents, volunteers and displaced families before tuning job creation or disaster risk.

## Opportunity trials

Repeated the Mobility settings below for 25 years per region. Both completed 54,000 city-days and 150 city reload comparisons. The stress scenario combines ancestry, aid and export interruptions. Use the existing report command with target/civ-opportunity.log and target/civ-opportunity-aid.log respectively. All 47 metrics rendered across both timelines.

| Measure | Ordinary | Stress |
| --- | ---: | ---: |
| Closing residents | 318 | 300 |
| Closing business crowns | 1,452,036 | 1,025,896 |
| Closing household crowns | 276,765 | 262,633 |
| Closing mean city cash Gini (%) | 19.5 | 17.3 |
| Closing emergency bills (crowns) | 0 | 0 |
| First leases | 51 | 51 |
| Low-employment city-days | 5,066 | 8,327 |
| Food shortfall city-days | 3,175 | 3,142 |
| At-risk household-days | 36 | 36 |
| Household-days below eight crowns per person | 21 | 21 |
| New sustained poverty spells | 0 | 0 |
| Sustained recoveries | 0 | 0 |
| Business operating costs (crowns) | 2,825,654 | 2,636,025 |
| Resolved flash floods | 150 | 150 |
| Immediate household losses across all three hazards (crowns) | 19,920 | 19,752 |
| Crew dispatches (crowns) | 0 | 0 |

Compared with Mobility, closing business cash fell 43.5% and 48.4%. Low employment rose from 1,958 and 3,675 city-days to 9.4% and 15.4% of all city-days. Ordinary firms went from 398,312 crowns in year 21 to over 1.45 million in year 25. Late accumulation persists even with operating expenses.

Both regions saw brief cash shortages but no seven-day poverty spell. At-risk days include homes without wages and with limited savings. The Gini figure averages the six town percentages equally. The isolated street test below separately confirms sustained poverty and recovery. Neither trial demonstrates widespread inherited poverty.

Immediate losses exclude later repayments and lost farm production. No crew was dispatched in these trials. A separate controlled flood verified a 60-crown response prevented charges to cashless homes while untreated homes retained bills through reload. Compare automatic and manual response on identical towns before adjusting disaster frequency.

## Mobility trials

Use the Generations settings below with 25 years. Auto homes is enabled while general weekly growth is off. Each run includes 54,000 city-days and 150 town comparisons on reload. The stress fixture changes founder ancestry and enables mutual aid as well as interrupting exports. The table compares scenarios, so differences cannot be attributed to a single change.

| Measure | Ordinary | Stress |
| --- | ---: | ---: |
| Year 20 residents | 228 | 219 |
| Year 25 residents | 307 | 301 |
| First leases by year 20 | 16 | 7 |
| First leases by year 25 | 47 | 50 |
| Births / deaths | 102 / 60 | 90 / 35 |
| Work recruits | 50 | 31 |
| Low-employment city-days | 1,958 | 3,675 |
| Food shortfall city-days | 3,166 | 2,902 |
| Daily tier increases / decreases | 58 / 4 | 57 / 3 |
| Household-days under eight crowns per person | 0 | 0 |
| Closing business crowns | 2,569,156 | 1,987,972 |

The first leases occurred in years 19 and 20 respectively. Both earlier Generations runs recorded zero by year 20. Forming a household moves an existing person. Births, migration, recruitment and enrollment at other homes also affect the population.

**Hardship.** The six export interruption years averaged 374.7 low-employment city-days versus 75.1 in the other stress years. Food shortfalls averaged 116.3 versus 116.0. Residents experienced shortages even though neither region recorded cash poverty. Tier movements are daily changes at continuing households, not distinct individuals or parent-child comparisons. These runs do not demonstrate multigenerational poverty.

**Separate recovery test.** The poverty_and_recovery_on_a_street_without_jobs regression starts with housing and closed exports for 30 days. Poverty persists through reload. Trade reopens and new industry and commerce support recovery within 60 days. Closing exports and removing these employers produces a new spell and a downward tier change within 240 days. No balance edits are needed.

**Next experiments.** Vary starting districts, wealth and trade access across seeds. Track workers per home and recurring business costs. Compare conditions before and after losing employers. The very high business balances and rare downward mobility warrant review before assuming long-run balance.

## Generations trials

For the ordinary run set OBSERVER_CIV_STRESS and OBSERVER_CIV_AID to off. Set both to on for the stress run. Keep OBSERVER_CIV_ZONING off. The stress fixture rotates the starting residents across human, dwarf and elf ancestry and suspends outside sales in all towns on days 91 through 180 in years 2, 6, 10, 14 and 18. These interruptions only occur in this test. Physical intercity routes continue operating. No mutual aid grants were paid. The scenarios have different populations and cannot isolate a causal ancestry or aid effect.

| Measure over 20 years | Previous ordinary | Generations ordinary | Stress |
| --- | ---: | ---: | ---: |
| Low-employment city-days | 2,537 | 1,938 | 3,612 |
| Food shortfall city-days | 3,134 | 3,032 | 3,920 |
| Ending residents | 189 | 187 | 208 |
| Ending business cash | 1,318,324 | 480,639 | 548,454 |
| Reinvestment including stipends | 0 | 743,610 | 716,142 |
| Worker stipends | 0 | 82,662 | 79,464 |

Low employment in the stress run averaged 410.6 city-days per interruption year versus 103.9 in the other years. Food shortfalls averaged 329.2 versus 151.6. No city recorded treasury arrears or formal household hardship. These financial indicators miss the food and employment disruptions. Test poorer starting conditions before adjusting assistance.

**Household food exposure.** Each daily sample counts a resident once if their household missed any portions. Divide the total by resident-days for that ancestry. This measures household exposure, not which person missed a meal. Stress rates were 9.18% for humans, 9.68% for dwarves, 9.49% for elves and 9.56% for mixed ancestry. One region cannot establish balance across seeds.

**First leases.** Both regions peaked at 216 and neither recorded a first lease with weekly development disabled. A separate funded and unfunded regression supplies a new plot to an employed adult child and checks guest retention, identity, parentage, food conservation and reload. The long runs began before the journal address correction and did not exercise it. The next experiment should add homes as children mature and track blocked moves.

**Reliability.** In the earlier aid build directory, six unmodified years and six years on an explicit 16 MiB trial thread yielded identical initial and annual sample states. Neither reproduced the Windows access violation. Each new 20-year trial completed 120 town reload comparisons. Progress messages distinguish quarter boundaries from checkpoint failures. The stack choice is a precaution. The original failure remains unexplained.

## Local livelihoods trials

The six-town control uses the same starting region as Household prosperity, with housing assistance on and weekly zoning off. A city-day records a condition once regardless of how many people were affected. There were 43,200 observations per 20-year run.

| Measure | Household prosperity | Local livelihoods |
| --- | ---: | ---: |
| City-days below 75% employment | 10,788 | 2,537 |
| City-days with missed meals | 3,508 | 3,134 |
| Peak annual population | 215 | 216 |
| Final population | 185 | 189 |
| Births / deaths / work recruits | 63 / 44 / 8 | 66 / 50 / 11 |
| Deliveries | 21,017 | 21,206 |
| Household-backed expansions | 44 | 150 |
| Total comforts spending | 7,456,272 | 9,606,720 |
| Local comfort orders | 0 | 3,581,358 |
| Final household cash | 129,288 | 236,298 |
| Final business cash | 31,357 | 1,318,324 |
| Final public cash | 285,294 | 371,494 |

**Employment and production.** Low employment fell from 25.0% to 5.9% of city-days. Town 4 still accounted for 1,362 of the 2,537 shortfalls. All six ended with full employment. Firms completed 277 expansions, including repeat expansions after contraction. Local crews supplied 37.3% of discretionary charges by value. These are fulfilled orders without persistent inventory or freight. Outside charges fell to 6,025,362 crowns even as total orders grew. Business cash grew every year. Measure cash concentration and test reinvestment, maintenance and worker distributions before increasing local capacity.

**Demography.** The region reached 216 residents in year seven and ended at 189. All 11 work recruits arrived in years two and three. Years 16 through 20 saw 32 deaths and one birth. Record why homes fail later recruitment checks and test new household formation among grown children. The current rules modestly reduced the decline. They did not stabilize the population.

**Weekly zoning.** A separate one-year run with development enabled ended with 949 residents, 222 expansions and 312 low-employment city-days out of 2,160. It took 62.2 simulation seconds. This exercises the planner under growth. Its shorter horizon and changing town sizes preclude a direct comparison to the control.

**Verification.** The two completed runs matched in every annual town and pass record. Each checked 120 town reloads, finances and grain conservation. No grants were required. This single fixture does not establish an aid effect. Simulation times were 243 and 202 seconds under different concurrent workloads. The control preceded the final weekly planner change, which was disabled for both runs. Two earlier aid runs in the separate build directory exited with Windows access violation 0xc0000005 after years three and four. The standard release build with RUST_MIN_STACK=16777216 completed. The cause remains unresolved.

## Household prosperity trials

Two 20-year runs used the fiscal recovery fixture with housing assistance and weekly zoning off. The only switch between them was mutual aid. No grants were needed. Annual town and pass records matched across runs, including 120 town reload comparisons per run. This one starting region cannot show how aid changes a poorer economy. The comparison below measures the combined changes.

| Measure | Fiscal recovery | Household prosperity |
| --- | ---: | ---: |
| Peak population at annual checkpoints | 187 | 215 |
| Final population | 156 | 185 |
| City-days with missed meals | 9,771 | 3,508 |
| City-days below 75% employment | 6,670 | 10,788 |
| Deliveries | 18,837 | 21,017 |
| Final household crowns | 7,559,788 | 129,288 |
| Final business crowns | 149,203 | 31,357 |
| Final treasury crowns | 281,205 | 285,294 |

Each trial samples 43,200 city-days. A missed meal counts once per city-day regardless of the number of portions missed. Employment was 95 to 100% in each town at the final checkpoint despite more frequent shortfalls over the full run. Neither formal hardship nor public arrears appeared in daily samples. Simulation time was 244 and 245 seconds with overlapping verification and builds.

The dashboard reports annual flows. Town CSVs retain cumulative event counters and annual spending. Each new trial recorded 63 births, 44 deaths, eight recruits, 44 household-backed expansions and 3,300 crowns returned. Recruitment excludes replacement guardians and ordinary migration. Entertainment and furnishing fees sent 7,456,272 crowns outside the region. These fees model purchases without physical cargo. Lower savings alone cannot establish better living standards. Test local production and spending limits alongside job creation, especially in towns 1 and 5. Population still declined from its peak.

## Fiscal recovery trials

Two more 20-year runs used the same six cities, housing assistance and no weekly development. Both completed 120 city reload comparisons each. With or without mutual aid, all annual town and pass CSV rows matched. No intercity grant was needed under the financing rules. These runs do not measure the impact of emergency transfers on poorer starts. The prior columns below refer to the regional strategy trials immediately before these changes.

| Measure | Prior aid off | Prior aid on | Fiscal recovery, both |
| --- | ---: | ---: | ---: |
| End residents | 158 | 161 | 156 |
| Treasury crowns | 33,692 | 3,619 | 281,205 |
| Largest treasury share | 91.7% | 24.7% | 21.6% |
| Employment below 75% | 39,443 | 39,519 | 6,670 |
| Food shortfall samples | 7,278 | 7,290 | 9,771 |
| Deliveries | 18,768 | 19,283 | 18,837 |
| Raids | 6,448 | 6,577 | 6,923 |
| Stolen units | 19,908 | 19,846 | 25,219 |
| Campaign wins / defeats | 1,318 / 0 | 1,399 / 0 | 990 / 485 |
| Alliance formations / endings | 164 / 159 | 198 / 193 | 64 / 59 |
| End alliances | 5 | 5 | 5 |

The 43,200 daily city observations cover 7,200 days in six towns. Low employment fell to 15.4% of checks while missed portions rose to 22.6%. The sample counts measure frequency, not severity. The first-year conflict still led to one peace agreement with 256 extensions. The two runs took 225 and 229 seconds of simulation time with other builds running.

Ending public balances ranged from 27,136 to 60,626 crowns. Recorded operating revenue was 1,858,187 crowns and expenses were 1,353,257, including 834,857 of local surplus aid. The public cash increase was 162,573 after other movements. Cumulative wages reached 13,206,550. Households held 7,559,788 and firms held 149,203 at the end. Continuing growth of savings deserves a separate review. The population peaked at 187 before declining. This single seed cannot establish long-run equilibrium or isolate the effects of individual policy changes.

Next compare food access, interrupted carts and unmet portions by district, and trace household savings into consumption and investment. Repeat with different starts including cash-poor towns, closed routes and active weekly zoning.

## Regional strategy follow-up | December 30, 2026

The same six villages ran for 20 years with weekly development off. The baseline is the earlier corrected run. Strategy retains the original voluntary aid setting (off). The third column enables mutual aid in all six towns with the final donor and recipient checks. These are matched scenarios on one seed. They do not isolate the individual effects of military, trade and alliance decisions.

| Measure | Baseline | Strategy | Strategy with aid |
| --- | ---: | ---: | ---: |
| End residents | 163 | 158 | 161 |
| End treasury crowns | 56,676 | 33,692 | 3,619 |
| Largest treasury share | 95.0% | 91.7% | 24.7% |
| Completed shipments | 23,353 | 18,768 | 19,283 |
| Raids | 18,224 | 6,448 | 6,577 |
| Stolen units | 54,688 | 19,908 | 19,846 |
| Campaign wins / defeats | 1 / 3,095 | 1,318 / 0 | 1,399 / 0 |
| Wounds | 3,101 | 642 | 646 |
| Alliance formations / endings | 19 / 4 | 164 / 159 | 198 / 193 |
| End alliances | 15 | 5 | 5 |
| Food shortfall samples | 25,604 | 7,278 | 7,290 |
| Employment below 75% | 34,563 | 39,443 | 39,519 |
| Simulation seconds | 249.9 | 253.9 | 217.3 |

Every run had two clashes and one peace agreement with 256 extensions. No sampled treasury arrears or formal household hardship appeared. Overlapping builds and tests affect wall time. Each follow-up completed all save checks. The final aid trial recorded 3,468 patrols and 37,640 crowns in balanced grants.

**Recovery limits.** With the initial aid rules, grants totaled 168,832 and ending cash was 3,948 crowns. Protecting donors alone reduced grants to 76,267 and left 3,514 crowns. Requiring a recipient financing gap kept 30,079 crowns through year ten compared with 3,940 under donor protection alone. By year 20 the six balances were 894, 583, 551, 500, 524 and 567. The smaller gap between treasuries reflects widespread low reserves. Aid includes household payments, so public balances alone cannot measure total wealth.

**Next review.** Trace recurring operating income, purchases, household transfers and hiring before expanding relief. Measure usable freight and wages alongside load counts. Test different seeds, specialties and leadership. Perfect knowledge of current danger lets delegated forces avoid all losing attacks in this fixture. Assess scouting uncertainty and longer commitments to reduce alliance turnover while preserving the separate peace vote.

## Original experiment proposal

Prioritize campaign decisions. A force wins when twice its strength reaches route risk. Record the force and risk at dispatch and arrival, track repeated failures by route, and test regrouping or requesting allied support before retrying. Compare losses, shipments, food shortfalls and treasury concentration against this baseline. The trial alone cannot attribute economic differences to raids. Repeat across seeds and rotate map roles before adjusting economy-wide rates. Profile the weekly growth case separately before extending it to 20 years.
