# East Ford | City Growth & Responsiveness

Close the game and extract both folders over City Construction. Keep the existing files. Play.cmd uses the optimized Windows build when Cargo is absent. Play.cmd -Prebuilt selects it explicitly. Verify.cmd uses the corresponding runner and viewer. An existing Cargo installation selects local sources and runs the game in release mode.

## First neighborhood

1. Start a fresh settlement with S or Enter. To continue an older town press Insert, then Space. Unfinished City Construction work resumes automatically with its original funding.
2. Press 1. Click the gold camp tile and then the store tile. The road appears immediately. Space pauses time while you plan.
3. Press 4. Drag a strip of green Homes along the road. Leave some frontage for food and trade. Try four lots on each side.
4. Press 5 to paint a gold farm lot and 6 for blue commerce. Keep each next to the road. A single click paints one lot. Dragging fills a rectangle. Right-click cancels a stroke. E erases unclaimed zones. Painting a different zone changes unused land.
5. Resume time and watch the neighborhood grow. T cycles 1x, 4x and 12x. Hover shows the current brush. I inspects a parcel, project or open building. F opens the family list. Click a family and then a name to follow someone. R returns to the map.
6. Drag with the right button to pan. Scroll to zoom. F5 saves the committed town and queued work. Insert restores it paused. F2 switches to the older scenery preview.

## What drives growth

The three zone counts show unmet demand. The paving number is the public price per tile. Each road-adjacent grid cell can become a parcel. You may zone before laying roads. A site needs a connected entrance, demand and timber. Unused land remains zoned. The simulation admits up to one new private project per tick and rotates land-use priority. Each of the two automatic construction stages takes three ticks by default. A blocked entrance stalls progress until access returns.

Eight households can claim eight homes. At this scale a single market serves reachable customers and a single farm meets local production demand. Commerce looks for potential customers with road access. Farms respond to local food reserves. Additional painted service lots wait. This build has no immigration or parcel subdivision. A private project records its cost separately and uses the shared finite timber supply. Individual owner bank accounts are outside this trial.

Use 7 for a paid upgrade. Drag connected dirt tiles and eligible tiles start automatically in grid order while funds and timber last. L shows public finances. I allows cancellation of unfinished work. The original direct road tools remain available. Existing buildings cannot be erased with the zone brush.

Worker and shopping trips illustrate daily activity. Household figures inside their homes are hidden until selected. The scout and food cart follow simulation routes. Shopper animation does not determine ration accounting.

## Verification

Run Verify.cmd once and share its usual review ZIP. development.json checks eight moves, autonomous services, food, private spending, closure recovery and automatic paving. interaction.json records 48 scripted 1080p samples. Input-to-upload measures CPU processing through submission of buffer writes. Synchronized measurements include waiting for GPU completion. These measurements exclude the Windows event queue, display presentation and physical mouse latency. Compare the same hardware across builds. The scenery route measures a separate workload.
