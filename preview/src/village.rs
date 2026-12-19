use crate::{
    actors::{rod, troupe},
    cottage,
    scene::{self, Camera, Cell, Mesh},
};
use glam::Vec3 as V;
use observer_content::{cottage::Row, Terrain};
use observer_sim::site;
use std::f32::consts::{FRAC_PI_2, TAU};
pub const SHOP: f32 = site::ANCHOR as f32 / 100.;
pub const TEAL: [f32; 3] = [0.011, 0.99, 0.982];
const OAK: [f32; 3] = [0.18, 0.061, 0.019];
const LIGHT: [f32; 3] = [1., 0.52, 0.088];
pub fn level(t: &Terrain) -> f32 {
    0.55 + 24. * t.crossing.farm_grade
}
fn plot(i: usize) -> (f32, f32, f32) {
    let s = if i < 6 { 1. } else { -1. };
    (SHOP + 2. - 12. * (i % 6) as f32, 10. - 6. * s, s)
}
fn marker(t: &Terrain) -> V {
    let i = t.village.marker_plot;
    let (x, z, s) = plot(i);
    let h = Row::new(&t.cottage, &t.materials).plots[i];
    V::new(x + s * h.door_cm as f32 * 0.01, level(t), z)
}
fn beacon(m: &mut Mesh, p: V, c: [f32; 3]) {
    rod(m, p, p + V::Y * 2.46, 0.081, 0.062, OAK);
    m.ring((p + V::Y * 2.42).to_array(), 0.185, 0.185, 0.07, 8, OAK);
    m.ring((p + V::Y * 2.49).to_array(), 0.132, 0.152, 0.31, 8, c);
    m.ring((p + V::Y * 2.80).to_array(), 0.24, 0., 0.25, 8, OAK);
}
pub fn build(m: &mut Mesh, t: &Terrain, cell: Cell) {
    let y = level(t);
    let here = |x, z| scene::cell(V::new(x, y, z)) == cell;
    if !(-4..=-1).contains(&cell.0) || !(0..=1).contains(&cell.1) {
        return;
    }
    let row = Row::new(&t.cottage, &t.materials);
    for (i, h) in row.plots.into_iter().enumerate() {
        let (x, z, s) = plot(i);
        if !here(x, z) {
            continue;
        }
        m.0.extend(cottage::placed(h, x, y, z, s).0);
        beacon(m, V::new(x + 5. * s, y, z + s * 3.74), LIGHT);
        // Pairs of timber standards hold the festival garlands above the cart lane.
        if i < 6 && i % 2 == 1 {
            let at = |f: f32| {
                V::new(
                    x + 5.65,
                    y + 4.5 - 0.87 * (f * std::f32::consts::PI).sin(),
                    6.65 + 6.7 * f,
                )
            };
            for f in [0., 1.] {
                let a = at(f);
                rod(m, a - V::Y * 4.55, a + V::Y * 0.18, 0.083, 0.056, OAK)
            }
            for j in 0..14 {
                let a = at(j as f32 / 14.);
                let b = at((j + 1) as f32 / 14.);
                rod(m, a, b, 0.019, 0.019, OAK);
                let mid = (a + b) * 0.5;
                if j % 3 == 0 {
                    rod(m, mid, mid - 0.195 * V::Y, 0.084, 0.069, LIGHT)
                } else {
                    m.tri(
                        a.to_array(),
                        b.to_array(),
                        (mid - V::Y * 0.42).to_array(),
                        if j % 2 == 0 {
                            [0.66, 0.055, 0.02]
                        } else {
                            [0.033, 0.26, 0.38]
                        },
                    )
                }
            }
        }
        if i == 0 {
            let sign = V::new(x - 3.76, y + 2.97, z + 0.2);
            rod(m, sign, sign + V::Z * 1.42, 0.061, 0.061, OAK);
            let p = sign + V::Z * 0.99;
            rod(m, p, p - 0.37 * V::Y, 0.03, 0.03, OAK);
            let coin = p - V::Y * 0.61;
            rod(
                m,
                coin - V::X * 0.065,
                coin + V::X * 0.065,
                0.419,
                0.419,
                OAK,
            );
            rod(
                m,
                coin - V::X * 0.072,
                coin + V::X * 0.072,
                0.328,
                0.328,
                [0.97, 0.48, 0.042],
            );
        }
        if i == t.village.marker_plot {
            let a = marker(t) + V::new(1.33 * s, 0., 2.35 * s);
            beacon(m, a, TEAL);
            for j in 0..4 {
                let ang = j as f32 * FRAC_PI_2;
                let p = a + V::Y * 3.65;
                let tip = |v: f32| p + V::new(v.sin() * 0.27, v.cos() * 0.45, 0.);
                rod(m, tip(ang), tip(ang + FRAC_PI_2), 0.051, 0.051, TEAL);
            }
        }
        for side in [-1., 1.] {
            for n in 0..7 {
                let a = x + side * (1.25 + n as f32 * 0.48);
                if (a - x - s * h.door_cm as f32 / 100.).abs() < 1.15 {
                    continue;
                }
                let p = V::new(a, y, z + s * (2.58 + 0.17 * (a * 2.).cos()));
                m.ring(p.to_array(), 0.37, 0.22, 0.42, 7, [0.074, 0.28, 0.037]);
                m.ring(
                    (p + V::Y * 0.4).to_array(),
                    0.11,
                    0.07,
                    0.127,
                    6,
                    if n % 2 == 0 {
                        [0.94, 0.14, 0.08]
                    } else {
                        [1., 0.69, 0.056]
                    },
                );
            }
        }
    }
    if here(-31., -2.) {
        let p = V::new(-31., scene::ground(t, -31., -2.), -2.);
        m.ring(
            (p - V::Y * 1.0).to_array(),
            2.55,
            1.56,
            8.6,
            20,
            [2., 6., 0.62],
        );
        for h in [0.62, 4.1, 7.41] {
            m.ring(
                (p + V::Y * h).to_array(),
                2.52 - h * 0.109,
                2.51 - h * 0.109,
                0.19,
                24,
                OAK,
            )
        }
        m.ring(
            (p + V::Y * 7.58).to_array(),
            2.11,
            0.,
            2.89,
            24,
            [4., 6., 0.53],
        );
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let d = V::new(a.sin(), 0., a.cos());
            let w = p + d * 1.93 + V::Y * 4.64;
            rod(m, w, w + V::Y * 0.84, 0.23, 0.23, [0.035, 0.12, 0.145])
        }
        let a = p + V::Z * 2.36;
        rod(m, a, a + V::Y * 2.32, 0.68, 0.56, OAK);
    }
    if here(SHOP, 0.) {
        // A recessed stone gallery under the shop. Both views share X04 coordinates.
        let bottom = y + site::TUNNEL.floor as f32 / 100.;
        let top = y + site::TUNNEL.ceiling as f32 / 100.;
        for z in [-1.4, 1.4] {
            for (i, h) in [bottom, top].into_iter().enumerate() {
                let p = V::new(SHOP, h, z);
                let end = p + V::X * 10.;
                let start = p - V::X * 10.;
                let q = V::Z * (-2. * z);
                let col = if i == 0 {
                    [0.33, 0.216, 0.117]
                } else {
                    [0.16, 0.107, 0.079]
                };
                if z < 0. {
                    quad(m, [start, end, end + q, start + q], col)
                }
            }
            for j in -5..5 {
                let p = V::new(SHOP + j as f32 * 2., bottom, z);
                quad(
                    m,
                    [p, p + 2. * V::X, p + 2. * V::X + 3.2 * V::Y, p + 3.2 * V::Y],
                    [0.31, 0.27, 0.22],
                );
                rod(m, p, p + 3.2 * V::Y, 0.14, 0.14, OAK);
                if z < 0. {
                    rod(
                        m,
                        p + V::Y * 3.02,
                        p + V::Y * 3.02 + V::Z * 2.8,
                        0.165,
                        0.165,
                        OAK,
                    )
                }
                let a = p + V::Y * 1.88 - V::Z * z * 0.135;
                rod(
                    m,
                    a,
                    a + V::Y * 0.35,
                    0.089,
                    0.097,
                    if j == 0 { TEAL } else { LIGHT },
                );
            }
        }
        for x in [SHOP - 10., SHOP + 10.] {
            let p = V::new(x, bottom, -1.4);
            quad(
                m,
                [
                    p,
                    p + V::Y * 3.2,
                    p + V::Y * 3.2 + V::Z * 2.8,
                    p + V::Z * 2.8,
                ],
                OAK,
            )
        }
        // Mature tree outside the west wall, with protected branches above the roof.
        let trunk = V::new(SHOP - 3.83, y, 0.);
        rod(m, trunk, trunk + V::Y * 9.6, 0.46, 0.21, OAK);
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let p = V::new(
                SHOP + 2.48 * a.cos(),
                y + site::CANOPY.floor as f32 / 100. + 0.33 + 0.39 * (j % 3) as f32,
                1.82 * a.sin(),
            );
            rod(m, trunk + 9.1 * V::Y, p + V::Y * 0.61, 0.18, 0.115, OAK);
            let col = [0.12 + j as f32 * 0.017, 0.39 + j as f32 * 0.027, 0.048];
            m.ring(p.to_array(), 0.84, 2.15, 1.63, 8, col);
            m.ring((p + V::Y * 1.63).to_array(), 2.15, 0.72, 1.4, 8, col)
        }
    }
}
fn quad(m: &mut Mesh, [a, b, c, d]: [V; 4], col: [f32; 3]) {
    m.tri(a.to_array(), b.to_array(), c.to_array(), col);
    m.tri(c.to_array(), d.to_array(), a.to_array(), col)
}
pub fn moving(t: &Terrain, time: f32, eye: V) -> Mesh {
    let mut m = Mesh::default();
    if (eye.x + 59.).abs() < 72. && (eye.z - 10.).abs() < 66. {
        troupe(&mut m, time, level(t), t.village.wardrobe_seed)
    }
    if (eye.x + 31.).abs() > 68. || eye.z.abs() > 68. {
        return m;
    }
    let hub = V::new(-31., scene::ground(t, -31., -2.) + 5.86, 0.75);
    rod(&mut m, hub - 2. * V::Z, hub + 0.33 * V::Z, 0.43, 0.32, OAK);
    for i in 0..4 {
        let a = (i as f32 + 0.48) * FRAC_PI_2 + time * TAU * t.village.mill_rpm / 60.;
        let u = V::new(a.sin(), a.cos(), 0.);
        let v = V::new(a.cos(), -a.sin(), 0.);
        let at = |r: f32, w: f32| hub + r * u + w * v;
        rod(&mut m, hub, at(5.14, 0.), 0.115, 0.078, OAK);
        rod(&mut m, at(1.4, 0.56), at(5., 1.16), 0.042, 0.046, OAK);
        for j in 0..7 {
            let r = 1.4 + j as f32 * 0.51;
            let w = 0.56 + 0.086 * j as f32;
            quad(
                &mut m,
                [
                    at(r, 0.),
                    at(r, w),
                    at(r + 0.508, w + 0.086),
                    at(r + 0.508, 0.),
                ],
                [0.998, 0.76, 0.39],
            );
            rod(&mut m, at(r, 0.), at(r, w + 0.07), 0.04, 0.035, OAK);
        }
    }
    m
}

pub const NAMES: [&str; 10] = [
    "village", "mill", "span", "lane", "marked", "walkers", "night", "planning", "tunnel", "canopy",
];
pub fn pose(t: &Terrain, i: usize) -> Camera {
    let door = marker(t);
    let sign = plot(t.village.marker_plot).2;
    let (x, y, z, radius, pitch, yaw) = match i {
        0 => (-69., 1.7, 10., 67., 1.26, 0.085),
        1 => (-31., 4.67, -2., 19., 0.19, 0.36),
        2 => (-12., 2., 10., 10., 0.035, FRAC_PI_2),
        3 => (-40., 2.4, 10., 18., 0.22, FRAC_PI_2),
        4 => (
            door.x,
            2.64,
            door.z,
            9.3,
            0.109,
            if sign > 0. { 0.31 } else { 3.45 },
        ),
        5 => (-53., 1.43, 9.3, 5.05, 0.115, -0.055),
        6 => (-53., 2.4, 10., 13., 0.079, FRAC_PI_2),
        7 => (-34., 1., 22., 20., 0.98, 0.2),
        8 => (SHOP - 2., -2.42, 0., 7., 0., FRAC_PI_2),
        _ => (SHOP, 9.17, 0., 18., 0.48, 0.42),
    };
    Camera {
        target: V::new(x, y, z),
        radius,
        pitch,
        yaw,
    }
}
pub const DURATION: f32 = 54.;
pub fn tour(t: &Terrain, time: f32) -> (Camera, f32) {
    let keys = [
        (0., 0, 14.),
        (6., 1, 14.),
        (12., 2, 15.),
        (22., 3, 16.),
        (28., 4, 17.),
        (33., 5, 18.),
        (39., 6, 21.),
        (44., 4, 22.),
        (50., 2, 22.),
        (54., 0, 22.),
    ];
    for k in keys.windows(2) {
        let [(a, i, h), (b, j, end)] = [k[0], k[1]];
        if time <= b {
            let f = ((time - a) / (b - a)).clamp(0., 1.);
            let f = f * f * (3. - 2. * f);
            let mut p = pose(t, i);
            let q = pose(t, j);
            let offset = |c: Camera| {
                let (a, b) = c.yaw.sin_cos();
                let (u, v) = c.pitch.sin_cos();
                c.radius * V::new(a * v, u, b * v)
            };
            let mut eye_delta = offset(p).lerp(offset(q), f);
            if i == 0 || j == 0 || i == 1 {
                eye_delta.y += 8. * (std::f32::consts::PI * f).sin()
            }
            p.target = p.target.lerp(q.target, f);
            p.radius = eye_delta.length();
            p.pitch = (eye_delta.y / p.radius).asin();
            p.yaw = eye_delta.x.atan2(eye_delta.z);
            return (p, h + (end - h) * f);
        }
    }
    (pose(t, 0), 22.)
}

#[test]
fn tour_stays_above_lane_and_restores_anchors() {
    let t:Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let row = Row::new(&t.cottage, &t.materials);
    let mut previous = None::<V>;
    for tick in 0..=540 {
        let (c, _) = tour(&t, tick as f32 / 10.);
        let (eye, _) = c.project(&t, 16. / 9., false);
        if let Some(p) = previous {
            assert!(eye.distance(p) < 4., "camera jump {tick}")
        }
        previous = Some(eye);
        for (i, h) in row.plots.iter().enumerate() {
            let (x, z, s) = plot(i);
            assert!(
                (eye.x - x).abs() > h.footprint_cm[0] as f32 / 200. + 0.42
                    || (eye.z - z) * s > 1.35
                    || (eye.z - z) * s < -(h.footprint_cm[1] as f32 / 100. + 0.42)
                    || eye.y > level(&t) + 8.,
                "camera intersects plot {i} at tick {tick} {eye:?}"
            )
        }
    }
    for i in 0..12 {
        let (x, z, _) = plot(i);
        let cell = scene::cell(V::new(x, level(&t), z));
        let mut a = Mesh::default();
        build(&mut a, &t, cell);
        let mut b = Mesh::default();
        build(&mut b, &t, cell);
        assert!(!a.0.is_empty());
        assert_eq!(a.0, b.0);
        assert_eq!(site::address((x * 100.) as i32).0, cell.0);
    }
}
