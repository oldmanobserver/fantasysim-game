//! Hollow trees with woven balconies. Local +Z is the path to the street.
use super::*;
use std::f32::consts::TAU;
const AMBER: Color = [19., 1., 0.];
const HONEY: Color = [0.78, 0.434, 0.124];
const BIRCH: Color = [0.87, 0.692, 0.369];
const HEART: Color = [0.115, 0.042, 0.022];

fn spoke(i: u32) -> V {
    let (x, z) = (TAU * (i % 20) as f32 / 20.).sin_cos();
    V::new(x, 0., z)
}

// The curved ribs of a trunk fork around warm, lancet-shaped openings.
fn bay(m: &mut Mesh, p: V, n: u32) {
    let axis = spoke(n);
    let side = spoke(n + 5);
    let q = p + axis * 0.547;
    for (r, h, offset, c) in [
        (0.162, 0.811, 0., HONEY),
        (0.136, 0.762, 0.009, HEART),
        (0.103, 0.706, 0.017, AMBER),
    ] {
        let a = q + axis * offset;
        let base = if n == 0 { 0.08 } else { 0.231 };
        let path = [(base, r), (0.455, r), (0.55, r * 0.84), (h, r * 0.02)];
        for pair in path.windows(2) {
            let [(y, u), (z, v)] = [pair[0], pair[1]];
            let b = a + V::Y * y;
            let t = a + V::Y * z;
            quad(
                m,
                [b - side * u, b + side * u, t + side * v, t - side * v],
                c,
            );
        }
    }
    let sill = q + axis * 0.026 + V::Y * 0.433;
    quad(
        m,
        [
            sill - side * 0.113,
            sill + side * 0.113,
            sill + side * 0.113 + V::Y * 0.022,
            sill - side * 0.113 + V::Y * 0.022,
        ],
        WOOD,
    );
    if n == 0 {
        block(m, p + V::Z * 0.58 + V::Y * 0.08, 0.241, 0.351, 0.045, WOOD);
        block(m, p + V::new(0.06, 0.29, 0.601), 0.035, 0.035, 0.036, HONEY);
    } else {
        let line = q + axis * 0.021;
        quad(
            m,
            [
                line + V::Y * 0.22 - side * 0.012,
                line + V::Y * 0.22 + side * 0.012,
                line + V::Y * 0.696 + side * 0.012,
                line + V::Y * 0.696 - side * 0.012,
            ],
            WOOD,
        );
    }
}

// A fluted leaf vault with raised edges and a tip that leans into the tree.
pub(super) fn vault(m: &mut Mesh, p: V, seed: u32) {
    let tall = noise(seed + 32);
    let tint = if noise(seed) > 0.5 {
        [0.086, 0.35, 0.14]
    } else {
        [0.028, 0.25, 0.194]
    };
    let rib = |n: u32| {
        let d = spoke(n);
        let lobe = if n.is_multiple_of(2) { 1. } else { 0. };
        let q = p + d * (0.808 + 0.068 * lobe) + V::Y * (0.79 + 0.097 * lobe);
        [
            q - V::Y * 0.051,
            q,
            p + d * (0.576 + 0.061 * lobe) + V::Y * (0.977 + 0.051 * lobe),
            p + d * (0.223 + 0.032 * lobe) + V::Y * (1.219 + 0.165 * tall) - V::Z * 0.065,
            p + d * 0.054 + V::Y * (1.506 + 0.314 * tall) - V::Z * 0.149,
        ]
    };
    for i in 0..20 {
        let a = rib(i);
        let b = rib(i + 1);
        for j in 0..4 {
            let tone = 0.62 + 0.17 * j as f32 + noise(seed + i) * 0.24;
            let c = if j == 0 {
                BIRCH
            } else {
                tint.map(|v| v * tone)
            };
            quad(m, [a[j], b[j], b[j + 1], a[j + 1]], c);
            if i % 2 == 0 && j > 0 {
                let edge = |u: V, v: V| u.lerp(v, 0.09) + V::Y * 0.008;
                quad(
                    m,
                    [
                        a[j] + V::Y * 0.008,
                        edge(a[j], b[j]),
                        edge(a[j + 1], b[j + 1]),
                        a[j + 1] + V::Y * 0.008,
                    ],
                    HONEY,
                );
            }
        }
    }
    m.ring(
        (rib(0)[4] - V::Z * 0.054 - V::Y * 0.047).to_array(),
        0.084,
        0.,
        0.269,
        8,
        HONEY,
    );
}

fn gallery(m: &mut Mesh, p: V, seed: u32) {
    m.ring((p - V::Y * 0.18).to_array(), 0.6, 0.947, 0.19, 20, HEART);
    m.ring(
        (p + V::Y * 0.01).to_array(),
        0.947,
        0.939,
        0.069,
        20,
        [0.529, 0.268, 0.104],
    );
    block(m, p + V::new(0., 0., 0.926), 0.52, 0.056, 0.136, WOOD);
    for i in 1..19 {
        let a = p + spoke(i) * 0.91;
        let b = p + spoke(i + 1) * 0.91;
        let y = V::Y * 0.279;
        quad(m, [a + y, b + y, b + y * 1.111, a + y * 1.111], BIRCH);
        quad(
            m,
            [
                a + y * 1.111,
                b + y * 1.111,
                b + y * 1.111 - spoke(i + 1) * 0.042,
                a + y * 1.111 - spoke(i) * 0.042,
            ],
            HONEY,
        );
        if i % 2 == 1 {
            m.ring(a.to_array(), 0.033, 0.021, 0.339, 5, HONEY);
            m.ring((a + V::Y * 0.339).to_array(), 0.041, 0., 0.061, 5, AMBER);
        }
        if (seed + i).is_multiple_of(4) {
            for k in 0..3 {
                let q = a.lerp(b, k as f32 * 0.33) + spoke(i) * 0.023;
                let reach = 0.22 + noise(seed + i + k) * 0.45;
                m.ring(q.to_array(), 0.065, 0., -reach, 5, [0.074, 0.249, 0.046]);
                m.ring(
                    (q + spoke(i) * 0.018).to_array(),
                    0.043,
                    0.,
                    -reach * 0.61,
                    5,
                    [0.514, 0.173, 0.56],
                );
            }
        }
    }
    m.ring(
        (p + spoke(19) * 0.91).to_array(),
        0.036,
        0.021,
        0.338,
        5,
        HONEY,
    );
}

pub(super) fn home(m: &mut Mesh, p: V, id: Id, _w: f32, _d: f32) {
    let seed = u32::from(id) * 79;
    let fork = p + V::new(0., 1.24, -0.658);
    canopy::limb(
        m,
        &[
            (p - V::Y * 1.24, 0.34),
            (p - V::Z * 0.328, 0.435),
            (fork, 0.22),
            (fork + V::Y * 0.442, 0.126),
        ],
        9,
        seed,
    );
    for k in 0..5 {
        let axis = spoke(4 * k + 1);
        canopy::limb(
            m,
            &[
                (p - V::Y * 0.914, 0.185),
                (p + axis * 0.471 - V::Y * 0.363, 0.146),
                (p + axis * 0.838, 0.075),
            ],
            5,
            seed + 9 * k,
        );
    }
    let slope = if noise(seed + 7) > 0.5 { 1. } else { -1. };
    for k in 0..3 {
        let x = (k as f32 - 1.) * slope;
        let top = fork + V::new(x * 0.565, 0.665 + 0.322 * noise(seed + 6 + k), 0.125);
        canopy::limb(
            m,
            &[
                (fork, 0.122),
                (fork.lerp(top, 0.478) + V::X * x * 0.116, 0.086),
                (top, 0.035),
            ],
            5,
            seed + k,
        );
        for j in 0..3 {
            let crown = top + spoke(7 * j) * 0.114 + V::Y * (0.158 * noise(seed + j + k));
            canopy::leaves(
                m,
                crown,
                0.191 + 0.086 * noise(seed + 11 * k + j),
                seed + k * 4 + j,
                1.15,
            );
        }
    }
    gallery(m, p, seed);
    m.ring(p.to_array(), 0.527, 0.513, 0.887, 20, HEART);
    for i in 0..10 {
        bay(m, p, i * 2);
        let limb = spoke(i * 2 + 1);
        canopy::limb(
            m,
            &[
                (p + limb * 0.495, 0.091),
                (p + limb * 0.526 + V::Y * 0.534, 0.05),
                (p + limb * 0.754 + V::Y * 0.836, 0.079),
            ],
            5,
            seed + i,
        );
    }
    vault(m, p, seed);
}

#[test]
fn gallery_and_living_crown_fit_the_home() {
    for id in 0..40 {
        let mut m = Mesh::default();
        home(&mut m, V::ZERO, id, 1., 1.);
        assert!(m.0.len() < 5400, "{} vertices", m.0.len());
        assert!(m
            .0
            .iter()
            .all(|v| v[0].abs() <= 1. && v[2].abs() <= 1. && (-1.3..2.8).contains(&v[1])));
        assert!(m.0.iter().any(|v| v[1] > 1.8 && v[3] == 15.));
    }
}

// A paired gallery shares a trunk and connects to the actual road-facing tile.
// The curved bridge stops inside the reserved property, at the adjoining lane.
pub(super) fn bridge(m: &mut Mesh, a: V, b: V) {
    let across = (b - a).normalize().cross(V::Y);
    let count = ((b - a).length() / 0.162).ceil() as usize;
    let at = |i: usize| {
        let t = i as f32 / count as f32;
        a.lerp(b, t) - V::Y * (0.09 * (t * std::f32::consts::PI).sin())
    };
    for i in 0..count {
        let l = at(i);
        let r = at(i + 1);
        let arm = across * 0.312;
        quad(
            m,
            [l - arm, l + arm, r + arm, r - arm],
            if i % 2 == 0 {
                WOOD
            } else {
                [0.448, 0.199, 0.067]
            },
        );
        for side in [-arm, arm] {
            let f = l + side;
            let g = r + side;
            let y = V::Y * 0.215;
            quad(m, [f, g, g - V::Y * 0.075, f - V::Y * 0.075], HEART);
            quad(m, [f + y, g + y, g + y * 1.11, f + y * 1.11], HONEY);
            if i % 3 == 0 {
                m.ring(f.to_array(), 0.026, 0.021, 0.275, 5, BIRCH);
                m.ring((f + y * 1.26).to_array(), 0.035, 0., 0.093, 5, AMBER);
            }
        }
    }
}
pub(super) fn complex(m: &mut Mesh, p: V, id: Id, w: f32, d: f32) {
    let center = p + V::Z * (1. - d);
    let seed = u32::from(id);
    let arrival = p + V::new(1. - w, 0., 1.);
    let pad = center + V::Z * (d - 1.).min(0.8);
    let hub = pad + V::Y * 0.035;
    m.ring((hub - V::Y * 0.16).to_array(), 0.58, 0.923, 0.15, 14, HEART);
    m.ring((hub - V::Y * 0.01).to_array(), 0.923, 0., 0.012, 14, HONEY);
    bridge(m, arrival, hub);
    if w < 2. || d < 2. {
        home(m, center, id, 1., 1.);
        return;
    }
    let junction = center + V::Y * 0.61;
    canopy::limb(
        m,
        &[
            (center - V::Y * 1.9, 0.64),
            (center, 0.424),
            (junction, 0.37),
            (center + V::new(0., 2.67, -0.39), 0.147),
        ],
        10,
        seed,
    );
    for side in [-1., 1.] {
        let h = center + V::new(side * (w - 1.), if side > 0. { 0.34 } else { 0.08 }, 1. - d);
        canopy::limb(
            m,
            &[
                (center - V::Y * 1.41, 0.294),
                (h.lerp(center, 0.45) - V::Y * 0.784, 0.21),
                (h, 0.131),
            ],
            7,
            seed,
        );
        home(m, h, id.wrapping_add(u16::from(side > 0.)), 1., 1.);
        bridge(m, hub, h + V::Z * 0.687);
        let tip = center + V::new(side * (w - 0.669), 2.009, d * 0.382);
        let k = seed + u32::from(side > 0.);
        canopy::limb(
            m,
            &[
                (junction, 0.22),
                (tip.lerp(junction, 0.46) + V::Y * 0.25, 0.13),
                (tip, 0.065),
            ],
            7,
            k,
        );
        canopy::leaves(m, tip, 0.59, k, 1.12);
        canopy::leaves(
            m,
            tip + V::new(-side * 0.43, 0.33, 0.121),
            0.54,
            k + 3,
            1.15,
        );
        if w >= 3. && d >= 3. {
            let extra = center + V::new(side * (w - 1.), 0.263, d - 1.);
            home(m, extra, id.wrapping_add(11), 1., 1.);
            bridge(m, hub, extra - V::X * side * 0.653);
        }
    }
    for k in 0..6 {
        let t = center + V::new(0., 2.67, -0.39) + spoke(3 * k) * 0.429;
        canopy::leaves(m, t, 0.447 + 0.235 * noise(seed + k), seed + k, 2.);
    }
}

#[test]
fn connected_gallery_follows_the_reserved_frontage() {
    for (w, d) in [(1., 1.), (2., 3.), (3., 3.), (4., 4.)] {
        let mut m = Mesh::default();
        complex(&mut m, V::ZERO, 271, w, d);
        assert!(m.0.iter().all(|v| v.iter().all(|n| n.is_finite())));
        assert!(m
            .0
            .iter()
            .any(|v| v[2] > 0.9 && (v[0] + w - 1.).abs() < 0.5));
    }
}
