# Creator in Alder Vale

Open Play.cmd. The city still starts empty and paused. **F1** opens a repeatable guide and offers a village that begins development immediately. Tab and arrow keys move focus. Shift+Tab moves back and Enter activates. B magnifies HUD text, G removes color, V hides the HUD and V or Esc brings it back. The guide can switch between English and German. The rest of the interface uses English. The opening requires no audio or exploration.

## Try The Last Ferry

1. Press J and choose Ferry towns. Click open ground with 17 squares free to the right including the start and three rows of depth. The two communities grow automatically. Wait until both banks show residents.
2. Pause with Space. Adjust the required food supply and duration if desired. The default is three days of food and 90 continuous days of access. The link control demonstrates a graph cycle. Remove the link before starting.
3. Choose Test a copy to protect your draft. Start rule, then advance 89 days and one more day. Or disable sailing early enough to run out. Watch the interval reset. Emergency stores and restored service allow a new interval. The title is granted once.
4. Choose Return to draft to discard test changes. Test mode keeps the original in memory and disables quicksave, loading and historical checkpoint changes. Save your draft with F5 before leaving the game.

You can also set banks by dragging between two populated road sites. Copy roads takes up to 128 road cells from a rectangle. Stamp roads places the pattern in one edit. Undo and redo include the world clock. Scenario day jumps use the historical clock described in [Generations](Generations.md). Resume street time to grow buildings or populate a district.

## Share and export

Use **J > Share and export**. Files stay local under `%LOCALAPPDATA%\FantasyObserver\Meadow-v16`. Each output has one slot. Copy it elsewhere to retain another edition.

- **Publish locally** writes AlderVale.foworld with the current world, scenario state, bundled content identifiers, a generic creator credit and independent play permission. Share only maps you have permission to share. The file includes player-named trees.
- Drop a .foworld file on the game and choose **Open copy**. Without a drop, it opens the local published file. Required Valley v1 terrain, seed, capacities and FO-LANDG rules must match. A missing decorative kit uses local art. Choose Before import to return to the previous world. Save your current copy first if you want to keep its changes. The opened copy has its own timeline. Nothing writes back to the package.
- Select one year, ten years or the whole record for **Chronicle.html**. The book samples days and includes key dated events. Cancel before completion to keep the previous edition. Open the finished file in a browser for illustrated reconstructions, playback and printing. WebM recording depends on browser support.
- F5 stages and verifies the current save before replacement. Insert falls back to meadow.bak if meadow.sav is unreadable. Historical pins and the source checkpoint are separate. Start fresh with this build.

## Verification

Run scripts/Verify.ps1 for the full build, tests, replay, graphics and reports. creator-check.json records the interrupted ferry scenario, invalid cycle, local exchange, injected write failures and 43,200-tick session. The automated guest is an independent instance in the same process. A short real-time Chrome WebM recording was decoded during review. Human second-player review, long wall-clock sessions and other hardware require separate checks.
