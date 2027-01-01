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
    "Visit the dwarf hall. Press F again, or click Descend to hall, to see the rooms beneath the stone doorway.",
    "Press R again, or click Rise to canopy, to visit the treehouse.",
    "Select Surface to return to the roots. In free play, double click a home to look inside.",
    "Open Treasury. How does your income compare with upkeep?",
    "Compare income with daily bills. Construction is separate. When you're ready, open Goals.",
    "Explore the reports on the left. Then choose Living Goals to see how daily streaks earn fame.",
    "You've completed the extended tour. Choose the next tutorial, browse the chapters, or enter free play.",
    "Press Resume to let the families finish building.",
    "Turn off Human for the next block. Dwarves and elves can settle side by side, each on their own plot.",
    "Choose Open. Anyone can run the farm, even though the housing is restricted.",
    "Turn off Human for the market. This rule applies to the owner. Everyone can still shop here.",
    "Turn off Dwarf as well. Only Elf should be gold. An elf will open a canopy market.",
    "Select Dwarf to add dwarven owners. Both dwarves and elves are allowed now.",
    "Turn off Elf to plan a dwarven forge. Workers of any race can still take jobs there.",
    "Click Badges. Hover over a crest to see who can move in. A lock means the plot is restricted.",
    "Click Everyone to cycle to the human group. Gold shows which communities can move in.",
    "Drag across the first plots to reserve land for human cottages.",
    "Choose Open to reset the brush. Your human cottages will keep their own rules.",
    "Choose the elven clinic. Its healers get a twenty percent bonus, and everyone can visit.",
    "Click the clinic. Cultural affinity gives elven residents five extra satisfaction points.",
    "Click Lower or press F to move the camera down two meters.",
    "Look inside the hall. Click Raise or press R to move up two metres.",
    "More homes can help cover daily bills. Open Road to reach new land.",
    "Select Freehand. Drag a winding route in free play. Red tiles block the whole road.",
    "Return to Snap to grid. Straight line cuts across blocks. Snap to grid follows the rows.",
    "Open Council. Meet the people choosing where to settle and work.",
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
clips[699] = "Two families have arrived in Alder Vale. Help them build a street for their first homes."
# Optional interactions within First Settlement. Keep chapter IDs stable.
clips.update({
    500: "Try raising the base tax by five percent. This is just a preview. Your town won't spend a crown.",
    501: "Read the preview on the right, then click Cancel.",
    502: "Select Sound Accounts. See what it takes to keep a surplus.",
    503: "Pin a goal to track its progress on the map. A missed day resets the streak.",
    504: "Take a look around this report. Select Return when you're ready to continue.",
    505: "Choose Overview to try a tax preview.",
})
# First Settlement has a separate range from the optional extended tour.
for i, sentence in enumerate([
    "Choose Dirt. Your first street connects homes and jobs.",
    "Drag along the gold line to lay your street.",
    "Open Zone. Families build on the land you set aside.",
    "Choose Homes beside your new street.",
    "Choose Human only for your first cottages.",
    "Drag between the gold corners to make room for two cottages.",
    "Watch both families move into their new homes.",
    "Click the cottage. How many people call it home?",
    "Choose any name to meet a resident.",
    "Your neighbors need meals. Open Zone again.",
    "Choose Farms to grow food for the street.",
    "Drag out the farm. Leave room for new neighbors.",
    "Choose Commerce to bring food to market.",
    "Place the market next to the farm.",
    "Choose Homes again for two new communities.",
    "Choose Elf only to invite elven families.",
    "Mark out the grove. Elves can build in the canopy.",
    "Choose Dwarf only. The grove keeps its own rule.",
    "Reserve space for a hall beneath the street.",
    "Watch for a stone doorway and a great tree.",
    "Press F to visit the rooms below the stone doorway.",
    "Press R to visit your elven neighbors in the treetops.",
    "Open Civic to return to the street.",
    "Choose Clinic. The town pays for care.",
    "Place the clinic opposite the cottages.",
    "Your town has no school. Choose School to train workers.",
    "Pick any gold square across the road for your school.",
    "Watch the street come to life. At midnight we'll check the accounts.",
    "Compare income and daily bills. Click Treasury to close the report.",
    "Your first settlement is complete! Continue with jobs, try opening night or politics, or choose free play. Your town stays with you.",
    "Press Resume to continue watching your town.",
    "Your town has settled its first accounts. Preview five more percentage points of tax, or press Enter to finish.",
    "Compare the factions and their priorities. When you're ready, choose another tutorial or enter free play.",
    "Find the arena in Neighborhood Life. Skyball starts at six in the evening on day one, and every week after.",
    "Here's the arena. Come back on match day to watch the teams play. Choose another tutorial or enter free play.",
    "Let's explore the valley. Hold the right mouse button and drag, or move with the W, A, S and D keys.",
    "Roll the mouse wheel forward to zoom in. You can also press plus.",
    "Now roll the wheel back to zoom out, or press minus.",
    "Turn the view with Q or E. You can also hold the middle mouse button and drag sideways.",
    "Press G, or click Reset, to return to our building site.",
    "Double click the highlighted cottage to focus on it. With the keyboard, press Enter.",
    "Watch the neighborhood grow around your clinic. In a moment, we'll explore it together.",
    "Here is the cottage up close. Choose Continue to school when you're ready.",
], start=600):
    clips[i] = sentence
# The connected lessons use their on-screen wording.
journey = (root / "journey.rs").read_text(encoding="utf8").split("// End of lessons")[0]
journey += (root / "expansion.rs").read_text(encoding="utf8").split("// End of expansion")[0]
pairs = re.findall(r'"([^"\n]+)"\s*,\s*"([^"\n]+)"', journey)
journey_count = len(pairs)
for i, (title, body) in enumerate(pairs, 700):
    clips[i] = title + ". " + body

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

(root / "journey_voice.rs").write_text("pub(super) const AUDIO: &[&[u8]] = &[\n" + "".join(f'    include_bytes!("../voice/{i}.mp3"),\n' for i in range(700,700+journey_count)) + "];\n", encoding="utf8")
