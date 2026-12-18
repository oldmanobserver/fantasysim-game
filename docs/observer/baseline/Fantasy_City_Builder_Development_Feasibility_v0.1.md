# Development Feasibility Assessment

**Fantasy Observer  |  A Fantasy City Builder • v0.1 • December 18, 2026**  
Design review against GDD Review 46, TDD revision 2, the 62-package roadmap, the illustrated art guide and the procedural asset design. This assessment evaluates a proposed build. No prototype, runtime benchmark, project staffing commitment or release estimate exists.

## 1. Recommendation

**Proceed with design preparation. Keep full production conditional.** The strongest first demonstration is one attractive farming village that remains the same place from the hilltop to a single cottage door. Separately prove that the same household and wagon survive a save, a camera change and an interrupted delivery. Combine those results before increasing the volume of content.

The project's largest exposure is the combination of a custom renderer, procedural modeling tools, a persistent simulation and a complete game. A good village image can conceal expensive asset preparation. A fast headless simulation can conceal severe frame hitches. A successful ten-year test can conceal long-term archive costs. Require separate evidence for each claim.

| Decision | Current assessment | Evidence that would change it |
| --- | --- | --- |
| Observer Engine • Rust and wgpu on Windows | Reasonable first investigation. Main risk is the amount of tooling and graphics work the project owns. | Persistent native frame, authoring or streaming failure after a bounded corrective pass |
| Stylized settlement art | Credible target with curated kits, paint direction and repeated review. | Only a hand-arranged hero view looks acceptable, or a new seed requires extensive manual repair |
| Completely generated characters | High risk. Retain curated anatomy, rigs, locomotion and expressions. | A small generated set passes appearance and motion checks at both camera heights |
| Browser parity | Unproven. Treat G12 as an independent decision. | Successful load, save, recovery and interaction on named browser and device profiles |
| Large persistent civilizations | Unproven. Individual continuity and historical storage matter more than an advertised population count. | X05 and E04 show sustainable advancement and archive growth at representative scale |
| Entire roadmap under one implementation lane | High schedule and maintenance risk. Commit by demonstrated milestone. | Observed throughput, rework rate, test coverage and content production after A and B |

## 2. What the first evidence must contain

| Package | Smallest useful test | Reject a misleading result |
| --- | --- | --- |
| X01 and G01–G04 | Use the same field, road, shadow and crossing from four camera stops. Capture machine and settings. | A still image alone cannot expose streaming stalls or shimmer. |
| G05–G09 | Regenerate twelve cottages, test one entrance lock, a roof change, two body profiles, one animal and light transitions. | Count failed variants and manual fixes. Do not select only the best seed. |
| X02–X05 | Run an independent clock, identity, crossing, layered site and archive fixture with a restore boundary. | A test using different simulation decisions in each run cannot isolate presentation cost. |
| G10 | Walk the art guide page 13 route, reload and repeat. Use a visible road preview and a reduced-effects profile. | A convincing mill animation is no evidence of economic production. |
| G11 | Increase visible districts and resident workloads separately before combining them. | Duplicating empty buildings measures a different cost from simulating workers. |
| G12 | Compare one shared scene and one portable save under recorded host limits. | A read-only viewer cannot establish full browser gameplay. |

**Boundary between G and A.** G proves visual viability and essential continuity with controlled fixtures. A is the first playable city management loop. Keep custom castles, full-scale underground generation, complex families and community publishing out of the G10 demonstration. Provide a small stacked-space test through X04 so a beautiful flat map cannot conceal a fundamental limitation.

## 3. Effort sensitivity

The roadmap contains five preparation tasks and 57 future technical packages. Its bands indicate complexity. They have no established conversion to time. To show why a single release date would be fragile, the table tries two hypothetical conversions. One effort-week means five focused contributor-days of combined implementation and verification. These are scenario inputs, not predictions of AI speed or elapsed calendar time.

- **Lean case.** Allow two effort-weeks per M package, six per L and one for an X investigation.
- **Expanded case.** Allow five per M, fourteen per L and four per X investigation.
- An X allocation buys an investigation and decision. A failed experiment can create additional work outside both cases. Neither case guarantees production-quality content, a release or a ceiling.

| Roadmap group | M | L | X | Lean weeks | Expanded weeks |
| --- | ---: | ---: | ---: | ---: | ---: |
| X • Feasibility | 0 | 0 | 5 | 5 | 20 |
| G • Graphics, including G12 | 4 | 4 | 4 | 36 | 92 |
| A • Market Road | 5 | 3 | 0 | 28 | 67 |
| B • Three Neighborhoods | 2 | 4 | 0 | 28 | 66 |
| C • Lantern Street | 1 | 6 | 1 | 39 | 93 |
| D • The Breach | 2 | 4 | 0 | 28 | 66 |
| E • Generations | 1 | 4 | 1 | 27 | 65 |
| F • Creator and release | 1 | 4 | 1 | 27 | 65 |
| **Total excluding P01–P05** | **16** | **29** | **12** | **218** | **534** |

The exercise exposes concentration. The 29 large packages consume 174 of 218 effort-weeks in the lean case. Adding one week to each large package adds 29 weeks across the plan. Dividing a large feature into observable parts and testing the riskiest integration first is more informative than optimizing a small utility.

**How to replace these numbers.** Record active engineering, content preparation, testing, review, waiting and rework separately. Use the first accepted cottage kit, first visible road and first replayable transaction as calibration points. Revisit estimates after A, B and C. Track machine time separately from human review. Do not quote these scenarios as project duration or apply an assumed AI productivity multiplier.

## 4. Rendering, simulation and storage budgets

Use the TDD trial machine of six CPU cores, 16 GiB RAM, 8 GiB graphics memory and solid-state storage. Add a high-end comparison and a reduced 720p profile. Record operating system, adapter, driver, resolution, settings, map seed, camera route and version. None of these define minimum specifications yet.

| Metric | Trial gate | First response to failure |
| --- | --- | --- |
| Native village | At 1080p target 60 FPS with 95th percentile frame time at most 16.7 ms. Report 99th percentile and worst hitch. | Separate CPU preparation, rendering, generation and uploads. |
| Reduced presentation | 720p at 30 FPS as a trial | Reduce shadow distance, foliage and effects. Retain readable routes and indicators. |
| Planning | 95th percentile visible feedback within 100 ms. Route alternatives within one second on the test map. | Show provisional display and cancel superseded queries. |
| Normal time | Trial day of 120 real seconds with no skipped mandatory decisions | Shorten speculative work or lower supported speed. |
| Save interruption | 95th percentile interaction interruption under 100 ms. Report durable completion separately. | Inspect pinned pages and changed block size. |
| Memory | Initial working set goal 8 GiB, graphics allocation goal 6 GiB | Measure peak travel, cache rebuild, export and save overlap. |
| Correctness | Zero duplicated charges, altered protected identities or invalid admissions in controlled cases | Stop expansion and retain the smallest failure. |

**Test method.** Use a fixed route, one warm-up and at least five measured runs per configuration. Keep cold and warm results separate. For frame metrics collect frame-level samples. For rare actions such as saving report raw timings until there are enough samples for meaningful percentiles. Repeat at 100, 1,000 and 10,000 simulated residents in the relevant roadmap stages. Consider 100,000 only as an exploratory stress case after smaller gates pass.

**Archive sensitivity.** At 10,000 people, one 64-byte record per person per game day over 1,000 years consumes 230.4 GB before indexes. Even 200 facts per day at 160 bytes for one settlement would accumulate 11.52 GB. Those are arithmetic illustrations. Measure actual protected bytes, mutable state, terrain changes, summaries and recordings independently. Test 10, 100 and 1,000 years with the same genealogy and treaty queries. Include a civilization that falls and a successor that searches its ruins.

## 5. Content production and operating costs

| Source of effort or cost | Collect during trial | Decision |
| --- | --- | --- |
| Procedural kits | Setup effort, valid seeds, manual fixes, unique silhouettes and new kit effort | Expand only when variety survives ordinary seed selection. |
| Character production | Rig cleanup, garment failures, retargeting and locomotion review | Limit body families and motion sets if fit failures dominate. |
| Art and audio rights | Provenance, source revision, commercial use and permission to redistribute in shared worlds | Replace assets whose terms do not support intended distribution. |
| Testing hardware | Access to representative Windows hardware, driver profiles and browser devices | Separate internal stress hardware from player minimums. |
| Storage and build service | Artifact size, retention, duplicate captures and build time | Retain compact fixtures, one verified baseline and exceptions. |
| Ongoing support | Migration time, defect recurrence, package compatibility and issue reproduction | Budget ongoing maintenance before expanding supported hosts. |

Build a cash estimate only after identifying any external contracts, asset purchases, hardware gaps and service prices. Keep one-time purchases separate from recurring costs. No retail price, outside labor rate or hosting spend is assumed.

**Development ownership.** The player directs scope and visual approval. The intended workflow delegates engineering, documentation and repeatable verification to the AI assistant in authorized work sessions. Preserve a versioned repository, reproducible environments, task status, pinned dependencies, migration fixtures and decision history. Windows GPU captures and hardware-specific tests need an accessible execution environment. Flag specialist gaps in character rigging, animation, rendering or sound when a focused review would avoid repeated failed attempts. No assumption of unattended development or perpetual maintenance is built into the estimate.

## 6. Risks and fallback decisions

| Priority | Trigger | Response and protected outcome |
| --- | --- | --- |
| Critical | The same wagon pays twice after reload or its result changes under observation | Resolve transaction and time authority before more content. Preserve the eleven-crown two-recipient fixture. |
| Critical | A renderer change moves an entrance or alters support | Freeze functional geometry outside the renderer. Test native, headless and reload paths again. |
| High | G10 requires hand-repairing most generated scenes | Simplify incompatible grammar rules and curate fewer stronger kits. Track repair incidence on unseen seeds. |
| High | G11 cannot meet agreed budgets after profiling and a targeted corrective pass | Compare a smaller loaded area and an alternative presentation layer using the same village. Reopen engine choice explicitly if both cost and visual quality remain unacceptable. |
| High | Vertical routes appear connected but cannot be traversed | Isolate one stacked intersection. Fix shared anchors, permissions and clearance before larger cities. |
| High | Century-scale advancement becomes impractical | Cap selectable speed or duration and explain coverage. Preserve named identities and scheduled decisions. |
| High | Maintenance depends on a single undocumented session | Require a reproducible handoff from a clean checkout and a prior save before proceeding. |
| Medium | Browser storage or graphics limits prevent full play | Select reduced worlds, a read-only viewer or defer. Keep the desktop branch independent. |

## 7. Proposed scope decisions

**Protect first.** A legible, attractive village, freeform roads, real access, family identity, observable trade and dependable saving. Preserve the ability to play peacefully and inspect a problem without opening a developer tool.

**Reduce first if necessary.** Decorative variation, simultaneous light sources, optional capture coverage, distant visual density and the number of launch examples. Reduce content breadth before weakening the rules used to preserve a player's city.

**Require explicit approval.** Dropping an approved gameplay system, removing permanent ownership or genealogy records, replacing the Rust and wgpu direction or requiring an online service changes the project baseline.

### Milestone decision record

| Review | Proceed when | Revise or stop when |
| --- | --- | --- |
| Before technical work | Scope, hardware access, paper cases and authorization are clear. | Work is still limited to design. This is the current state. |
| G10–G11 | Visual route passes, independent simulation agrees and native cost is acceptable. | The scene works only from one angle, loses functional geometry or cannot fit the agreed profile. |
| A | A newcomer can settle and feed a family, diagnose a blocked delivery and restore a save. | The basic city loop needs constant explanation or produces irreconcilable results. |
| B–C | Three connected layers and the complete customs journey remain understandable under load. | Capability depends on unmeasured scale or invalid transfers. |
| D–F | Peaceful alternatives, generational continuity, independent world sharing and recovery pass their tests. | A critical compatibility, accessibility or data-loss issue remains. |

**Current disposition.** The design supports a bounded feasibility investigation when requested. The full vision remains high risk. Preserve these documents as the planning baseline and replace assumptions with measured results at each gate. No implementation is authorized by this assessment.
