// G11. Fixed overhead frustum for every density. Only the number of repeated
// districts changes. No population is implied by the number of drawn houses.
use crate::{
    cottage,
    gpu::Gpu,
    scene::{Camera, Mesh},
};
use glam::Vec3;
use observer_content::{cottage::Row, Terrain};
use observer_sim::households::District;
use serde_json::{json, Value};
use std::{error::Error, path::Path, time::Instant};
pub fn view() -> Camera {
    Camera {
        target: Vec3::new(0., 0.6, 0.),
        yaw: 0.,
        pitch: 1.46,
        radius: 131.,
    }
}
pub fn layout(t: &Terrain, n: usize) -> Mesh {
    let mut m = Mesh::default();
    let mut plane = |y, z, d, c| {
        let a = [-100., y, z - d];
        let b = [100., y, z - d];
        let e = [-100., y, z + d];
        let f = [100., y, z + d];
        m.tri(a, e, b, c);
        m.tri(b, e, f, c)
    };
    // Shared edges keep the long overhead view free of depth fighting.
    let mut low = -110.;
    for j in 0..n {
        let z = (j as f32 - (n - 1) as f32 * 0.5) * 24.;
        let high = z - 1.48;
        plane(
            0.55,
            (high + low) * 0.5,
            (high - low) * 0.5,
            [0.21, 0.40, 0.07],
        );
        plane(0.55, z, 1.48, [0.71, 0.42, 0.21]);
        low = z + 1.48;
    }
    plane(
        0.55,
        (110. + low) * 0.5,
        (110. - low) * 0.5,
        [0.21, 0.40, 0.07],
    );
    let row = Row::new(&t.cottage, &t.materials);
    for j in 0..n {
        let z = (j as f32 - (n - 1) as f32 * 0.5) * 24.;
        for (i, h) in row.plots.iter().enumerate() {
            m.0.extend(cottage::placed(*h, (i as f32 - 5.5) * 12., 0.55, z - 4.9, 1.).0)
        }
    }
    m
}
fn summary(mut data: Vec<f64>) -> Value {
    let runs = data.clone();
    data.sort_by(f64::total_cmp);
    json!({"ms":runs,"median_ms":data[2],"worst_ms":data[4]})
}
pub fn measure(g: &mut Gpu, out: &Path) -> Result<(), Box<dyn Error>> {
    let color = g.texture(1920, 1080, false);
    let depth = g.texture(1920, 1080, true);
    let (seed, counts) = g.district_config();
    let mut matrix = Vec::new();
    for (n, homes) in [(1, 0), (2, 0), (4, 0), (2, counts[1]), (2, counts[3])] {
        let mut cold = vec![];
        let mut warm = vec![];
        let mut sim = vec![];
        let mut build = vec![];
        let mut expected = District::new(seed, homes);
        expected.daily(30);
        for run in 0..6 {
            g.reset_site(false);
            let mut d = District::new(seed, homes);
            let start = Instant::now();
            g.district_scene(n);
            let setup = start.elapsed().as_secs_f64() * 1000.;
            for step in 0..2 {
                let now = Instant::now();
                d.advance(15);
                let simulation = now.elapsed().as_secs_f64() * 1000.;
                g.draw(&color, &depth, &view(), 14., 0.);
                g.device.poll(wgpu::Maintain::Wait);
                let elapsed = now.elapsed().as_secs_f64() * 1000.;
                if run > 0 {
                    if step == 0 {
                        cold.push(elapsed + setup);
                        build.push(setup)
                    } else {
                        warm.push(elapsed);
                        sim.push(simulation)
                    }
                }
            }
            if d != expected {
                return Err("observed state differs from daily headless reference".into());
            }
        }
        matrix.push(json!({"districts":n,"houses":12*n,"residents":4*homes,"cold":summary(cold),"warm":summary(warm),"simulation":summary(sim),"build":summary(build),"daily_equivalent":true}));
    }
    // Same exit and return as the final jump in the Living Village tour.
    let mut modes = vec![];
    for reuse in [false, true] {
        let mut times = vec![];
        let mut prepare = vec![];
        let mut hits = 0;
        let mut rebuilt = 0;
        let mut peak = 0;
        for run in 0..6 {
            g.reset_site(false);
            g.reuse = reuse;
            for (index, time) in [54., 50., 54.].into_iter().enumerate() {
                let (c, h) = g.tour(time);
                let start = Instant::now();
                g.draw(&color, &depth, &c, h, time - 33.);
                g.device.poll(wgpu::Maintain::Wait);
                let elapsed = start.elapsed().as_secs_f64() * 1000.;
                peak = peak.max(g.resident_bytes());
                if run > 0 && index == 2 {
                    times.push(elapsed);
                    prepare.push(g.prepare_ms);
                    hits += g.hits;
                    rebuilt += g.generated;
                }
            }
        }
        if times.len() != 5 || (reuse && hits == 0) {
            return Err("missing matched return probes".into());
        }
        modes.push(json!({"cache":reuse,"return_frame":summary(times),"prepare":summary(prepare),"hits":hits,"regenerated":rebuilt,"peak_mesh_bytes":peak}));
    }
    let improvement = modes[0]["prepare"]["median_ms"].as_f64().unwrap()
        - modes[1]["prepare"]["median_ms"].as_f64().unwrap();
    let report = json!({"seed":seed,"viewport":[1920,1080],"warmup":1,"runs":5,"matrix":matrix,"return_test":modes,"median_prepare_saved_ms":improvement,"days_per_frame":15});
    std::fs::write(
        out.join("density.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}
#[test]
fn density_changes_geometry() {
    let t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    assert_eq!(layout(&t, 4).0.len() - 6, 4 * (layout(&t, 1).0.len() - 6))
}
