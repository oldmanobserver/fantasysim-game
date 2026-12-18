# Fantasy Observer • game and Observer Engine

Read docs/observer/PLAN.md and TASKS.md before changing code. Use the sibling fantasysim-items instructions for content work. Keep both working trees independent. Do not create a parent workspace in Git or move existing files.

The lead owns the workspace manifest, lockfile, shared interfaces, acceptance checks and integration. Use one agent until shared contracts compile. If delegated work is requested and available, use up to two additional workers with exclusive file ownership, one for rendering and one for simulation. Give each a bounded test and review both diffs before integration. Otherwise run those tasks sequentially. Never let concurrent workers edit the same file. Update TASKS.md after verification.

Use stable Rust, explicit units and error context. Keep unsafe code out of the initial implementation. Use rustfmt and Clippy. Prefer small modules and minimal maintained dependencies. Keep application lockfile tracked. No machine-specific paths in source, secrets, generated reports or build outputs in Git. Preserve existing work and current branches. Do not commit or push unless requested.
