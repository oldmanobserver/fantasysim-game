"""Offline authoring only. Run from repo root with kokoro-onnx 0.6.1 and ffmpeg.
Place kokoro-v1.0.onnx and voices-v1.0.bin in target/ from
https://github.com/thewh1teagle/kokoro-onnx/releases/tag/model-files-v1.0
Only the rendered MP3s ship. Order follows tutorial.rs, then the paused wait.
"""
from pathlib import Path
import subprocess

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
    "Click the gold square to build your clinic.",
    "Press Resume, and let's see who moves in.",
    "Watch the village take shape. I'll pause the clock for you when we're ready.",
    "Choose Inspect. Let's meet one of your new families.",
    "Click the highlighted home to see who lives there.",
    "Select Mine to head underground. Look for the copper wheel at the entrance.",
    "Now choose Canopy. Let's take a look at the homes up in the trees.",
    "Select Surface to head back down.",
    "Open Treasury. How does your income compare with upkeep?",
    "Next, open Goals.",
    "Choose Living Goals to see how your town's doing.",
    "The town's yours! Select Keep Playing, then press Resume when you're ready.",
    "Press Resume to let the families finish building.",
]

out = Path("preview/src/ford/meadow/voice")
out.mkdir(exist_ok=True)
model = Kokoro("target/kokoro-v1.0.onnx", "target/voices-v1.0.bin")
for i, line in enumerate(lines):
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
