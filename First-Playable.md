# East Ford | First Playable

Extract both folders over Engine Validation. Keep the existing Verify.cmd and Cargo workspace. Run Verify.cmd once with the viewer closed. Run Play.cmd to found East Ford. If Cargo is unavailable, both scripts automatically use the x64 programs in target/first-playable-win64. Pass -Prebuilt to force the bundled version. Cargo clean removes these binaries.

## Your first route

1. Open Families to see the eight founding households. Return and press Enter to watch the arrival, or S to skip it. Both paths start at 08:00 with the same people, land rights and supplies.
2. Dirt is already selected. Left-click the gold camp tile, then the gold store tile. Wait for the next tick. The store should read LINKED.
3. Press 2 for cobblestone. Click the middle of the new road directly below the well, then the well tile. A gold disc marks a junction. The wall still blocks entry.
4. Open the well gate with G. Once the well reads LINKED, press C. A scout carrying a green flag will visit the well and then the store.
5. To test a closure, press 3 and click a road ahead of the scout. Click the same tile again to reopen it. A scout facing a disconnected route waits. An available detour is used automatically. Select 1 to return to the ordinary route hints.
6. Press Space to pause, queue a gate or road action and save with F5. Insert restores the latest save and pauses. Open Orders to inspect the pending action. Close Orders and resume. The action should appear once in the commit history.

## Controls

| Control | Action |
|---|---|
| Left click twice | Choose road endpoints. The preview turns along X first, then Z |
| 1 / 2 | Dirt or cobblestone. Draw over a road to resurface it |
| 3 | Click a built tile to close or reopen it |
| G / C | Operate the well gate or send the scout |
| F / L | Founding families or charter and recent orders. Both pause play while open |
| Space / T | Pause or resume, cycle 1x, 4x and 12x |
| Wheel / right drag | Zoom or pan. Right-click also cancels an unfinished road |
| R / Esc | Reset the map view and cancel the preview |
| F5 / Insert | Save a revision or restore the latest |
| F2 | Switch to the earlier preview and back. P and F7 remain available there |

## Scope and saves

This prototype uses a fixed 13 by 9 meadow grid at two metres per cell. A public charter permits roads on the surveyed tiles and operation of the well gate. Roads use the same grade. Orthogonal links meet at shared tiles. The scout prefers lower travel cost and cobblestone is faster. Completed roads are free in this milestone. The 600-crown hold is a starting reservation. It leaves 400 available. Construction payments, zoning, jobs, local food production, trade and depletion consequences are later tasks. Provisions decrease by 24 person-days every 120 ticks. One normal tick lasts one real second during active play.

The roster uses the world seed and local IDs 01 to 24 in family order. One scout temporarily leaves the camp. Other founders remain at their assigned spots after the arrival. The six-second arrival is presentation only. The clock begins after arrival and stops in review panels and the separate village preview.

Save manually before quitting. Revisions are stored under %LOCALAPPDATA%\FantasyObserver\EastFord-v1 on Windows. Insert loads the newest numbered .sav. A save contains the seed, versioned starting rules, clock, committed inputs and queued actions. A checksum and replay check guard publication. Incomplete .part files are ignored. Keep the same seed and founding configuration. The prototype supports up to 10,000 orders, 32 pending actions and a restore horizon of 10 million ticks. No save migration, revision picker or autosave is provided.

## Review evidence

The single ZIP in target/reviews contains founding.json, expedition, families, arrival, camp, junction, connected and closed captures, and the earlier engine checks. Verification uses a separate scratch save directory and does not touch player saves. The performance figures in walkthrough.json still measure the Living Village route. They are not frame timings for East Ford.

The packaged UI glyph data was generated from DejaVu Sans and DejaVu Serif. See preview/Font-License.txt. The optional atlas.py rebuild script requires Pillow and those fonts. No Python installation is needed to play or verify.
