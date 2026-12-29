"""Offline authoring only. Run from repo root with kokoro-onnx 0.6.1 and ffmpeg.
Place kokoro-v1.0.onnx and voices-v1.0.bin in target/ from
https://github.com/thewh1teagle/kokoro-onnx/releases/tag/model-files-v1.0
Only the rendered MP3s ship. IDs 00-25 are the original lesson, 26 is resume, 27 onward cover zoning and civic architecture.
"""
from pathlib import Path
import re
import subprocess
import sys

import numpy as np
from kokoro_onnx import Kokoro

lines = [
    "Welcome to Alder Vale! Let's start with a road. Select Road on the bottom bar.",
    "Choose Dirt on the left. It's just two crowns a tile.",
    "Hold down the left mouse button at one end of the gold line. Drag to the other end, then let go.",
    "Now open Zone. We'll set aside some land for the first families.",
    "Choose Homes on the left.",
    "Drag from one gold corner to the opposite corner, then release.",
    "Let's grow some food. Choose Farms.",
    "Drag across the farmland, from corner to corner.",
    "Choose Commerce. We'll give the farmers somewhere to sell their crops.",
    "Drag across the little market site beside the farm.",
    "Select Industry to bring some jobs to town.",
    "Drag from corner to corner to mark out the workshop.",
    "Open Civic on the bottom bar.",
    "Choose Clinic. This one's three hundred crowns.",
    "Build on the gold square. Nearby trees can add ten percent to healing.",
    "Press Resume. A majority of elven staff can add another five percent.",
    "Watch the village take shape. I'll pause the clock for you when we're ready.",
    "Choose Inspect. We can check the clinic bonuses now.",
    "Check the healing bonus. It tops out at thirty five percent. Now click the human cottage.",
    "Choose Dwarf Hall to focus on the rooms beneath its stone doorway.",
    "Choose Treehouse. Its great tree grows on a separate plot beside the other homes.",
    "Select Surface to return to the roots. In free play, double click a home to look inside.",
    "Open Treasury. How does your income compare with upkeep?",
    "Open Goals. Population, research and culture unlock signature buildings.",
    "Choose Living Goals to see how your town's doing.",
    "The town's yours! Select Keep Playing, then press Resume when you're ready.",
    "Press Resume to let the families finish building.",
    "Turn off Human for the next block. Dwarves and elves can settle side by side, each on their own plot.",
    "Choose Open. Anyone can run the farm, even though the housing is restricted.",
    "Turn off Human for the market. This rule applies to the owner. Everyone can still shop here.",
    "Turn off Dwarf as well. Only Elf should be gold. An elf will open a canopy market.",
    "Select Dwarf to add dwarven owners. Both dwarves and elves are allowed now.",
    "Turn off Elf to plan a dwarven forge. Workers of any race can still take jobs there.",
    "Select Community overlay. H, D and E stand for human, dwarf and elf. An exclamation mark means restricted.",
    "Click Everyone to cycle to the human group. Gold shows which communities can move in.",
    "Drag across the first plots to reserve land for human cottages.",
    "Choose Open to reset the brush. Your human cottages will keep their own rules.",
    "Choose the elven clinic. Its healers get a twenty percent bonus, and everyone can visit.",
    "Click the clinic. Cultural affinity gives elven residents five extra satisfaction points.",
    "Dwarves and elves can both settle here. Click Lower or press F to descend two metres.",
    "Look inside the hall. Click Raise or press R to move up two metres.",
    "Plan the next road. Open Road to compare three ways to draw a street.",
    "Select Freehand. Drag a winding route in free play. Red tiles block the whole road.",
    "Return to Snap to grid. Straight line cuts across blocks. Snap to grid follows the rows.",
    "Open Council. Meet the people choosing where to live and work.",
    "Open Journals. Look for a resident's age, family background and preferred trade.",
    "Return to Council. Workers can trade jobs when both benefit and can reach work.",
    "Open Diplomacy. Explore the settlements on either side of Alder Vale.",
    "Choose Neighbors. Trade and joint projects can help another town grow.",
    "Visit Haven. Look beyond the valley. Each town develops its own streets.",
    "Return to the Vale. Come back to your street. You can also track a trading caravan.",
    "Open City. Learn how to explore ruins without turning on monster attacks.",
    "Choose Defense. Open the expedition and defense controls.",
    "Select Frontiers. Old keeps can leave ruins with relics for later generations.",
    "Scout a ruin for 40 crowns. Discover a nearby site. Companies seek relics when time runs.",
    "Exit Defense. Keep roads open for returning explorers. Threats are optional.",
]

# Keep the chapter narration synchronized with the on-screen instructions.
# Each chapter has its own stable recording range so edits cannot shift later lessons.
root = Path("preview/src/ford/meadow/tutorial")
tracks = []
clips = dict(enumerate(lines))
n = 0
for chapter in ("foundations", "advanced", "field"):
    source = (root / (chapter + ".rs")).read_text(encoding="utf8")
    for group in re.findall(r"pub\(super\) const [A-Z]+:.*?=\s*&\[(.*?)\];", source, re.S):
        n += 1
        pairs = re.findall(r'"([^"\n]+)"\s*,\s*"([^"\n]+)"', group)
        assert 0 < len(pairs) < 50
        for j,(title,detail) in enumerate(pairs):
            i = 56 + len(tracks) if n <= 5 else 180 + 50 * (n - 6) + j
            spoken = detail if title.startswith(("Open ", "Find ", "Choose ", "Reopen ", "Check ")) or j == len(pairs)-1 else detail+" "+title+"."
            clips[i] = spoken.replace("+", "plus ").replace("%", " percent")
            tracks.append(f'    include_bytes!("../voice/{i:02}.mp3"),')
assert n==11
(root / "narration.rs").write_text("pub(super) const TRACKS: &[&[u8]] = &[\n"+"\n".join(tracks)+"\n];\n", encoding="utf8")
out = Path("preview/src/ford/meadow/voice")
out.mkdir(exist_ok=True)
import onnxruntime as ort
options = ort.SessionOptions()
options.intra_op_num_threads = 3
model = Kokoro.from_session(ort.InferenceSession("target/kokoro-v1.0.onnx", sess_options=options, providers=["CPUExecutionProvider"]), "target/voices-v1.0.bin")
# Keep original clip IDs stable when inserting steps in tutorial.rs.
selected = set(map(int, sys.argv[1:]))
for i, line in clips.items():
    if selected and i not in selected:
        continue
    audio, rate = model.create(line, voice="af_heart", speed=1.0, lang="en-us")
    active = np.flatnonzero(np.abs(audio) > 0.001)
    audio = np.pad(audio[active[0]:active[-1]+1], rate // 12)
    subprocess.run([
        "ffmpeg", "-loglevel", "error", "-y", "-f", "f32le", "-ar", str(rate),
        "-ac", "1", "-i", "pipe:0", "-af", "highpass=f=65,loudnorm=I=-18:TP=-2:LRA=7",
        "-ar", "24000", "-codec:a", "libmp3lame", "-b:a", "96k", "-map_metadata", "-1",
        str(out / f"{i:02}.mp3")
    ], input=audio.astype("<f4").tobytes(), check=True)
    print(i, round(len(audio) / rate, 2), flush=True)
