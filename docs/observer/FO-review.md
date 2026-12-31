# Fantasy Observer | Player experience review

## FO-A | Starting point 4539693

Scope follows GDD sections 1, 2, 4, 9, 11-14 and roadmap section 13. Preserve private development, opt-in guidance and funded play. Freeze deeper economy, household, political and military rules for this pass.

I reviewed the desktop captures from 20261230-210448-119 and reran the 18 tutorial tests. They exercise mouse graduation, drag costs, freehand construction, interrupted lessons, camera transitions, coaching and recovery choices. This is automated interaction and visual inspection. Independent onboarding remains open.

| Screen or path | Finding | Decision |
| --- | --- | --- |
| tutorial, graduate | The guide points to tools but the last instruction is generic. | Give an actionable free-play handoff and show site readiness in Inspect. |
| mine_lesson, canopy_lesson | The hall and treetop silhouette are legible. Surface cottages rely mostly on palettes and height. | Carry cultural details onto surface homes. |
| Open land | The inspector can leave the entire lower panel blank. | Explain local terrain, access and exploration. |
| magic | A dense list gives costs with little sense of the next step. | Connect magical supply to discovery. |
| housing | Eighteen rows compete for attention. | Help observers find a story from the street instead of adding another ledger. |
| F1 and sound | Tutorial controls and ordinary help have different contexts. | Check discoverability, focus and silent play. |
| Large-city and release checks | Old population evidence predates subsequent simulation work. | Rerun funded metropolitan and extracted package checks. Keep the public release on hold. |

Review the new build using [Playtest](../../Playtest.md). Record first-time failures separately from renderer and replay results.

## FO-B through FO-G | What to try

Use [the player guide](../../Alder-Vale.md#exploring-the-new-build) and the observation sheet in Playtest.md. The new paths have focused checks for frontage, architectural bounds, landscape persistence and river clearance, free visions followed by paid scouting, identity continuity, silent captions and reverse keyboard navigation. The Free Play integration test uses drawn menu hit targets, places a road and homes, waits for residents, enters a journal and verifies reload. It does not measure human discoverability.

The three terrain choices share the same valley and construction rules. Roof ornaments appear on detailed surface models. Distant buildings retain simpler geometry. The log covers the last eight town bells, not general narration. No new diplomacy, household economics or combat rules were added.

## FO-H | Scale and balance

The district inspector now counts homes short of food and seats in schools and clinics together. Its result is checked against the previous separate calculations. For the release GPU checks use the two ignored tests in home::atlas::playtest, one thread at a time. Both completed after retrying a release compiler crash with a single build job and a larger compiler stack. Six copies of a town with 11,376 residents each advanced and replayed identically. The sample has 24 offscreen frames per speed with synchronous GPU completion. These are measurements on one machine.

| Six towns | 1x frame p95 | 12x frame p95 | Reload |
| --- | ---: | ---: | ---: |
| Standard | 13.50 ms | 28.78 ms | 73 ms |
| Markets and hiring | 12.43 ms | 25.84 ms | 76 ms |

**Open balance gate.** Beta.ps1 -Years 5 passed four growth and two scale checks. The strict no-missed-portions criterion failed in unmanaged seed 46 in year four and severe seed 91 in year one. Their five-year totals reached 11,545 and 169,931 missed portions. Both managed runs stayed at zero. All four scenarios reached 20 quarterly replay comparisons each. The beta script stopped at its original threshold. We retained that threshold and ran the interruption tests in the full workspace suite.

**Recovery experiment.** Run cargo run --locked --release -p observer-sim --example late_response. All branches start from the first severe shortage on day 201. Crews includes seasonal cover and automatic response for all three hazards. Imports use the existing 96-portion limit.

| Following 360 days | Missed portions | Last 30 days | Import cost | Closing cash | Residents |
| --- | ---: | ---: | ---: | ---: | ---: |
| Local | 40,151 | 4,454 | 0 | 23,912 | 25 |
| Crews | 32,033 | 20 | 0 | 23,943 | 24 |
| Crews and seven days of imports | 32,235 | 23 | 2,640 | 21,280 | 25 |
| Crews and continuous imports | 31,807 | 5,339 | 24,076 | 0 | 20 |

The sample shows why the Food panel now quotes maximum order cost and full orders affordable. The remaining treasury can change between orders. Continuous imports in this case exhausted it. Resident counts differ across branches, so total missed portions alone cannot establish which policy works best.

## FO-I | Local evaluation build

Source review 20261230-213134-626 passed formatting, compilation, lint, 536 tests, replay, capture and route targets. It adds five scenes covering the terrain picker, roof craft, survey, journal entry point and caption log. The final package 20261230-213446-611 matched all 246 images and the release executable byte for byte after extraction. The 11,376-person metro replay matched at pause, 1x and 12x. The same-machine 1x median inspection time including rendering was 3.98 ms before the pass and 3.23 ms in the final package. The 12x median changed from 3.88 to 3.39 ms. Short samples include GPU and system variation.

Reproduce with scripts/Verify.ps1, then run scripts/Package.ps1 -Review with the resulting review identifier. The generated package and captures stay local. Keep public release on hold. Pending work includes the unmanaged food criterion, unaided human onboarding, audio feedback, a second recipient and clean-machine checks. Use Playtest.md before changing the roadmap.
