//! Market square sun fountain. Profiles follow the outside of each basin,
//! turn over the lip, then descend to the water line on the inside.
use super::*;
use std::f32::consts::TAU;

const GOLD: Color = [0.93, 0.446, 0.041];
const GILT: Color = [1., 0.728, 0.138];
const LIME: Color = [0.79, 0.642, 0.421];
const COPPER: Color = [0.035, 0.243, 0.228];
const SHADOW: Color = [0.195, 0.153, 0.116];
const LIGHT: Color = [19., 1., 0.];

fn radial(turn: f32) -> V {
    let (s, c) = (turn * TAU).sin_cos();
    V::new(s, 0., c)
}

// The material belongs to the strip leading to each profile point.
// Emit our own water triangles since Mesh::ring uses the last two color
// components of tagged materials as cylindrical texture coordinates.
fn profile(m: &mut Mesh, p: V, n: usize, base: (f32, f32), points: &[(f32, f32, Color)]) {
    for i in 0..n {
        let a = radial(i as f32 / n as f32);
        let b = radial((i + 1) as f32 / n as f32);
        let (mut r, mut y) = base;
        for &(radius, h, color) in points {
            let below = p + V::Y * y;
            let above = p + V::Y * h;
            let start = below + a * r;
            let end = below + b * r;
            let tint = if color == LIME {
                color.map(|q| q * (0.8 + 0.24 * noise(i as u32 + 39)))
            } else {
                color
            };
            if radius == 0. {
                m.tri(start.to_array(), end.to_array(), above.to_array(), tint);
            } else {
                quad(
                    m,
                    [start, end, above + b * radius, above + a * radius],
                    tint,
                );
            }
            (r, y) = (radius, h)
        }
    }
}

fn stream(m: &mut Mesh, p: V, dir: V, start: (f32, f32), end: (f32, f32), rise: f32) {
    let tangent = V::new(dir.z, 0., -dir.x);
    let point = |t: f32| {
        let center = p
            + dir * (start.0 + (end.0 - start.0) * t)
            + V::Y * (start.1 + (end.1 - start.1) * t + 4. * rise * t * (1. - t));
        let width = 0.018 - 0.007 * t;
        let normal = (dir * (end.1 - start.1 + 4. * rise * (1. - 2. * t))
            - V::Y * (end.0 - start.0))
            .normalize();
        [
            center + tangent * width,
            center + normal * width,
            center - tangent * width,
            center - normal * width,
        ]
    };
    let mut last = point(0.);
    for j in 1..=8 {
        let here = point(j as f32 * 0.125);
        for i in 0..4 {
            let k = (i + 1) % 4;
            quad(
                m,
                [last[i], here[i], here[k], last[k]],
                [21., 0.77 + i as f32 * 0.12, 0.],
            );
        }
        last = here;
    }
    let splash = p + dir * end.0 + V::Y * (end.1 + 0.009);
    profile(
        m,
        splash,
        6,
        (0.085, 0.),
        &[(0.044, 0.013, [21., 0.7, 0.]), (0., 0.052, [21., 1.2, 0.])],
    );
}

pub(super) fn draw(m: &mut Mesh, p: V) {
    profile(
        m,
        p,
        24,
        (1.372, 0.),
        &[
            (1.362, 0.07, ROCK),
            (1.26, 0.088, LIME),
            (1.233, 0.154, ROCK),
            (1.157, 0.181, LIME),
            (1.134, 0.212, SHADOW),
            (1.147, 0.389, LIME),
            (1.186, 0.407, GOLD),
            (1.184, 0.479, LIME),
            (1.042, 0.488, LIME),
            (1.026, 0.397, ROCK),
            (0., 0.397, [20., 1., 0.]),
        ],
    );
    profile(
        m,
        p,
        16,
        (0.393, 0.385),
        &[
            (0.344, 0.505, ROCK),
            (0.252, 0.572, LIME),
            (0.274, 0.625, GOLD),
            (0.197, 0.676, COPPER),
            (0.145, 0.87, COPPER),
            (0.24, 0.927, GOLD),
            (0.445, 0.995, LIME),
            (0.639, 1.138, LIME),
            (0.654, 1.178, GOLD),
            (0.585, 1.189, GILT),
            (0.568, 1.149, COPPER),
            (0., 1.149, [20., 1.27, 0.]),
        ],
    );
    profile(
        m,
        p,
        12,
        (0.19, 1.144),
        &[
            (0.136, 1.249, GOLD),
            (0.093, 1.439, COPPER),
            (0.273, 1.486, GOLD),
            (0.359, 1.578, LIME),
            (0.37, 1.605, GILT),
            (0.339, 1.615, GOLD),
            (0., 1.615, [20., 1.4, 0.]),
        ],
    );
    for i in 0..8 {
        let d = radial(i as f32 / 8.);
        let q = p + d * 1.128;
        m.ring((q + V::Y * 0.095).to_array(), 0.108, 0.093, 0.355, 6, ROCK);
        m.ring((q + V::Y * 0.446).to_array(), 0.102, 0.086, 0.051, 6, GOLD);
        profile(
            m,
            q,
            6,
            (0.059, 0.494),
            &[(0.058, 0.551, LIGHT), (0., 0.596, GILT)],
        );
        stream(m, p, d, (0.611, 1.159), (0.929, 0.392), 0.264);
        if i % 2 == 0 {
            stream(
                m,
                p,
                radial((i as f32 + 1.) / 8.),
                (0.347, 1.586),
                (0.494, 1.145),
                0.16,
            );
        }
    }
    profile(
        m,
        p,
        12,
        (0.107, 1.6),
        &[
            (0.051, 1.805, GOLD),
            (0.124, 1.836, GILT),
            (0.04, 1.939, COPPER),
        ],
    );
    let center = p + V::Y * 2.046;
    profile(
        m,
        center,
        12,
        (0.043, -0.174),
        &[
            (0.154, -0.071, GOLD),
            (0.18, 0., GILT),
            (0.131, 0.123, GOLD),
            (0., 0.18, GILT),
        ],
    );
    // Two intersecting starbursts read clearly from all four orbit presets.
    for along in [V::X, V::Z] {
        for i in 0..12 {
            if along == V::Z && i % 6 == 0 {
                continue;
            }
            let (s, c) = (i as f32 * TAU / 12.).sin_cos();
            let d = along * s + V::Y * c;
            let root = center + d * 0.126;
            let cross = (along * c - V::Y * s) * 0.049;
            let peak = center + d * if i % 2 == 0 { 0.342 } else { 0.265 };
            let ridge = root + along.cross(V::Y) * 0.064;
            m.tri(
                (root - cross).to_array(),
                peak.to_array(),
                ridge.to_array(),
                GOLD,
            );
            m.tri(
                ridge.to_array(),
                peak.to_array(),
                (root + cross).to_array(),
                GILT,
            );
        }
    }
}

#[test]
fn market_fountain_bounds_and_materials() {
    let mut m = Mesh::default();
    let origin = V::new(41., 0.55, -13.);
    draw(&mut m, origin);
    assert!(m.0.len() < 8000);
    for v in &m.0 {
        let pos = V::new(v[0], v[1], v[2]) - origin;
        assert!(pos.x.hypot(pos.z) <= 1.38 && (0.0..=2.4).contains(&pos.y));
        assert!(v.iter().all(|f| f.is_finite()));
    }
    for tag in [19., 20., 21.] {
        assert!(m.0.iter().any(|v| v[3] == tag && v[4] > 0. && v[5] == 0.));
    }
}
