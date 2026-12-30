# The Breach in Alder Vale

Start Play.cmd. The map opens empty and paused. Place a complete castle from Civic on the surface. Press **C** for Expedition and Defense or **L** for Lantern Street. F5 and Insert share a fresh Meadow-v16 slot.

## Choose a castle

| Key | Building | What happens when staffed |
|---|---|---|
| 9 | Keep, 3×3 | One local worker patrols the roads and provides +2 defense. Inspect the Keep and choose Follow patrol. |
| 0 | Refuge, 5×5 | Two local workers open at least 24 extra shelter places for the connected district. |
| K | Citadel, 7×7 | Three local workers normally pack one supply crate every eight ticks, up to six. Defenders use local crates before their reserves. |

Click the **centre** of the site. Green shows a valid footprint, red marks a conflict and gold shows the entrance. You can place a castle over a mix of undeveloped zones. Roads, started projects, protected land and occupied properties stay intact. Each gesture places one castle.

Connect an ordinary road along an edge and run time. Construction takes four ticks with access. The city uses recovered stone first and fills any shortfall from local Free Build supplies. Walls, rooms and upper floors are automatic. F10 shows upper rooms and F6 returns to the exterior.

Use **I** to inspect the site. The panel identifies access, assigned residents and current service. Households must be connected. Existing civilian jobs take priority. Disconnect the road and watch the staff disperse, then reconnect it to restore service. **X** removes the entire castle and returns its recovered stone. Undo restores the previous map and clock.

## Castle specialties

Architecture changes how a fully staffed castle serves its connected road district. Inspect the building to see its current bonus. Losing staff pauses the specialty. Stored crates and partial progress survive a staffing interruption.

| Architecture | Keep | Refuge | Citadel |
|---|---|---|---|
| Human | Faster patrols | At least 30 shelter places | Faster crate production |
| Dwarven | Stronger defense | Less initial pressure in disaster drills | Larger supply store |
| Elven | Early warning reduces initial pressure | Faster recovery during drills | Magical wards strengthen barricades |
| Multicultural | Coordinated defense | More shelter places | Faster packing |

When multiple castles offer the same response bonus, the strongest connected one applies. Defense and specialist improvements together contribute at most 35% extra effort. Each Refuge supplies its own beds and each Citadel stores its own crates.

## Discover a cavern

1. In regular Free Build, switch to F7 and place mine stairs where there is room to excavate nearby.
2. Press C, choose **Expedition**, select **Survey stair**, and click the underground stair. The survey marks a fissure. Exit with C. **Dig** from the stair through the marker and let time run.
3. In Expedition choose **Sponsor party**, then **Follow party**. Linn and Oren choose their own actions. Resume time to travel. Leave the panel, switch levels or keep building while they explore. Click their status beside the Expeditions button and choose Follow party to return.
4. **Offer recall** asks them to return. If stranded, pause, restore the connection and select **Rescue party**. Four unique mine cells grant one extra ration per contract, up to three.

Threats start **off**. The peaceful expedition can recover the relic. Returning with it publishes eight points of civic research once. Sponsorship costs 20 crowns for supplies plus a one-time 40-crown purse for Linn. Clear overdue bills before posting a contract. With threats on, the default order is retreat at 50 morale. **Risk policy** changes the standing order before sponsorship. Holding ground can kill the scout. Healing at camp takes 12 ticks or four with a connected, staffed and supplied clinic. **Field care** spends two rations for immediate care.

**Study healing** trains a cleric and builds essence over 15 ticks. Revival needs eight essence and the body back at camp before the displayed expiry tick, three live days (2,160 ticks) after death. The expiry tick itself opens probate. On the next tick the estate transfers 40 crowns once. Before sponsorship, choose **Name heir home** and click a home on the tax roll. This identifies a resident. Their current household receives the money. Select the same home again to restore the default guild heir, Nia. Nia also takes over if the named resident no longer has an enrolled home. A paid estate closes revival permanently. This build models one guild contract at a time and one surveyed seam per city.

## Run an evacuation

With a staffed castle, a connected road network and at least two additional residents, open **C → Defense → Start response**. The town can select a refuge, rally and supply post itself and start evacuation. A Refuge is preferred for shelter, a Keep for rally and a Citadel for the post. Castle staff remain at their posts. Threats start off, so this runs a peaceful rescue drill.

You can also mark your own rally and refuge roads before starting, then choose **Evacuate**. For a separate supply cart, set a post on a different road from the rally and use **Send cart**. The cart carries six supplies and yields to evacuees. The commander organizes movement, escort and retreat. **Stand down** releases the roster for civilian life.

The refuge road provides eight basic places. Each fully staffed Refuge on its network adds at least 24. A response consumes one supply every four ticks. A Citadel can replenish those supplies while the city runs. Capacity and blocked routes affect the queue. Use **Threats** to choose an armed response before starting. The same switch affects expeditions.

## Review evidence

Run scripts/Verify.ps1. In the latest target/reviews folder, inspect breach-check.json, report.json and the five breach_*.png images. The automated town is assembled through city edits. The game has no alternate castle start. The tests compare peaceful play and threats at the same site, reload during the encounter, keep building off camera, check the gate queue and exercise revival immediately before expiry and probate at the deadline.

This milestone models a local response, a single cave habitat and a small guild. Defense uses an abstract pressure score and dedicated supplies. The castle types, staffing levels and control labels remain open for playtesting.
