# First Settlement review | 31 December 2026

## What I would keep

The best sequence is building a street, seeing a stone doorway and a great tree appear, and discovering the rooms below and above it. The camera makes the communities feel different. The named household roster gives the player someone to care about. The gold corners work especially well when a partial drag leaves just the unfinished squares visible.

## Gameplay ideas for discussion

I would try these in order. None of these design changes was made during testing.

1. **Let someone move in sooner.** On step 13 I was still looking at an empty road and colored plots. Resume comes at 26. Try an opening with a short road, homes, food and a market. Pause on the first arrival. Let me meet a resident before explaining every exception to who can own what. Check that an earlier start still leaves room for a hall and a tree.
2. **Make the first problem personal.** The cottage at 90 Willowmere Street has six residents and five places. This is a useful reason to build. Let me pick a name, see their home and choose where another family can settle. Then let me verify the new occupants. Explain the difference between who may move in and what gets built as I compare a cottage, a hall and a tree. The current sequence asks me to turn Human off and later toggle Dwarf and Elf even though I can see single-community presets.
3. **Make the controls tell the same story.** Gold can mean an allowed community, a selected tool or the next required click. The roster invites me to read a journal while the lesson only accepts Lower. Dim unavailable actions and explain the lock once. At Treasury, clicking the highlighted +5% previews tax while Enter moves on. Give the optional exercise and the shortcut distinct labels. Keep narration short enough that a quick click doesn't skip the reason for the action.
4. **Teach one financial decision with evidence.** At 12:48 there are six live households but zero booked homes, and the balance reads -2. Sound accounts already shows its details when I am told to select it. Its 30-day streak cannot move yet. I'd show the first midnight statement and ask whether income now covers bills. Offer the longer goal after that.
5. **End on the street.** The closing view centers a cave, the prompt mentions Skyball, and the service list flags unmet needs. Pull back to the neighborhood and give me one useful choice, such as easing crowding or opening a school. Offer diplomacy, scouting and Skyball as optional follow-ups. Keep the hall and canopy in the main route.

For a first-time player session, I would watch how soon the player can identify a resident, explain who can move into the next lot, and add a second street without following a highlight. These are suggested observations for a future playtest.

## Technical work and evidence

- Reproduced a lost Treasury prompt by opening Council, Peoples and Living goals, inspecting a goal and returning. Progress now belongs to the current exercise. Leaving a temporary preview restores the preview cue. Reopening an active guided report keeps it visible. Selecting a pinned goal no longer prompts the player to unpin it. Report navigation left the serialized city unchanged.
- The scouted site at 50, 43 showed Open land and road advice after exiting Exploration. The inspector now identifies the cave or surface ruin. Confirmed Drake cave in the new graduation capture.
- The instrumented mouse run used drawn button centers and projected map tiles at 800x600, 1024x768, 1280x720, 1280x1024, 1366x768, 1920x1080, 2560x1080, 3440x1440 and 3840x2054. This checks reachability, not readability at every display scale.
- Tested Skip and city save restoration at all 55 steps, interrupted and reversed drags, focus loss during growth at simulated 15, 60 and 144 frames per second, and the full return to paused play. The reverse route finished with 19,622 crowns. The existing three-size graduation test continued 30 game days without arrears or a shortage signal. The suite also exercises all 11 independent chapters and resume paths.
- All 281 voice MP3s decoded with FFmpeg. Sampled eight recordings including Badges, Lower, the hall, Raise and the treehouse. The separate muted Windows media test passed. This does not establish speaker volume or audibility over the live mix on the player's machine.
- scripts/Verify.ps1 passed format, build, lint, 563 tests with 21 ignored, release replay, 251 PNG captures and route performance checks. Game evidence is in target/reviews/20261231-080340-315 and target/tour-audio.log. Useful captures include vale_farm_drag.png, vale_visit.png, vale_budget.png, vale_goals_guide.png and vale_graduate.png.

This is an engineering walkthrough and my own usability review. It did not include a live novice player session or an end-to-end physical keyboard run.
