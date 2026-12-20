# The Breach in Alder Vale

Start Play.cmd. The map opens empty and paused. Place a complete castle from the surface palette just below Clinic and School. Press **C** for Expedition and Defense or **L** for Lantern Street. F5 and F9 share a fresh Meadow-v10 slot.

## Choose a castle

| Key | Building | What happens when staffed |
|---|---|---|
| 9 | Keep, 3×3 | One local worker patrols the roads and provides +2 defense. Inspect the Keep and choose Follow patrol. |
| 0 | Refuge, 5×5 | Two local workers open 24 extra shelter places for the connected district. |
| K | Citadel, 7×7 | Three local workers pack one supply crate every eight ticks, up to six. Defenders use local crates before their reserves. |

Click the **centre** of the site. Green shows a valid footprint, red marks a conflict and gold shows the entrance. You can place a castle over a mix of undeveloped zones. Roads, started projects, protected land and occupied properties stay intact. Each gesture places one castle.

Connect an ordinary road along an edge and run time. Construction takes four ticks with access. The city uses recovered stone first and fills any shortfall from local Free Build supplies. Walls, rooms and upper floors are automatic. F10 shows upper rooms and F6 returns to the exterior.

Use **I** to inspect the site. The panel identifies access, assigned residents and current service. Households must be connected. Existing civilian jobs take priority. Disconnect the road and watch the staff disperse, then reconnect it to restore service. **X** removes the entire castle and returns its recovered stone. Undo restores the previous map and clock.

## Discover a cavern

1. In regular Free Build, switch to F7 and place mine stairs where there is room to excavate nearby.
2. Press C, choose **Expedition**, select **Survey stair**, and click the underground stair. The survey marks a fissure. Exit with C. **Dig** from the stair through the marker and let time run.
3. In Expedition choose **Sponsor party**, then **Follow party**. Linn and Oren choose their own actions. Resume time to travel. Leave the panel, switch levels or keep building while they explore. Click their status beside the Expeditions button and choose Follow party to return.
4. **Offer recall** asks them to return. If stranded, pause, restore the connection and select **Rescue party**. Four unique mine cells grant one extra ration per contract, up to three.

Threats start **off**. The peaceful expedition can recover the relic. With threats on, the default order is retreat at 50 morale. **Risk policy** changes the standing order before sponsorship. Holding ground can kill the scout. Healing at camp takes 12 ticks or four with a connected, staffed and supplied clinic. **Field care** spends two rations for immediate care.

**Study healing** trains a cleric and builds essence over 15 ticks. Revival needs eight essence and the body back at camp within 36 ticks of death, including the final tick. Otherwise the estate passes 40 crowns to Nia. A paid estate closes revival permanently. This build models one guild contract at a time and one surveyed seam per city.

## Run an evacuation

With a staffed castle, a connected road network and at least two additional residents, open **C → Defense → Start response**. The town can select a refuge, rally and supply post itself and start evacuation. A Refuge is preferred for shelter, a Keep for rally and a Citadel for the post. Castle staff remain at their posts. Threats start off, so this runs a peaceful rescue drill.

You can also mark your own rally and refuge roads before starting, then choose **Evacuate**. For a separate supply cart, set a post on a different road from the rally and use **Send cart**. The cart carries six supplies and yields to evacuees. The commander organizes movement, escort and retreat. **Stand down** releases the roster for civilian life.

The refuge road provides eight basic places. Each staffed Refuge on its network adds 24. A response consumes one supply every four ticks. A Citadel can replenish those supplies while the city runs. Capacity and blocked routes affect the queue. Use **Threats** to choose an armed response before starting. The same switch affects expeditions.

## Review evidence

Run scripts/Verify.ps1. In the latest target/reviews folder, inspect breach-check.json, report.json and the five breach_*.png images. The automated town is assembled through city edits. The game has no alternate castle start. The tests compare peaceful play and threats at the same site, reload during the encounter, keep building off camera, check the gate queue and exercise both outcomes at the revival deadline.

This milestone models a local response, a single cave habitat and a small guild. Defense uses an abstract pressure score and dedicated supplies. The castle types, staffing levels and control labels remain open for playtesting.
