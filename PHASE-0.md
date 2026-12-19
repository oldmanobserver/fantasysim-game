# Fantasy Observer | Phase 0

These files merge into two existing sibling clones. Copy the contents of each folder into its matching repository, preserving other files and any local edits. If a .gitignore already exists, add /target/ to it. A previous installation of the unmodified initialization package can use this updated TASKS.md. Git metadata, READMEs and 2026/ are intentionally absent.

## Windows Quick Start

Use 64-bit stable Rust with Cargo, rustfmt and Clippy, Visual Studio Build Tools with Desktop development with C++ and a Windows SDK, and a current graphics driver. The first build downloads locked dependencies. The cloud build used Rust 1.100.1. Use Rust 1.88 or later subject to dependency requirements.

1. Double-click Verify.cmd. The final line gives the path of the review ZIP under target/reviews. A successful full run contains three 1280 by 720 PNGs, JSON adapter and timing data, and check logs. Share that ZIP for diagnosis if a check fails.
2. Double-click Play.cmd to launch the viewer. Drag left to orbit, drag right to pan, scroll to zoom. Press 1 for overhead, 2 for street, R to reset and Esc to quit. Resize, minimize and restore as a native window smoke test.
3. For automated runs use PowerShell directly from the game root. The CMD shortcuts pause for interactive use.

~~~powershell
.\scripts\Verify.ps1
.\scripts\Verify.ps1 -HeadlessOnly
.\scripts\Verify.ps1 -ItemsRoot ..\fantasysim-items
cargo run --locked -p observer-runner -- ../fantasysim-items/fixtures/observer/v1/terrain.json
cargo run --locked -p observer-preview -- ../fantasysim-items/fixtures/observer/v1/terrain.json --capture target/manual
~~~

## Boundaries

The runner exercises the pure simulation with a scripted delivery and checked content. The preview independently renders static geometry. It has no live economy, construction or save system. The camera is free and can pass through terrain. The visual prototype tests input, scene scale and capture. It is not an art approval build.

## X01 route

Use seed 46 and the default fixture. Compare the overhead river and tower location, street gate and flag visibility, then reset to inspect the winding approach. All three views must have finite perspective and visible geometry. Check continuity of landmarks, not identical pixel hashes between devices. Future tunnel route goes beneath the tower footprint and checks portal occlusion. Future canopy route rises above the same footprint and checks layer visibility. Both require later layered geometry.

## Cloud verification

Tested using Linux, PowerShell 7 and software Vulkan. The Windows MSVC target passed cargo check for all targets. Native Windows linking, desktop interaction and hardware timing remain local checks. For each pose we discard three warm-up frames and measure ten synchronized draw calls, excluding PNG encoding. These development measurements do not predict production frame rate.
