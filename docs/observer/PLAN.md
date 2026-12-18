# Phase 0 • engineering brief

## Design authority

Use baseline/ as a dated snapshot. Start with Development_Roadmap P01 to P05, X01, X02 and G01, then TDD revision 2. GDD v0.2 Review 46 governs player behavior. Requirements, Simulation Design, Data Architecture and User Interface Design clarify constraints. Consult Procedural Asset Generation, Development Feasibility and Art-Direction-text for visual tests. The art extract omits images. Obtain the original art PDF before visual approval. Log unresolved discrepancies and distinguish trial parameters from approved rules.

## Proposed boundaries

Use a Cargo workspace inside fantasysim-game. Adapt names to existing code. A desktop binary owns the window, input, lifecycle and clock. A renderer consumes read-only scene data using wgpu and WGSL. A pure simulation library owns state and fixed ticks. A headless runner links simulation without graphics or a window. A content loader validates definitions before building immutable inputs. No renderer dependency in simulation, no camera-dependent state changes. Stable IDs, integer quantities, explicit seeds and sorted state comparisons make replay failures diagnosable.

## First demonstration

Build a Windows desktop preview of a small seeded height field with a visible landmark, orbit, pan, zoom and reset. Handle resize, minimize and surface recovery. Support a repeatable capture command at a fixed seed, viewport and pose. A small mesh is sufficient. Streaming, final art, economy systems, production persistence, browser delivery and multiplayer are outside this milestone.

For X02 run a single delivery once per scenario. Compare canonical inventory, custody, delivery count and tick after equal simulated time across pause/resume, acceleration, reordered input iteration and headless execution. Assert conserved quantities and no second transfer on replay of the same delivery ID. Keep this fixture separate from the full East Gate test.

## Verification contract

Provide a single Windows entry point scripts/Verify.ps1 runnable from any working directory. Resolve paths relative to the script. Support an explicit items root and a headless-only switch. Document commands in a new development guide. Run formatting checks, workspace build, Clippy with warnings denied, unit and integration tests, deterministic replay and item validation. Check each native exit code. Full mode must also launch a bounded capture run, validate PNG dimensions and nonblank output and close automatically.

Create a fresh ignored output directory per run. Include JSON with per-check status, commands, seed, revision and dirty state for each repo, compiler, adapter, backend, graphics limits, viewport and measured frame timings after warmup. Record failures and skips explicitly. Bundle logs, screenshots and JSON in a review ZIP even on failure when possible. Exit nonzero on required failures or missing required evidence. Headless success never implies GPU success. Do not compare exact screenshots across adapters.
