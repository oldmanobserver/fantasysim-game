// The two profiles use the same deterministic path and animation clock.
// Elapsed times include synchronization, not display presentation or PNG encoding.
use crate::gpu::Gpu;
use serde_json::json;
use std::{error::Error, path::Path, time::Instant};

#[cfg(target_os = "windows")]
fn peak_bytes() -> Option<u64> {
    let command = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &command])
        .output()
        .ok()?;
    std::str::from_utf8(&output.stdout)
        .ok()?
        .trim()
        .parse()
        .ok()
}
#[cfg(not(target_os = "windows"))]
fn peak_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let value = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?;
    Some(value.parse::<u64>().ok()? * 1024)
}
pub fn measure(g: &mut Gpu, out: &Path) -> Result<(), Box<dyn Error>> {
    let mut profiles = Vec::new();
    let probes = observer_sim::site::verify()?;
    let mut peak_buffers = 0;
    for (width, height, reduced, budget) in [(1280, 720, true, 33.34), (1920, 1080, false, 16.7)] {
        let color = g.texture(width, height, false);
        let depth = g.texture(width, height, true);
        g.reset_site(reduced);
        for pass in ["cold_region", "warm_return"] {
            let mut samples = Vec::new();
            let mut costs = vec![];
            for time in [
                0., 3., 6., 9., 12., 14., 16., 19., 22., 25., 28., 30., 33., 36., 39., 42., 44.,
                47., 50., 54.,
            ] {
                let (cam, hour) = g.tour(time);
                let start = Instant::now();
                g.draw(&color, &depth, &cam, hour, time - 33.);
                g.device.poll(wgpu::Maintain::Wait);
                let ms = start.elapsed().as_secs_f64() * 1000.;
                costs.push(ms);
                peak_buffers = peak_buffers.max(g.resident_bytes());
                samples.push(json!({"seconds":time,"hour":hour,"target":cam.target.to_array(),"radius":cam.radius,"yaw":cam.yaw,"pitch":cam.pitch,"prepare_ms":g.prepare_ms,"frame_ms":ms}));
            }
            costs.sort_by(f64::total_cmp);
            profiles.push(json!({"viewport":[width,height],"shadows":!reduced,"pass":pass,"p95_ms":costs[18],"p99_ms":costs[19],"worst_ms":costs[19],"trial_budget_ms":budget,"within_trial":costs[18]<=budget,"samples":samples}));
        }
    }
    let report = json!({"profiles":profiles,"x04_probes":probes,"peak_working_set_bytes":peak_bytes(),"peak_resident_cell_vertex_bytes":peak_buffers,"notes":"20 synchronized route samples per run. Cold resets terrain and vegetation, warm reuses final residency. Excludes window presentation. Cell bytes exclude textures, transient and driver allocations."});
    std::fs::write(
        out.join("walkthrough.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
