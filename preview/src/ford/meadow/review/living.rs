//! Hardware-dependent control. Compare like profiles on the same machine.
use super::*;
fn tails(values: &[u64]) -> [u64; 3] {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    [50, 95, 99].map(|p| sorted[(p * sorted.len()).div_ceil(100) - 1])
}
#[test]
fn nearest_rank_keeps_rare_slow_frames() {
    assert_eq!(tails(&(1..=100).rev().collect::<Vec<_>>()), [50, 95, 99]);
    assert_eq!(tails(&[21, 32, 12]), [21, 32, 32]);
}
#[cfg(windows)]
fn high_water() -> Option<u64> {
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id()),
        ])
        .output()
        .ok()?;
    String::from_utf8(output.stdout).ok()?.trim().parse().ok()
}
#[cfg(not(windows))]
fn high_water() -> Option<u64> {
    None
}

#[test]
#[ignore = "Needs a GPU. Run the release profile, single test thread, --nocapture"]
fn living_world_frames() -> Result<(), Box<dyn std::error::Error>> {
    let terrain = observer_content::read_terrain(
        &include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
        ))[..],
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let adapter = gpu.adapter.get_info();
    let cap = [36, 12, 16, 30, 24];
    let house = City::house_walk(cap)?;
    let game = City::league_visit(cap, province::Extent::Village)?;
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        let color = gpu.texture(w, h, false);
        let depth = gpu.texture(w, h, true);
        for (name, base, speed) in [
            ("crowding", &house, 0),
            ("stadium", &game, 12),
            ("crossings", &game, 1),
        ] {
            let mut m = Meadow::from_city(base.clone());
            m.refresh();
            m.tool = Inspect;
            m.paused = speed == 0;
            m.speed = speed.max(1);
            m.clock = 0.;
            if name == "crowding" {
                m.walk_stop = Some(0);
                m.walk_jump(14);
                assert!(m.selected.is_some());
            } else {
                m.camera.target = point(tile(56, 36).unwrap());
                m.camera.radius = 24.;
                m.zoom = 24.;
            }
            let start_tick = m.city.world.ticks;
            let home = m.city.district_number();
            let mut frames = vec![];
            let mut simulation = vec![];
            let mut draws = vec![];
            let mut changes = vec![];
            let mut first = 0;
            for i in 0..=100 {
                let total = Instant::now();
                if name == "crossings" && i > 0 {
                    let begin = Instant::now();
                    m.city.enter_district(home + i % 2)?;
                    m.refresh();
                    changes.push(begin.elapsed().as_micros() as u64);
                }
                let sim = Instant::now();
                if i > 0 {
                    m.tick(0.25);
                    simulation.push(sim.elapsed().as_micros() as u64);
                }
                let begin = Instant::now();
                m.render(&mut gpu, w, h);
                gpu.draw(&color, &depth, &m.surface_camera(), m.hour(), m.time());
                gpu.device.poll(wgpu::Maintain::Wait);
                let draw = begin.elapsed().as_micros() as u64;
                let elapsed = total.elapsed().as_micros() as u64;
                if i == 0 {
                    first = elapsed;
                } else {
                    draws.push(draw);
                    frames.push(elapsed);
                }
            }
            assert_eq!(m.city.world.ticks - start_tick, u64::from(speed) * 25);
            let mut control = base.clone();
            for _ in 0..25 * speed {
                control.step();
            }
            assert!(
                control.encode()? == m.city.encode()?,
                "{name} changed world"
            );
            println!(
                "FRAME {}",
                json!({
                    "name":name, "gpu":adapter.name,"driver":adapter.driver_info,"backend":format!("{:?}",adapter.backend),
                    "cpu":std::env::var("PROCESSOR_IDENTIFIER").ok(),
                    "width":w,"height":h,"profile_debug_assertions":cfg!(debug_assertions),
                    "speed":speed,"seed":base.world.seed,"start_tick":start_tick,"weather":base.weather(),
                    "radius":m.camera.radius,"target":m.camera.target.to_array(),
                    "yaw":m.camera.yaw,"pitch":m.camera.pitch,"first_frame_us":first,
                    "frames":frames.len(),"frame_us":tails(&frames),"simulation_us":tails(&simulation),"render_us":tails(&draws),
                    "crossing_us":(!changes.is_empty()).then(||tails(&changes)),
                    "peak_process_bytes":high_water()
                })
            );
        }
    }
    Ok(())
}
