# A continuous world • V–AE

[Phase commits, verification and remaining work](ContinuityReview.md)

Continue [regional checks for phases 26–52](Regions.md) and [the open work from phases 53–174](LivingWorld.md). The numbers below set the proposed order. Each row stays open until every applicable column passes with linked evidence and its remaining checks are resolved. Record exceptions individually, with a reason and owner approval. Keep failed checks visible. A build or a screenshot alone cannot close a row.

**I** tracks implementation. **T** tracks automated checks. **G** tracks an integrated playthrough on the release build. **V** tracks visual review with the owner. Partial means evidence covers only part of the requirement. Pending means no accepted result is recorded here. Record the build, setup, actions, expected and observed results, and evidence for each changed marker. Reopen affected checks after regressions.

| Phase | What must work in play | I | T | G | V |
|---|---|---|---|---|---|
| 175 · V Local response | [Follow a responder](#local-response) from recall to release with a single identity and no placeholder troops. | Partial | Partial | Partial | Pending |
| 176 · V Actor audit | Reconcile border columns, expeditions, freight, keep shifts, vendors, spectators and both teams with named people. Remove a worker and check the vacancy in every camera. | Partial | Partial | Pending | Pending |
| 177 · V Accounts | Follow wages, taxes, fares, gifts and arrears through both accounts. Interrupt a service, reload and prove no duplicate payment or coverage. | Partial | Partial | Pending | Pending |
| 178 · W Proportions | Measure reach, headroom, seats, beds, stairs and doors for all eight peoples across generated homes and workplaces. Walk the smallest and largest plans. | Partial | Partial | Pending | Pending |
| 179 · W Occupancy | Follow an overcrowded household through temporary bedding, morale loss, expansion or relocation and recovery. Verify every floor in House Walk. | Partial | Partial | Pending | Pending |
| 180 · W Public buildings | Trace queues, concession stock, team lockers, seats and carriage parking at both Skyball venues. Block an exit and verify evacuation. | Partial | Partial | Pending | Pending |
| 181 · X Ranch | Breed and train a horse on a mixed farm. Remove fodder or labour and observe the delayed sale and care costs. | Partial | Partial | Pending | Pending |
| 182 · X Manufacture | Trace timber, iron, leather and labour through a wagon and coach order. Track the same vehicle through delivery, repair and salvage. | Partial | Partial | Pending | Pending |
| 183 · X Supply | Interrupt cloth, tools and building inputs. Check household fitting, repair orders, substitutions, spoilage and refunds. | Partial | Partial | Pending | Pending |
| 184 · Y Tenancy | Run independent shops on separate floors with distinct staff, stock, access, rent and deposits. Vacate one without shutting its neighbour. | Partial | Partial | Pending | Pending |
| 185 · Y Insolvency | Default on a lease, resolve arrears and return unencumbered goods. Reopen under a new operator with no duplicated claims. | Partial | Partial | Pending | Pending |
| 186 · Y Enterprise | Transfer a working family business with its orders, debts, leases, horses and titled vehicles. Reconcile every owner before and after reload. | Partial | Partial | Pending | Pending |
| 187 · Z Childhood | Follow care, learning and apprenticeship through a caregiver shortage. Check attendance, skills and lost work time. | Partial | Partial | Pending | Pending |
| 188 · Z Succession | Follow a death, competing heirs and an estate without heirs. Settle wages and debts once and keep the successor operating. | Partial | Partial | Pending | Pending |
| 189 · Z Memory | Trace family ties, cultural practices and ownership across three generations, migration and a century of archived events. | Partial | Partial | Pending | Pending |
| 190 · AA Road | Dispatch a passenger coach and loaded trade wagon with real drivers and teams. Check harness fit, seating, breaks, breakdowns and return pay. | Partial | Partial | Pending | Pending |
| 191 · AA Water | Staff a vessel and both docks. Follow passengers and freight through loading, delays, crew changes, unloading and return. | Partial | Partial | Pending | Pending |
| 192 · AA Transfers | Break a road-to-river connection mid-trip. Reconcile custody, storage fees, refunds and rerouting after reload. | Partial | Partial | Pending | Pending |
| 193 · AB Founding | Compare all founding scenarios and all peoples. Send a descendant from a settled town, deduct actual resources and handle an aborted departure. | Partial | Partial | Pending | Pending |
| 194 · AB Trade | Require three towns to bid from real stock and capacity. Lose the exporting ranch and verify the shortage reaches customers. | Partial | Partial | Pending | Pending |
| 195 · AB Continuity | Run the same winter blockade while viewing each town. Compare shortages, aid, evacuation, resettlement and recovery. | Partial | Partial | Pending | Pending |
| 196 · AC Land | Compare independent founding on contrasting terrain and weather seeds. Record reachable water, forage, fish, pasture, wood and local survival choices. | Partial | Partial | Pending | Pending |
| 197 · AC Depletion | Overgraze and overharvest, then rest land. Reconcile finite yields and regeneration with household consumption. | Partial | Partial | Pending | Pending |
| 198 · AC Winter | Lose stored food and fuel, cut the route and test rationing, repairs, relocation or failure without emergency gifts. | Partial | Partial | Pending | Pending |
| 199 · AD Scale | Measure frame time, simulation latency, memory and save size in a camp, city and region against the published baseline. | Partial | Partial | Partial | Pending |
| 200 · AD Replay | Repeat with distant towns, camera changes, acceleration and reloads. Compare identities, balances and state at the same tick. | Partial | Partial | Partial | Pending |
| 201 · AD Long runs | Run a century with interrupted saves. Verify bounded history, recoverable errors and ownership continuity. | Partial | Partial | Pending | Pending |
| 202 · AE Discovery | Reach every visit from the menu by keyboard and mouse at 720p and 4K. Preserve the active town and return camera. | Partial | Partial | Partial | Pending |
| 203 · AE Explanation | Trace an idle wagon from inspection to the exact missing worker, component or debt and back. Check journals and regional search agree. | Partial | Partial | Pending | Pending |
| 204 · AE Acceptance | Replay the family journey below in the installed Windows build. Review every unresolved exception before sign-off. | Partial | Partial | Partial | Pending |

## Local response

Start **Night Watch**. The scheduled keep worker and the district responders are separate jobs. In Defense choose distinct rally and refuge roads on the connected street. Start response. Select a blue-shield resident, open their journal, follow to the rally, save, reload, call reserves and stand down. Check the same person resumes ordinary life. Repeat with a blocked road and an absent worker. Check shield placement, walking, first-person visibility, overhead picking and crowded formations at several zooms. The red flag denotes threat pressure. An expedition flag denotes party state. Neither implies a known headcount.

Automated coverage in `responders_remain_selectable_residents_across_reload` checks one guard in the rendered selection list over twelve steps after restore and checks selection and release. `drill_cannot_muster_absent_residents` checks absence during recruitment and reinforcement. Still verify screen-space picking, reserve travel, simultaneous work and pay, and all eight body types. The Windows release probe opens Night Watch, starts a response, advances twelve steps and reloads. It selects a responder by identity, checks for one rendered selection target, captures the scene and verifies that standing down retains the selection. The 720p frame shows a Defense drill alert and a shield seen edge-on. The rally flag obscures a second resident from this angle. Visual acceptance remains open.

At 21:00 the old guard route and new keep waypoint diverged. The save validator correctly detected the discrepancy. The keep now plans its next step against the updated waypoint. The regression test `drill_round_trip` saves and reloads all 48 steps and compares the encoded bytes after each restore.

## Regional actor audit

The previous border renderer drew a mounted driver per unit of strength. The simulation has a route, progress, strength, provisions and blockage state but no roster in that record. A single moving standard now shows the column and its blockage state. Phase 176 still needs named assignments, proof of absence at home, travel, supply consumption and return. Check each journey in `view/regions.rs` against its passenger and driver records. Keep unknown identities visible as unresolved work.

## Family journey

Start without a supplying town. Record the founding manifest and what the family gathers, grows and buys. Breed a horse and commission a wagon from traceable inputs. Transfer the enterprise to a descendant who sponsors a second settlement. Break the road in winter, follow a delayed shipment, recover the route and reconcile the payment. Reload at each transfer. Compare both towns while observing a third. A century later the journal should still identify the builder, heirs, debts and final disposition of the wagon.

Proposed demonstrations, pending implementation, include The Family Business, Market Street, The Coachbuilder, The Horse Ranch, The River Port, The Broken Supply Chain, The Hard Winter, The New Frontier, Three Towns, A Century of Change, The Metropolis and The Living Kingdom.
