//! Basalt chambers cut into a jointed outcrop. Each exposed face has a
//! recessed gallery, with the broad ceremonial entrance facing its street.
use super::*;

const BASALT: Color = [0.106, 0.122, 0.152];
const ASH: Color = [0.24, 0.247, 0.263];
const BRONZE: Color = [0.58, 0.237, 0.063];
const GILT: Color = [0.94, 0.516, 0.145];
const VOID: Color = [0.016, 0.011, 0.022];
const FIRE: Color = [19., 1., 0.];

fn sigil(m: &mut Mesh, p: V, seed: u32) {
    let side = if seed.is_multiple_of(2) { 1. } else { -1. };
    let mut line = |x: f32, y: f32, u: f32, v: f32| {
        let a = p + V::new(x * side, y, 0.);
        let b = p + V::new(u * side, v, 0.);
        let n = (b - a).normalize().cross(V::Z) * 0.009;
        quad(m, [a + n, b + n, b - n, a - n], FIRE);
    };
    line(0., -0.18, 0., 0.18);
    line(0., 0.14, 0.059, 0.075);
    line(0.059, 0.075, 0., 0.013);
    line(-0.061, -0.019, 0., -0.076);
    line(0., -0.076, 0.06, -0.019);
}

// Recessed vault and its individual wedge stones. Local +Z points outward.
fn arch(m: &mut Mesh, p: V, r: f32, door: bool) {
    let h = r * 1.67;
    let stone = r * 0.32;
    let lip = V::Z * 0.073;
    let center = p + V::Y * h;
    let curve = |i: f32| {
        let (s, c) = (std::f32::consts::PI * i / 9.).sin_cos();
        V::new(c, s, 0.)
    };
    let glow = if door { BRONZE } else { FIRE };
    for i in 0..9 {
        let a = curve(i as f32);
        let b = curve(i as f32 + 1.);
        let edge = if i == 4 {
            GILT
        } else if i % 2 == 0 {
            ASH
        } else {
            BASALT
        };
        let l = center + a * r;
        let u = center + b * r;
        let oa = l + a * stone;
        let ob = u + b * stone;
        m.tri(center.to_array(), l.to_array(), u.to_array(), glow);
        quad(m, [l, l + lip, u + lip, u], BRONZE);
        quad(m, [l + lip, oa + lip, ob + lip, u + lip], edge);
        quad(m, [oa, ob, ob + lip, oa + lip], edge);
    }
    block(
        m,
        p - V::Z * 0.006,
        2. * r,
        h,
        0.012,
        if door { WOOD } else { FIRE },
    );
    for side in [-1., 1.] {
        let q = p + V::X * side * (r + stone * 0.5) + lip * 0.4;
        block(m, q, stone, h, 0.09, ASH);
        block(m, q + V::Y * (h - 0.042), stone + 0.032, 0.043, 0.115, GILT);
        block(
            m,
            p + V::new(side * r * 0.53, 0., 0.015),
            0.024,
            h + r * 0.77,
            0.023,
            VOID,
        );
    }
    block(m, p + V::Z * 0.018, 0.028, h + r, 0.026, VOID);
    for y in [h * 0.2, h * 0.85] {
        block(
            m,
            p + V::new(0., y, 0.037),
            r * 2.,
            0.024,
            0.023,
            if door { GILT } else { VOID },
        );
    }
    if door {
        sigil(m, p + V::new(0., h * 0.52, 0.053), 0);
    }
}

fn gallery(m: &mut Mesh, door: bool, seed: u32) {
    block(m, V::ZERO, 1.48, 1.11, 0.048, VOID);
    if door {
        arch(m, V::new(0., 0.12, 0.029), 0.303, true);
        for i in 0..3 {
            let t = i as f32;
            block(
                m,
                V::new(0., 0., 0.115 + t * 0.099),
                0.76 + t * 0.079,
                0.119 - t * 0.033,
                0.103,
                ASH,
            );
        }
    } else {
        for x in [-0.274, 0.274] {
            arch(m, V::new(x, 0.308, 0.029), 0.191, false);
        }
        block(m, V::Z * 0.041, 1.18, 0.296, 0.154, BASALT);
        block(m, V::new(0., 0.267, 0.058), 1.21, 0.043, 0.193, BRONZE);
    }
    for side in [-1., 1.] {
        let q = V::new(side * 0.621, 0., 0.065);
        block(m, q, 0.192, 1.167, 0.155, BASALT);
        for (y, w, h, c) in [
            (0., 0.275, 0.179, ASH),
            (0.179, 0.25, 0.043, BRONZE),
            (0.853, 0.237, 0.048, GILT),
            (0.901, 0.264, 0.126, ASH),
        ] {
            block(m, q + V::Y * y, w, h, w, c);
        }
        block(m, q + V::new(0., 0.269, 0.081), 0.151, 0.546, 0.012, VOID);
        sigil(m, q + V::new(0., 0.54, 0.09), seed);
    }
    block(m, V::new(0., 1.027, 0.066), 1.57, 0.106, 0.237, ASH);
    block(m, V::new(0., 1.136, 0.069), 1.61, 0.033, 0.24, BRONZE);
}

pub(super) fn home(m: &mut Mesh, p: V, id: Id, w: f32, d: f32) {
    let seed = u32::from(id) * 117;
    let center = p + V::Z * (1. - d);
    block(m, center, w * 2. - 0.035, 0.057, d * 2. - 0.035, BASALT);
    let q = p + V::new(0., 0.052, -0.064);
    block(m, q, 1.224, 1.224, 1.224, BASALT);
    for (index, out) in [V::Z, V::X, -V::Z, -V::X].into_iter().enumerate() {
        let start = m.0.len();
        gallery(m, index == 0, seed + index as u32);
        for v in &mut m.0[start..] {
            let pos = q + out * (0.613 + v[2]) + V::Y * v[1] + V::Y.cross(out) * v[0];
            v[..3].copy_from_slice(&pos.to_array());
        }
    }
    // Interlocking seams of columnar rock continue above and behind the rooms.
    for row in 0..(d as u32 * 2) {
        for col in 0..(w as u32 * 2) {
            let key = seed + row * 73 + col * 13;
            let x = (col as f32 + 0.5 - w) * 0.938;
            let z = 0.484 - row as f32 * 0.915;
            let high = 1.28 + noise(key) * 0.38 + 0.32 * (1. - z).min(1.8);
            let foot = if x.abs() < 0.6 && row < 2 { 1.169 } else { 0. };
            let at = q + V::new(x, foot, z);
            let c = BASALT.map(|v| v * (0.69 + noise(key + 1) * 0.67));
            // Keep the fracture planes nonparallel. The top is a triangular
            // fan with one high corner, rather than a row of level caps.
            let ridge = at + V::new(0.08, high - foot + 0.19, 0.11);
            let edge = |i: u32| {
                let n = i % 7;
                let (s, c) = (std::f32::consts::TAU * n as f32 / 7.).sin_cos();
                let dir = V::new(s, 0., c);
                let seam = high - foot - 0.08 + noise(key + n + 6) * 0.18;
                (
                    at + dir * 0.525,
                    at + dir * 0.473 + V::Y * seam,
                    at + dir * (0.24 + noise(key + n + 13) * 0.16) + V::Y * (seam + 0.143),
                )
            };
            for i in 0..7 {
                let (a, b, f) = edge(i);
                let (u, v, z) = edge(i + 1);
                let tint = c.map(|x| x * (0.95 + noise(key + i + 23) * 0.28));
                quad(m, [a, u, v, b], c);
                quad(m, [b, v, z, f], tint);
                m.tri(f.to_array(), z.to_array(), ridge.to_array(), tint);
            }
        }
    }
    m.ring((q + V::Y * 1.17).to_array(), 0.631, 0.273, 0.414, 8, BASALT);
    // Small mineral veins break up the cap when viewed from overhead.
    for i in 0..4 {
        let q = q + V::new((i as f32 - 1.5) * 0.141, 1.21, -0.113);
        m.ring(
            q.to_array(),
            0.111,
            0.,
            0.354 + noise(seed + i) * 0.406,
            5,
            [19.2, 1., 0.],
        );
    }
}

#[test]
fn carved_rooms_fit_their_parcels() {
    for (w, d) in [(1., 1.), (2., 2.), (1., 3.)] {
        let mut m = Mesh::default();
        home(&mut m, V::ZERO, 417, w, d);
        assert!(m.0.iter().all(|v| v[0].abs() <= w
            && v[2] <= 1.
            && v[2] >= 1. - 2. * d
            && v.iter().all(|x| x.is_finite())));
        assert!(m.0.iter().any(|v| v[3] == FIRE[0]));
    }
}
