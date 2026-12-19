// G07 surveyed crossing. X runs along the lane, Z across it, Y is elevation in metres.
use crate::scene::{ground, Camera, Mesh};
use glam::Vec3;
use observer_content::Terrain;
type P = [f32; 3];
const RAIL: f32 = 1.69;
const HALF: f32 = 1.86;
const STEP: f32 = 0.25;

pub fn view(i: usize) -> Camera {
    let (x, y, z, radius, pitch, yaw) = match i % 4 {
        0 => (-8., 1.16, 10., 14., 0.24, 0.44),
        1 => (-9., 1.7, 10., 9.6, 0.035, 1.57),
        2 => (-23., 1.3, 10., 15., 0.39, -2.16),
        _ => (-16., 1., 10., 34., 1.27, 0.),
    };
    Camera {
        target: Vec3::new(x, y, z),
        radius,
        pitch,
        yaw,
    }
}
fn crown(x: f32) -> f32 {
    let d = (x + 8.).abs();
    0.55 + 0.11 * (8. - d.max(1.)).max(0.)
}
// Tie the cut and fill into the original banks beyond the shoulder.
pub fn grade(t: &Terrain, x: f32, z: f32, original: f32) -> f32 {
    let offset = (z - 10.).abs();
    let pad = ((-x - 16.) / 8.).clamp(0., 1.)
        * ((x + 136.) / 19.).clamp(0., 1.)
        * ((42. - offset) / 16.).clamp(0., 1.);
    let plateau = 0.55 + (-x - 16.).clamp(0., 24.) * t.crossing.farm_grade;
    let original = original + (plateau - original) * pad;
    let farm = (-x - 16.).clamp(0., 24.);
    let width = 3. + (farm * 1.5).min(5.);
    let weight = ((width + 4. - offset) / 4.).clamp(0., 1.)
        * ((x + 40.) / 2.).clamp(0., 1.)
        * ((4. - x) / 3.).clamp(0., 1.);
    if weight == 0. {
        return original;
    }
    let d = (x + 8.).abs();
    let terrain = if d < 5. {
        let edge = t.valley.river_width_m * 0.5;
        if d < edge {
            0.24 - (edge - d).min(1.) * 0.89
        } else {
            0.24 + (crown(-13.) - 0.24) * (d - edge) / (5. - edge)
        }
    } else {
        crown(x) + farm * t.crossing.farm_grade + 0.025 * farm.min(3.) * (offset - 2.).max(0.)
    };
    original + (terrain - original) * weight
}
pub fn surface(t: &Terrain, x: f32, z: f32) -> f32 {
    let y = ground(t, x, z);
    if (x + 8.).abs() <= 5. && (z - 10.).abs() <= HALF {
        y.max(crown(x))
    } else {
        y
    }
}
fn soffit(x: f32) -> f32 {
    let u = (x + 8.) / 4.;
    if u.abs() > 1. {
        -0.64
    } else {
        0.12 + 0.93 * (1. - u * u).sqrt()
    }
}
fn quad(m: &mut Mesh, [a, b, c, d]: [P; 4], col: P) {
    if col[0] == 5. || col[0] == 6. {
        let n = (Vec3::from(b) - Vec3::from(a))
            .cross(Vec3::from(d) - Vec3::from(a))
            .abs();
        for [x, y, z] in [a, b, c, a, c, d] {
            let (u, v) = if n.y > n.x.max(n.z) {
                (x, z)
            } else if n.z > n.x {
                (x, y)
            } else {
                (z, y)
            };
            m.0.push([x, y, z, col[0], u * 0.58, v * 0.65])
        }
        return;
    }
    m.tri(a, b, c, col);
    m.tri(a, c, d, col);
}
// Two end sections, each with independently fitted top and bottom surfaces.
fn block(m: &mut Mesh, ends: [[f32; 3]; 2], z: f32, w: f32, col: P) {
    let section = |[x, b, t]: P| [[x, b, z - w], [x, t, z - w], [x, t, z + w], [x, b, z + w]];
    let [a, b] = ends.map(section);
    for i in 0..4 {
        let j = (i + 1) % 4;
        // The deck itself carries the dirt material. No offset overlay at either joint.
        let face = if i == 1 && col[0] == 15. {
            col
        } else if col[0] == 15. {
            [5., 0., 0.]
        } else {
            col
        };
        quad(m, [a[i], a[j], b[j], b[i]], face);
    }
    let col = if col[0] == 15. { [5., 0., 0.] } else { col };
    quad(m, a, col);
    quad(m, b, col)
}
fn post(m: &mut Mesh, x: f32, y: f32, z: f32, r: f32, h: f32, col: P) {
    block(m, [x - r, x + r].map(|u| [u, y, y + h]), z, r, col)
}
fn rail_nodes(t: &Terrain, z: f32) -> Vec<[f32; 2]> {
    (0..=12)
        .map(|i| {
            let x = -38. + 2. * i as f32;
            [x, ground(t, x, z)]
        })
        .collect()
}
pub fn build(m: &mut Mesh, t: &Terrain, cell: (i32, i32)) {
    if !matches!(cell, (0, 0) | (-1, 0)) {
        return;
    }
    let cap = [0.60, 0.49, 0.34];
    let wood = [6., 0., 0.];
    for sign in [-1., 1.] {
        let z = 10. + sign * 2.25;
        let nodes = rail_nodes(t, z);
        for &[x, y] in &nodes {
            if crate::scene::cell(Vec3::new(x, y, z)) != cell {
                continue;
            }
            post(m, x, y - 0.16, z, 0.094, 1.26, wood);
            post(m, x, y + 1.08, z, 0.108, 0.07, [0.39, 0.19, 0.065]);
        }
        for pair in nodes.windows(2) {
            if crate::scene::cell(Vec3::new(pair[0][0], 0., z)) != cell {
                continue;
            }
            for h in [0.4, 0.86] {
                block(
                    m,
                    [pair[0], pair[1]].map(|[x, y]| [x, y + h, y + h + 0.125]),
                    z,
                    0.062,
                    wood,
                )
            }
        }
    }
    if cell != (0, 0) {
        return;
    }
    for i in 0..40 {
        let x = -13. + i as f32 * STEP;
        let xs = [x, x + STEP];
        block(
            m,
            xs.map(|u| [u, soffit(u), crown(u)]),
            10.,
            HALF,
            [15., 0., 0.],
        );
        for s in [-1., 1.] {
            let z = 10. + s * RAIL;
            block(
                m,
                xs.map(|u| [u, crown(u) - 0.01, crown(u) + 0.61]),
                z,
                0.166,
                [5., 0., 0.],
            );
            block(
                m,
                [x + 0.003, x + STEP - 0.003].map(|u| [u, crown(u) + 0.61, crown(u) + 0.701]),
                z,
                0.20,
                cap,
            );
            if (-12.0..-4.0).contains(&x) {
                let k = if i % 2 == 0 { 0. } else { 0.074 };
                block(
                    m,
                    [x + 0.006, x + STEP - 0.006].map(|u| [u, soffit(u), soffit(u) + 0.205]),
                    10. + s * HALF,
                    0.057,
                    [0.62 - k, 0.51 - k, 0.37 - k],
                );
            }
        }
    }
    for x in [-12.75, -3.25] {
        for z in [10. - RAIL, 10. + RAIL] {
            let y = crown(x);
            post(m, x, y - 0.18, z, 0.23, 1.07, [5., 0., 0.]);
            post(m, x, y + 0.89, z, 0.263, 0.10, cap);
            post(m, x, y + 0.99, z, 0.134, 0.24, [1., 0.60, 0.14]);
            post(m, x, y + 1.23, z, 0.17, 0.05, [0.15, 0.095, 0.05]);
            m.ring([x, y + 1.28, z], 0.21, 0., 0.18, 4, [0.22, 0.12, 0.053]);
        }
    }
}
pub fn audit(t: &Terrain) -> Result<serde_json::Value, String> {
    let mut peak = 0_f32;
    let mut gap = 0_f32;
    let mut crossfall = 0_f32;
    for z in [8.6, 10., 11.4] {
        for x in [-13., -3.] {
            gap = gap.max((ground(t, x, z) - crown(x)).abs());
        }
        let mut last = surface(t, -38., z);
        for i in 1..=380 {
            let x = -38. + i as f32 / 10.;
            let h = surface(t, x, z);
            peak = peak.max((h - last).abs() * 10.);
            crossfall = crossfall.max((h - surface(t, x, 10.)).abs());
            last = h;
        }
    }
    let mut rail_clearance = f32::MAX;
    for z in [7.75, 12.25] {
        for p in rail_nodes(t, z).windows(2) {
            for i in 0..=20 {
                let u = i as f32 / 20.;
                let foot = ground(t, p[0][0] + u * 2., z);
                rail_clearance = rail_clearance.min(p[0][1] * (1. - u) + p[1][1] * u + 0.4 - foot);
            }
        }
    }
    let clearance = (0..=8)
        .map(|i| soffit(-9. + i as f32 * STEP) - 0.24)
        .fold(f32::MAX, f32::min);
    let lane = 2. * (RAIL - 0.263);
    if peak > 0.1201
        || gap > 0.005
        || crossfall > 0.01
        || clearance < 0.70
        || lane < 2.8
        || rail_clearance < 0.25
    {
        return Err(format!("Crossing outside tolerance: grade {peak}, join {gap}, lateral {crossfall}, headroom {clearance}, lane {lane}, fence {rail_clearance}"));
    }
    Ok(
        serde_json::json!({"length_m":38,"max_grade_percent":peak*100.,"max_join_gap_m":gap,"max_lateral_delta_m":crossfall,"min_lane_m":lane,"water_headroom_center_2m":clearance,"lowest_rail_clearance_m":rail_clearance}),
    )
}
#[test]
fn crossing_limits() {
    let mut t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    for grade in [0.035, 0.095] {
        t.crossing.farm_grade = grade;
        for width in [2., 4.5, 7.] {
            t.valley.river_width_m = width;
            audit(&t).unwrap();
        }
    }
    t.crossing.farm_grade = 0.18;
    assert!(audit(&t).is_err())
}

#[test]
fn continuous_rendered_deck() {
    let t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut mesh = Mesh::default();
    build(&mut mesh, &t, (0, 0));
    let deck: Vec<_> = mesh.0.iter().filter(|p| p[3] == 15.).collect();
    assert_eq!(deck.len(), 40 * 6);
    for (i, q) in deck.as_chunks::<6>().0.iter().enumerate() {
        let x = -13. + i as f32 * STEP;
        assert_eq!(q[0][0], x);
        assert_eq!(q[2][0], x + STEP);
        for p in q {
            assert!((p[1] - surface(&t, p[0], 10.)).abs() < 0.0001);
            if p[0] == -13. || p[0] == -3. {
                assert!((p[1] - ground(&t, p[0], p[2])).abs() < 0.0001);
            }
        }
    }
}
