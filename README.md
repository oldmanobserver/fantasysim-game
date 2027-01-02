# Fantasy Observer

Press **F9** to report a bug or suggest a feature. **Insert** now loads a save. See [feedback and privacy](Alder-Vale.md#sending-feedback).

On Windows, double-click `fantasy-observer.exe`. The default terrain is embedded at build time.
To build from source, place `fantasysim-items` and `observer-sim` beside `fantasysim-game` and run
`cargo build --locked --release -p observer-preview` from the game root.
The preview and runner use the current local engine checkout. Record its commit alongside the game commit for reproducible builds. Packaged players need neither source checkout.

Run `./scripts/Verify.ps1 -Release` for both workspaces, replay, captures and performance checks. Add `-FunctionalOnly` to keep the build, lint, tests, replay and graphics checks while deferring the separate performance suite. For just the release test suites run these commands from the game root.

```powershell
cargo test --release --workspace --locked
cargo test --release --workspace --locked --manifest-path ../observer-sim/Cargo.toml
```

Historical engine paths such as `sim/src` are relative to `../observer-sim`. Run historical engine-only Cargo commands there.

The executable is in `target/release`. Developers can also use `Play.cmd` or pass a custom terrain JSON path as the first argument.

Hover over a busy street and press U to see nearby residents. On a surface road press N to ride. Use Y to visit a working pasture. Press Z to visit a developed market square or M to see a windmill. V hides the controls. In Alder Vale, open Treasury with F, Goals with O and Council with P. Find institutions under Civic > More services. Treasury includes Bank & property. Goals includes further study, wonders and city records. Council includes resident journals and diplomacy. See [production controls and limits](Production.md). Start with [desktop prompts and verification](START-HERE.md), [current work](docs/observer/TASKS.md) and [the implementation plan](docs/observer/PLAN.md). See [Alder Vale](Alder-Vale.md) for controls. [Build underground and in the canopy](Three-Neighborhoods.md) directly in Free Build. F4 cycles levels. Choose a Keep, Refuge or Citadel from Civic. Press C for [expeditions and defense](The-Breach.md). Press L for [Lantern Street](Lantern-Street.md) markets, customs and utilities. Press H for [Generations](Generations.md). Press F1 for an optional village start or J for the [Creator and Last Ferry](Creator.md). Keep both sibling repositories available for source builds.
