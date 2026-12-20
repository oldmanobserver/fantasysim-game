//! Copperdeep and canopy homes. Positive Z faces the lane. Positions stay
//! local to the parcel until the common frontage transform in view::buildings.
use super::*;

const PEARL: Color = [0.92, 0.846, 0.627];
const BRASS: Color = [0.958, 0.529, 0.107];
const COPPER: Color = [0.567, 0.174, 0.049];
const IRON: Color = [0.076, 0.066, 0.082];
const WINDOW: Color = [0.035, 0.12, 0.145];
const LAMP: Color = [19., 1., 0.];

fn wisteria(m: &mut Mesh, p: V, seed: u32) {
    for i in 0..5 {
        let t = noise(seed + i);
        let q = p + V::new((i as f32 - 2.) * 0.068, 0.036 * t, 0.027 * (i % 2) as f32);
        let len = 0.119 + 0.223 * t;
        // Taper to a point in both directions. The two cones meet under
        // the leaves, so the interior caps would never be visible.
        m.ring(q.to_array(), 0.085, 0., 0.086, 5, [0.19, 0.482, 0.052]);
        m.ring(
            q.to_array(),
            0.054,
            0.,
            -len,
            5,
            [0.432 + 0.28 * t, 0.153, 0.688],
        );
    }
}

fn portal(m: &mut Mesh, p: V, elf: bool) {
    let edge = if elf { PEARL } else { ROCK };
    let outline = |a: f32, r: f32| {
        let (s, c) = (std::f32::consts::PI * a).sin_cos();
        p + V::new(
            c * r,
            0.474 + r * s * if elf { 1.91 - 0.41 * c.abs() } else { 1. },
            0.,
        )
    };
    for s in [-1., 1.] {
        block(m, p + V::X * (s * 0.245), 0.099, 0.474, 0.114, edge);
        block(
            m,
            p + V::new(s * 0.245, 0.432, 0.),
            0.13,
            0.05,
            0.146,
            BRASS,
        );
    }
    block(m, p, 0.395, 0.478, 0.052, WOOD);
    for i in 0..10 {
        let a = i as f32 / 10.;
        let b = a + 0.1;
        let lip = V::Z * 0.06;
        let stone = if i == 4 || i == 5 {
            BRASS
        } else if i % 2 == 0 {
            edge
        } else {
            edge.map(|v| v * 0.83)
        };
        quad(
            m,
            [
                outline(a, 0.195) + lip,
                outline(a, 0.294) + lip,
                outline(b, 0.294) + lip,
                outline(b, 0.195) + lip,
            ],
            stone,
        );
        m.tri(
            (p + V::Y * 0.474).to_array(),
            outline(a, 0.198).to_array(),
            outline(b, 0.198).to_array(),
            WINDOW,
        );
    }
    block(m, p + V::Z * 0.037, 0.022, 0.467, 0.021, IRON);
    for y in [0.084, 0.397] {
        block(
            m,
            p + V::new(0., y, 0.036),
            0.384,
            0.026,
            0.014,
            if elf { BRASS } else { IRON },
        );
    }
    block(
        m,
        p + V::new(0.069, 0.227, 0.046),
        0.043,
        0.048,
        0.044,
        BRASS,
    );
}

// Each rib rises toward the tips. The ridge also turns upward over the entry.
fn leaf_roof(m: &mut Mesh, p: V, seed: u32) {
    let h = 0.734 + 0.296 * noise(seed);
    let green = [18., 0.77 + noise(seed + 1) * 0.43, 2.];
    for s in [-1., 1.] {
        let point = |i: usize, j: usize| {
            let t = i as f32 / 5.;
            let z = j as f32 / 2. - 1.;
            let rise = h * (1. - t).powi(3) + 0.22 * t * t;
            p + V::new(
                0.913 * s * t,
                rise + z * z * (0.201 - 0.115 * t),
                z * (0.864 - 0.094 * t),
            )
        };
        for j in 0..4 {
            for i in 0..5 {
                let a = point(i, j);
                let b = point(i + 1, j);
                let c = point(i + 1, j + 1);
                let d = point(i, j + 1);
                quad(m, [a, b, c, d], green);
                if i == 4 {
                    quad(m, [b, c, c - V::Y * 0.067, b - V::Y * 0.067], BRASS)
                }
                if j == 0 || j == 3 {
                    let (u, v) = if j == 0 { (a, b) } else { (d, c) };
                    quad(m, [u, v, v - V::Y * 0.073, u - V::Y * 0.073], BRASS);
                    let wall = |q: V| {
                        p + V::new(
                            (q.x - p.x) * 0.79,
                            q.y - p.y - 0.063,
                            if j == 0 { -0.602 } else { 0.602 },
                        )
                    };
                    let base = |q: V| wall(q) - V::Y * (q.y - p.y);
                    quad(m, [wall(u), wall(v), base(v), base(u)], PEARL);
                }
            }
            if s > 0. {
                let u = point(0, j);
                let v = point(0, j + 1);
                quad(m, [u, v, v + V::Y * 0.035, u + V::Y * 0.035], BRASS);
            }
        }
    }
    let peak = p + V::new(0., h + 0.20, 0.86);
    m.ring(peak.to_array(), 0.059, 0., 0.204, 6, BRASS);
}

fn bower(m: &mut Mesh, p: V, seed: u32) {
    let h = 0.995 + noise(seed + 4) * 0.47;
    block(m, p, 1.741, 0.132, 1.45, BRASS);
    block(m, p + V::Y * 0.128, 1.417, h, 1.2, PEARL);
    block(m, p + V::Y * (h + 0.119), 1.526, 0.094, 1.294, BRASS);
    leaf_roof(m, p + V::Y * h, seed);
    portal(m, p + V::new(0., 0.127, 0.621), true);
    for s in [-1., 1.] {
        let q = p + V::X * (0.673 * s);
        for z in [-0.585, 0.585] {
            let a = q + V::Z * z;
            m.ring(a.to_array(), 0.094, 0.049, h, 8, BRASS);
            m.ring(
                (a + V::Y * (h - 0.166)).to_array(),
                0.053,
                0.132,
                0.28,
                8,
                PEARL,
            );
        }
        for x in [-0.271, 0.271] {
            let a = q + V::new(0.042 * s, 0.386, x);
            block(m, a, 0.049, 0.522, 0.317, [0.036, 0.251, 0.137]);
            block(m, a + V::X * (0.024 * s), 0.042, 0.502, 0.204, WINDOW);
            block(m, a + V::X * (0.052 * s), 0.024, 0.516, 0.022, BRASS);
        }
        let a = p + V::new(s * 0.47, 0.385, 0.619);
        block(m, a, 0.214, 0.488, 0.033, WINDOW);
        block(m, a + V::Z * 0.019, 0.023, 0.49, 0.019, BRASS);
        wisteria(m, a + V::Z * 0.082, seed + u32::from(s > 0.) * 31);
    }
}

fn stonehouse(m: &mut Mesh, p: V, seed: u32) {
    let h = 0.947 + noise(seed + 8) * 0.319;
    block(m, p, 1.724, 0.218, 1.392, BASE);
    block(m, p + V::Y * 0.202, 1.479, h - 0.202, 1.256, ROCK);
    block(m, p + V::Y * h, 1.725, 0.09, 1.387, IRON);
    let peak = h + 0.082;
    let roof_color = [
        18.,
        0.724 + 0.333 * noise(seed),
        if seed.is_multiple_of(4) { 4. } else { 0. },
    ];
    roof(m, p + V::Y * peak, 1.822, 1.583, 0.539, roof_color);
    portal(m, p + V::new(0., 0.165, 0.656), false);
    for s in [-1., 1.] {
        for z in [-0.59, 0.59] {
            let q = p + V::new(s * 0.692, 0., z);
            block(m, q, 0.181, h, 0.18, BASE);
            for y in [0.227, h - 0.134] {
                block(m, q + V::Y * y, 0.223, 0.099, 0.22, COPPER)
            }
        }
        let q = p + V::new(0.466 * s, 0.436, 0.642);
        block(m, q, 0.219, 0.312, 0.094, IRON);
        block(m, q + V::new(0., 0.051, 0.054), 0.144, 0.194, 0.032, LAMP);
        for z in [-0.234, 0.234] {
            let a = p + V::new(0.751 * s, 0.425, z);
            block(m, a, 0.061, 0.315, 0.285, COPPER);
            block(m, a + V::X * (s * 0.034), 0.046, 0.288, 0.182, WINDOW);
        }
    }
    let chimney = p + V::new(0.511, h, -0.272);
    let height = 0.574 + noise(seed + 16) * 0.422;
    m.ring(chimney.to_array(), 0.128, 0.094, height, 8, COPPER);
    for y in [0.397, height] {
        m.ring(
            (chimney + V::Y * y).to_array(),
            0.146,
            0.146,
            0.079,
            8,
            BRASS,
        )
    }
    m.ring(
        (chimney + V::Y * (height + 0.079)).to_array(),
        0.106,
        0.102,
        0.015,
        8,
        IRON,
    );
}

const BASE: Color = [0.32, 0.30, 0.29];
pub(super) fn home(m: &mut Mesh, p: V, id: Id, w: f32, d: f32, canopy: bool) {
    let seed = u32::from(id) * 79;
    let center = p + V::Z * (1. - d);
    let q = p - V::Z * if d > 1. { 0.439 } else { 0.076 };
    block(
        m,
        center,
        w * 2. - 0.064,
        0.06,
        d * 2. - 0.064,
        if canopy { PEARL } else { BASE },
    );
    for i in 0..3 {
        let t = i as f32;
        block(
            m,
            q + V::new(0., 0.051, 0.704 + t * 0.103),
            0.782 + t * 0.107,
            0.116 - 0.036 * t,
            0.104,
            if canopy { PEARL } else { ROCK },
        );
    }
    if canopy {
        bower(m, q, seed)
    } else {
        stonehouse(m, q, seed)
    }
    for s in [-1., 1.] {
        let edge = p + V::new(s * (w - 0.091), 0.059, 0.);
        let c = if canopy { BRASS } else { COPPER };
        block(
            m,
            edge + V::new(0., 0.246, 1. - d),
            0.063,
            0.044,
            2. * d - 0.14,
            c,
        );
        for i in 0..=(d * 2.) as usize {
            let post = edge + V::Z * (0.904 - i as f32 * 0.904);
            block(m, post, 0.082, 0.284, 0.082, c);
        }
        if d > 1. {
            let a = p + V::new(s * 0.434, 0.094, 1.606 - d * 2.);
            if canopy {
                m.ring(a.to_array(), 0.281, 0.335, 0.283, 8, WOOD);
                wisteria(m, a + V::new(0., 0.33, 0.31), seed + 31);
            } else {
                m.ring(a.to_array(), 0.272, 0.212, 0.364, 8, IRON);
                for i in 0..3 {
                    m.ring(
                        (a + V::new((i as f32 - 1.) * 0.114, 0.364, 0.)).to_array(),
                        0.073,
                        0.,
                        0.171 + noise(seed + i) * 0.37,
                        5,
                        [0.011, 0.99, 0.982],
                    );
                }
            }
        }
    }
}

#[test]
fn realm_houses_stay_on_site() {
    let origin = V::new(-51., 0.55, 18.);
    for canopy in [false, true] {
        for w in 1..=3 {
            for d in 1..=3 {
                let mut m = Mesh::default();
                home(&mut m, origin, 137, w as f32, d as f32, canopy);
                assert!(
                    m.0.len() < 3800,
                    "{} vertices, {w} by {d}, canopy={canopy}",
                    m.0.len()
                );
                for v in &m.0 {
                    let q = V::new(v[0], v[1], v[2]) - origin;
                    assert!(
                        q.x.abs() < w as f32 && q.z < 1. && q.z > 1. - 2. * d as f32 && q.y >= 0.
                    );
                }
            }
        }
    }
}
