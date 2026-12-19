# Living Village | Windows review

Close the viewer. Merge fantasysim-game and fantasysim-items over G07 under the same parent. Keep Verify.cmd, the existing workspace, earlier fixture data and notices. Verify.cmd and Play.cmd use target/living-village-win64 automatically when Cargo is unavailable. Pass -Prebuilt to force this choice. Cargo clean removes the bundled applications.

## One review

Run Verify.cmd once. Open Play.cmd and press P. The 54-second sequence starts high, descends to the windmill, crosses the stone bridge, approaches the cottage with the turquoise diamond, passes the walkers at dusk and returns after dark. Watch for floating boots, roofs in the camera path and loss of the lane in shadows. Send the timestamped ZIP from target/reviews along with any visual issues.

| Input | Action |
|---|---|
| P | Start the tour from the beginning or stop it in place |
| I | Step through ten viewpoints, beginning with the windmill |
| N | Night street in the valley. In the cottage workshop N retains its new-row function |
| O | Visit the planning strip and toggle its turquoise guide |
| U | Switch between the underground passage and protected canopy |
| T or [ and ] | Cycle time or step by half an hour |
| 0 or 5 | G07 crossing views or G05 workshop |
| J or F3 | Toggle wind or statistics |
| Left drag, right drag, wheel | Orbit, pan and zoom outside the automatic tour |
| Esc | Close |

## What runs

The viewer streams 12 cottages along the farm lane. The original walker and smith use authored proportions, articulated limbs, distance-driven strides and seeded clothing. A sheep follows a four-leg cycle on the same rounded path. Windmill sails rotate at the configured speed. Warm windows, amber lamps, cool moonlight and the turquoise marker identify the route. Lamps use stylized light pools. The road preview is a reversible surface overlay. The actors demonstrate movement without autonomous jobs, collision avoidance or a town economy.

X04 runs in observer-runner without a graphics adapter. A miner cuts a gallery beneath the shop at X = -48 m, Z = 0, the shared cell boundary. Access and modification are checked for three roles on three layers at 601 positions. Conflicting excavation is rejected. Removing the passage leaves the shop and canopy intact. The viewer uses the same boundary and elevations. U provides inspection cameras. There is no playable underground travel system yet.

## Evidence and decision

The native check writes 53 PNGs and per-view JSON. The lane, night, walkers, stride, mill and sails frames are 1920 by 1080. Other comparisons use 1280 by 720. Review identities.json for stable plot and actor IDs and local structural anchors. comparisons.json records motion, light, planning and reload differences. The region is evicted and regenerated. A restored overview must match within three channel levels on the same adapter.

walkthrough.json records 20 synchronized samples for each of four passes over the same camera path. The reduced profile omits the shadow pass at 720p. The full profile uses 1080p. Cold runs clear resident terrain and plant cells, while warm runs begin with the previous end state. Timings include preparation and GPU completion, exclude presentation and image encoding, and are screening samples. With 20 samples p99 equals the worst frame. Peak process working set is collected when available. Resident cell buffer bytes cover static mesh buffers only. Full GPU allocation peaks and isolated hardware timestamp timings remain unmeasured.

Review the 33.34 ms reduced and 16.7 ms full p95 targets separately from functional success. A passing ZIP can contain missed timing targets. The Windows visual and performance decision remains open until reviewed. G11 density testing is separate.
