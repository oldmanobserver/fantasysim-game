# Lantern Street in Alder Vale

Press **L** in the overhead view or choose **City > Streets & food**. Pick a category on the left. The middle shows the controls and the right shows current conditions, advice and any change awaiting confirmation. **Inspect map** lets you select a site safely. Choose **Back to controls** to manage it.

Use **Tab** or **Shift+Tab** to browse, **Enter** to choose and **Esc** to cancel a proposal or return from the map. **L** exits. Receipt search uses its own text controls. Choosing another page discards an unapplied change.

The same city keeps running across all four levels. Space pauses, T cycles speed and each tick advances two minutes. Undo rewinds the whole city to the edit. F5 and Insert use a fresh Meadow-v16 slot.

## A market you can build

1. Drag a straight stretch of existing surface road with **Market road**. Keep both ends free for through traffic. Add a parallel road around the block so freight has another route.
2. Select the section and compare 08:00, 10:00 and 20:00. **Live** returns to the current schedule. Time keeps advancing during comparisons unless paused. The comparison shows the layout with current stock.
3. Widen from 14 to 16 or 18 metres. The first widening needs one empty side tile. Narrow to 14 to release it. Protect frontage protects the section and attached entrances. Unlock and return it to Ordinary road before erasing it.
4. Watch the first marked stretch at 08:58. One mill wagon breaks down once per city. **Send repair crew** starts a 24-minute repair. Four units of flour travel on foot to a connected shop. At 09:00 the street admits stalls and closes to carts. Residents can walk through. Visiting vendors sell from stock as residents pass.
5. Solve a closure by building a bypass or waiting for the stalls to clear after 18:00. A broken wagon still needs repair. Music takes over at 20:00. Founding Day reserves the street for an hour. Emergency stays active until End override. These events affect all marked sections.

**Plan paving** lets you drag along a road and review the stone and crew cost before committing. Use **Apply** to start or **Cancel** to leave the road alone. Once paving starts, cancellation returns unused stone and leaves the completed sections in place. Crew fees are final.

## Food supply

**Homes short now** counts homes without enough portions in their pantry. **Missed last meal** counts people who actually went without. Check for residents bringing food home before increasing purchases. Use **Next home needing food** or **Find past missed meals** to visit households. The inspector shows pantry stock and the local supply problem.

**Local only** stops purchases. **Limited imports** covers up to 24 portions for at most 48 crowns per cycle. **Emergency imports** covers up to 96 for at most 192 crowns. Choose a policy and review the cost on the right. **Apply** changes the standing order. Every 3 hours and 12 minutes, after a meal, staffed markets can buy the shortfall for the following meal. The limit covers the town. An order requires accessible markets and households still collect by road. [More on deliveries](Alder-Vale.md#feed-the-neighborhood).

## Follow a shipment

Player-created regional settlements use **Trade > Regional map** for connections and assistance. Open **Freight records** to investigate routes and delays. The following customs instructions apply to Copperdeep scenarios.


Choose distinct road tiles for **Set gate** and **Set depot**. Leave a spare resident in the gate district to inspect cargo. Use **Choose shop** on a completed Commerce building with a worker. Select **Dispatch tools**, review the route and choose **Apply**. **Find cargo** centres on the porter or wagon. A broken route holds the load until reconnected. If a shop closes, select a new shop for the remaining crates.

Mira brings 12 crates from Copperdeep. The bridge guild receives 2 crowns. The 300-crown valuation at 5% gives 15 duty, less 6 under the Oak rebate. The city receives 9. Review border and rebate changes in Trade, then choose **Apply**. Search receipts by Mira, Copperdeep, gate number, E1 or Oak. Scroll with Up and Down, then press Enter or Esc.

Four crates remain in storage. Porters deliver two lots of four for 200 crowns. Mira buys 50 crowns of cloth and returns home. One wagon can be active at a time. The trade ledger is separate from household food.

**Buy forge** on completed Industry pays the smith 600 and assumes 90 debt. A worker completes the outstanding 25-crown order. **Sell forge** transfers the business to the apprentice for 600 with a continuing supply obligation. The city has one forge contract in this build.

## Diagnose an outage

Open **Utilities > Choose a road**, select the road and choose **Manage utilities**. Compare the installed equipment in the middle with district totals on the right. **Install well** provides water and mana. **Add drain** provides sanitation. Review each proposed change and choose **Apply**. On an existing well, **Block water** tests a water interruption. Storms are optional and off by default. A storm interrupts generation for three ticks per 120 when enabled.

A well generates 100 mana but the conduit carries 30. A clinic needs 12, an open freight lift 15 including safe descent, and a marked lamp 10. The seven-unit shortfall dims the lamp first. Choose **Widen** to add 30 capacity or **Use oil** to reduce lamp demand. A charged 21-unit store can cover that shortage for three ticks. Charge it from surplus before removing the extra capacity.

## Verification

Run `cargo test --locked -p observer-preview --lib lantern -- --include-ignored` for the focused checks and three sizes of screen captures in target/lantern-review. For the wider city trial, run scripts/Verify.ps1 and inspect lantern-check.json and the four lantern_*.png files in the new target/reviews directory. The source of the populated captures is sim/src/meadow/lantern_trial.rs. Timing covers 96 simulation ticks at 256, 1,000 and 10,000 residents. Added streets use completed plots and local job markets. The same cross-border order runs at each size. The test checks detour, return, recipients, fees, food conservation and equality after reloading at payment. It excludes setup, rendering and save time. The separate restore time includes validation and network reconstruction. These measurements do not establish a supported city size.

## R16 emergency service

Managed freight lifts charge five crowns to start and hold five mana for a safe descent separate from ten drive mana. After an outage check L > Utilities for the landing and rearm status. A closed market can be bypassed or repaired and allowed to pack down.
