# Simulation Design Document

**Fantasy Observer  |  A Fantasy City Builder  •  v0.1  •  December 18, 2026**  
Design baseline • GDD v0.2 Review 46 and TDD v0.1 revision 2. Trial values require validation.

**Approved direction • Review 46**  |  Observer Engine uses Rust and wgpu. Windows desktop first. Phase G tests the procedural asset pipeline and stylized, hand-painted fantasy look before the first playable village. Browser delivery through WebAssembly and WebGPU depends on G12. This revision covers design only.

**02 of 04  /  SDD**  
The Data Architecture Document defines the records. This document defines when they change, who wins competing requests and how the player can explain the result. Proposed coefficients and review intervals are starting values for paper tests.

## 1. Simulation contract

1. Observation, favorites and rendering quality cannot change economic, biological or combat outcomes.
2. Time, location, legal authority, physical capacity and available stock constrain all actors, including governors.
3. A reservation removes availability without consuming anything. A transfer changes location or ownership once. A failed attempt leaves a reason and a recovery path.
4. People choose using their available knowledge. A player observing the truth can still be waiting for an official report.
5. Significant events preserve causes. An explanation can distinguish an observed obstruction from an inferred motive.
6. Ordinary play remains viable with war, personal exploration and optional disasters disabled.

## 2. The clock and order of resolution

World time uses 360 days per year, 30 per month and 24 hours per day. The calendar's display name is independent of elapsed time. A trial day of 120 real seconds makes one simulated hour five real seconds. Timed interventions therefore need pause, advance warnings and automatic interruption options.

| Phase | Action at the same instant | Illustration at 09:00 |
| --- | --- | --- |
| 1. Settle elapsed time | Close production, consumption and movement up to the boundary. | The cart that completed its crossing by 09:00 exits. |
| 2. Effective changes | Activate closures, hazards, treaty changes and expirations. | Market hours begin and the freight restriction activates. |
| 3. Resolve existing promises | Preserve legal admissions and settle safe arrivals, handoffs and interrupted work. | A broken wagon retains its bay. Porters finish accepted deliveries. |
| 4. Evaluate requests | Check new arrivals, actions and proposals against dated authority and remaining capacity. | An approaching freight wagon receives a depot alternative. |
| 5. Allocate and commit | Resolve conflicts in stable order and publish linked changes together. | Reserve a depot slot and redirect the right wagon. |
| 6. Report | Record causes, update thresholds, evaluate objectives and interruption rules. | Show affected freight and available market pitches. |

A catastrophic safety closure can override earlier admission. A normal schedule change allows safe clearance. Equal requests use safety priority, valid bookings, waiting age and stable identity. Within a priority class, age limits repeated overtaking. If no safe movement is possible, identify the blocked resource and pause only the affected activity.

### SIM01 • When to wake a system

| Work | Candidate scheduling rule | Trigger for earlier review |
| --- | --- | --- |
| Gate, combat, crowd, loading | Exact service completion or local conflict step | New conflict, incident, staff or priority change |
| Travel | Entry, constraint boundary, transfer, arrival | Affected link or traveler changes |
| Utilities and food | Integrate constant rates until next threshold | Demand, storage, topology or supply change |
| Household | Wake, planned departure, meal, shift end or urgent need | Loss of care, shelter, income or route |
| Business | Batch completion and staggered daily planning | Input failure, price shock, vacancy or purchase |
| Farms and ecology | Daily conditions and seasonal milestones | Frost, irrigation, disease or harvest opportunity |
| Government | Fiscal close, mandate change or scheduled review | Crisis, spending cap or treaty deadline |

Resolve an activity only across an interval with unchanged relevant inputs. Before skipping seven days, calculate the first possible exhaustion or arrival. A pantry with 42 meals and six meals used daily interrupts after seven days at the latest. An earlier delivery divides that interval. Store fractional work so repeatedly pausing produces the same total.

### SIM02 • Acceleration and distant activity

Save a pre-advance checkpoint. Find the nearest binding event, requested stop or threshold. Advance compatible work to it. Resolve the boundary, test stop preferences and repeat. Report actual elapsed time, including early stops. Preserve individual identity, whereabouts, booked capacity and obligations while aggregating harmless routine work. A crowded distant gate promotes itself to detailed processing. Following it only changes presentation.

Historical generation may use broad development estimates before a playable starting date. Once an active settlement exists, a time jump cannot silently replace families, reset debt or substitute an invented timeline. Compare identical inputs at normal speed, accelerated speed and after loading halfway through.

## 3. Citizens and development

### SIM03 • Household choices

Exclude illegal, physically inaccessible and undersized homes. Compare expected travel, affordability, service access, environment and family ties among feasible alternatives. Normalize each component to 0–100 using fixed standards for the household so adding an irrelevant offer does not reorder existing choices.

| Component | Trial weight | Home above forge | Home near orchard |
| --- | ---: | ---: | ---: |
| Affordability | 35% | 60 | 90 |
| Travel convenience | 25% | 95 | 45 |
| Essential services | 20% | 80 | 70 |
| Habitat comfort | 10% | 40 | 95 |
| Kin nearby | 10% | 70 | 50 |
| Weighted result | 100% | 71.75 | 71.25 |

For first placement the forge wins narrowly. An orchard household already settled stays put under a trial five-point moving threshold. Involuntary loss of shelter bypasses that threshold. A preference applies when ranking competing applicants for a site. A strict rule changes eligibility. Neither changes a person's ancestry or expels a current tenant.

A worker compares expected net pay after commuting and care costs with shift compatibility, satisfaction, safety and training opportunity. Reserve travel time and replace the old assignment only upon acceptance. Adult retraining consumes time. A governor appointed from a bakery leaves a real staffing gap. A child cannot occupy a full working shift while attending school.

### SIM04 • Development and site matching

1. Match reachable and affordable vacancies before proposing construction. Distinguish households seeking shelter from buyers able to finance a tenancy.
2. Subtract only committed capacity matched to suitable applicants. Ten households, two matched vacancies and four matched planned units leave four unmet requests.
3. Developers assess eligible plots using projected revenue less wages, delivered inputs, rent, financing, tax and maintenance. Display sensitivity to delayed opening and weak demand.
4. Competing applicants submit ranked choices. Each site tentatively retains its best eligible request under its policy. Rejected applicants try their next choice. Freeze accepted matches at the review boundary and reserve both sides together.
5. Fund construction phases. Request actual labor and materials. On safe completion recheck entrances before opening each unit. A failed inspection retains the obstruction and an expiry policy.
6. Reopen failed assignments once. A restored project must obtain fresh matches if prior households found somewhere else.

**Decline test.** Short supply causes delayed output before permanent closure. A seasonal shop retains a lease. A chronically insolvent tenant may vacate. Reoccupation can preserve the building. Mark acquisition and clearance as separate decisions.

## 4. Production, movement and prices

### SIM05 • Work and inventory

For each recipe, determine complete batches supported by labor, ingredients, equipment, utilities and output storage. The smallest count constrains the next run. Timing, in-progress work and unused ingredients persist. Never sell the expected output of an unfinished batch as present inventory.

**Bakery trial.** A batch requires four flour, two labor-hours and one fuel, producing eight loaves. Available supplies are 20 flour, six labor-hours, five fuel and room for 32 loaves. Respective capacities are five, three, five and four batches. Produce 24 loaves, consume twelve flour and three fuel. If two labor-hours are lost to a detour, output falls to sixteen. More flour cannot repair this shortage.

Usable food coverage divides accessible unreserved edible stock by expected consumption in compatible units. Exclude stock spoiled before use, protected seed, isolated stores and pending shipments. With variable expiry, advance through lots by earliest expiry to find the first short day. Report expected imports separately. If demand is zero, display no current demand.

### SIM06 • Price discovery and fiscal rules

Private sellers form a target from replacement cost, expected shortage, competition, stock age and margin. For the initial test move one quarter toward the target each daily review, capped at a 10% change per review. With a current price of 10 and target of 16, the uncapped change is 1.50 and the cap limits tomorrow's price to 11. Existing fixed-price agreements retain their terms. Emergency rationing and public pricing use explicit policies.

The treasury distinguishes available cash, holds, expected receipts and liabilities. Funding a road holds its authorized amount. Pay wages for completed work and release unspent balances on cancellation. Selling the same excavated stone twice must fail. Consolidate transfers between government levels only in the total view.

### SIM07 • Route choice

Test physical, legal and knowledge constraints before cost comparison. Include access walks, opening windows, queue forecasts, transfers and return loads. Convert time and risk to equivalent costs appropriate to the traveler. Show raw components to the player.

| Route | Time including wait | Fees | Expected loss | Total at 0.1 crown per minute |
| --- | ---: | ---: | ---: | ---: |
| East Gate | 30 min | 11 | 1 | 15 |
| South Gate | 65 min | 9 | 1 | 16.5 |
| East Gate after delay | 60 min | 11 | 1 | 18 |

A fresh departure prefers South Gate after the delay. A wagon that already paid the bridge toll compares remaining costs only. Before rerouting, evaluate whether the saving exceeds the actual cost of abandoning its place. A physically impassable link requires a new plan regardless of preference.

A gate with two operating bays and six-minute inspections can complete at most twenty standard inspections an hour when continuously supplied. Twelve equal wagons arriving together finish in six waves. The last begins after thirty minutes and leaves after thirty-six. A blocked exit or missing guard lowers throughput. Queue order and remaining work survive a save.

### SIM08 • Customs and ownership

Assess an entering wagon once per jurisdiction, entry episode, levy and consignment. Verify declared pieces, assessed value, treaty eligibility and named beneficiary. Twelve crates worth 25 crowns each yield 300 assessed value. Five percent is 15. A 40% credit removes six. Merchant pays nine to the city and a separate two to the bridge guild. Payment and receipt share one settlement. An unpaid wagon may wait, withdraw or enter approved bonded custody.

After closure, deposit twelve crates. Reserve eight for a shop. Four remain free. At dispatch eight transfer to porters. At acceptance the shop receives eight and the contract determines title. The inspection itself never grants title. Verify the same balances from every intermediate save.

## 5. Environment and public services

### SIM09 • Water, terrain and ecology

A reservoir starts with 1,000 volume units, receives 120 and releases 80 downstream. Withdrawals use 30 and evaporation takes ten. It closes with 1,000. The downstream 80 are either in transit or received once. Track contaminant mass separately. A depleted aquifer constrains wells even if citywide stock looks generous.

On excavation remove measured material and record recoverable stone, fill and spoil. Update supports and drainage before reopening access. A blocked cell halts affected crews. Repeated lawful travel wears vegetation faster than it recovers. Trial a low threshold for showing flattened grass and a higher sustained threshold for recommending a path. Use a lower retirement threshold to avoid daily flicker. Only adopted paths provide formal road frontage.

### SIM10 • Utilities and response

Allocate service through actual connected capacity. Prioritize life safety, essential care, existing occupied transport and contracted loads under explicit policy. Divide equal-priority shortfalls proportionally with a stable rule for remainders. A supply of 100 behind a conduit of 30 still leaves seven unmet when the clinic requests twelve, lift fifteen and lamps ten. A usable store of 21 can cover the difference for three intervals with sufficient discharge. Reserve safe descent before admitting another rider.

Hazards use independent enabled states, frequency and severity. Weather may change risk only within an enabled category. Sample the next exposure against simulated time and preserve it through saves. An outbreak, fire or flood creates real destination, labor and route demand. When an emergency ends, apply the schedule currently in effect.

## 6. Adventure, institutions and continuity

### SIM11 • Research and autonomous parties

Turn successful practice, observations and instruction into dated evidence for a technique. Allocate funded study across selected priorities. Unrelated work still generates experience. Distinguish discovery, mastery, supply and adoption. A foreign engineer may teach a technique before the city can buy its materials.

A breach changes connectivity first. Then crews report what they observed. Volunteers evaluate the offered reward, supplies, role coverage and risk. At each encounter resolve movement, protection, actions, injuries and retreat against the same world clock. Retreat occurs when remaining provisions cannot cover return plus reserve, safe passage is failing or expected losses exceed party tolerance. Residents can sponsor rescue. With hostile encounters off, retain archaeology, survey and salvage.

### SIM12 • Government and historical events

Recheck the issuing office and spending cap when a delegated contract becomes binding. Existing lawful commitments survive a new ruler. Treaty changes apply from their effective boundary. A disputed obligation references the signed version. Witnesses and institutions transmit grievances. A later reconciliation changes influence while preserving the historical cause.

At death place disputed assets in a pending estate and provide dependent care. For the three-day trial window, a revival must complete before the expiry instant. At expiry the estate proceeds once. A prior valid revival restores the same identity. Expose the exact deadline before committing a cleric.

A triggered scenario records the interval that created each delayed action. The Last Ferry awards success after 90 continuous days of food access on both banks. An interruption invalidates the earlier timer and starts a fresh interval only after recovery. Apply access changes before checking the award at the same instant.

### SIM13 • Procedural generation and headless equivalence

The Rust simulation owns physical space, growth, construction, materials and time. The wgpu renderer consumes snapshots and produces visible variants. A headless world validates the same placement and transport rules without creating a texture or drawing a frame.

| Event | Simulation decision | Presentation response |
| --- | --- | --- |
| New cottage | Fix plot, dimensions, occupied volume, entrances, material obligations and compatible recipe. | Generate walls, roof, painted materials and optional decoration. |
| Tree matures | Recalculate trunk bounds, health and platform capacity on a scheduled growth event. | Update branches and foliage. Wind motion cannot change load limits. |
| Market opens | Resolve closures, staff, available stock and pitches. | Show stalls and display goods derived from available quantities. |
| Fire or renovation | Record affected units, remaining integrity and authorized repair work. | Display damage or dated replacement components. |
| Camera follows a traveler | Keep the same progress and bookings. | Refine mesh and animation, keeping rider and cart on their existing paths. |

Use independent random sequences for placement, architecture, decoration and economic decisions. Lock a chosen entrance before generating optional details. A failed decorative choice falls back to another permitted variant without drawing from a gameplay sequence. If no functional layout fits, show the violated constraint before a build order is accepted.

**Worked test.** In G10 select one windmill and freeze its simulated work interval. Compare the same interval headlessly, overhead and at street level. Blades may interpolate between states. Each run must settle the same work. A decorative demonstration mill has no production entitlement. Repeat the G11 density trial with and without extra visible cottages while holding simulated demand constant. G12 compares committed facts for any supported browser simulation. A viewer has read-only access.

**Failure rule.** During slow generation, hold the camera at verified ground or show a coarse proxy. Do not change wages, deliveries, road permissions or daylight to conceal a delayed frame. Report simulated time and frame time separately.

## 7. Calibration and checks

| Test | Change one factor | Required observation |
| --- | --- | --- |
| Household stability | Reverse the order of equivalent offers | Same tie outcome, no unnecessary move |
| Forge | Block Borin's stair and deliver more iron | Staff remains limiting |
| Market street | Shift a delivery from 08:59 to 09:00 | Only eligible admission before closure, with safe clearance |
| Gate retry | Reload after payment | Eleven total fees and one receipt per levy |
| Offscreen consistency | Follow a caravan in only one run | Same authoritative outcomes |
| Historical advance | Stop at a wedding or storage shortfall | Exact interruption with an elapsed-only report |
| Agency | Disable warfare and avoid ruler exploration | Housing, commerce and civilian advancement remain viable |

Tune one parameter family at a time. Record waiting distributions, abandonment, displaced residents, food-short days, alternate route usage and price swings. If a change improves average commerce while stranding an isolated district, show both outcomes before accepting it. The first review should compare a normal village, a stacked settlement and the same market under stress.
