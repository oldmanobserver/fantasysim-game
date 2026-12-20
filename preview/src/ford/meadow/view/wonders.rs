//! A completed wonder replaces one host model inside its existing parcel.
//! Every dimension here includes the courtyard rather than the road.
use super::*;
use crate::actors::rod;
use std::f32::consts::TAU;
const LEAF: Color = [0.076, 0.287, 0.056];
const BLOOM: Color = [0.85, 0.072, 0.16];

fn gardens(m: &mut Mesh, p: V) {
    hall(m, p + V::Z * 0.2, 1.78, 2.7, 1.37, IVORY, TURQUOISE);
    for j in 0..3 {
        let y = 1.53 + j as f32 * 0.99;
        let r = 1.71 - 0.36 * j as f32;
        let q = p + V::Y * y;
        for sign in [-1., 1.] {
            for end in [-1., 1.] {
                let foot = p + V::new(
                    sign * (r - 0.114),
                    if j == 0 { 0. } else { y - 0.97 },
                    end * (r - 0.114),
                );
                m.ring(
                    foot.to_array(),
                    0.112,
                    0.091,
                    if j == 0 { y } else { 1. },
                    7,
                    IVORY,
                );
            }
        }
        block(m, q, 2. * r, 0.108, 2. * r, ASH);
        block(
            m,
            q + V::Y * 0.108,
            2. * r + 0.06,
            0.055,
            2. * r + 0.06,
            GILT,
        );
        block(
            m,
            q + V::Y * 0.163,
            2. * r - 0.03,
            0.09,
            2. * r - 0.03,
            LEAF,
        );
        for (i, side) in [V::X, V::Z, -V::X, -V::Z].into_iter().enumerate() {
            let right = side.cross(V::Y);
            for k in 0..7 {
                let shrub = q + side * (r - 0.072) + right * r * ((k as f32 - 3.) * 0.267);
                let level = noise((j * 28 + i * 7 + k) as u32);
                let leaf = LEAF.map(|c| c * (0.71 + level));
                m.ring(
                    (shrub + V::Y * 0.21).to_array(),
                    0.208,
                    0.161,
                    0.18 + level * 0.18,
                    6,
                    leaf,
                );
                let vine = shrub + side * 0.141;
                let fall = 0.31 + level * 0.55;
                m.ring(
                    (vine + V::Y * (0.323 - fall)).to_array(),
                    0.009,
                    0.123,
                    fall,
                    5,
                    leaf,
                );
                block(
                    m,
                    vine + V::Y * (0.38 + level * 0.18),
                    0.1,
                    0.112,
                    0.101,
                    if k % 2 == 0 { BLOOM } else { PLASTER },
                )
            }
        }
    }
    let apex = p + V::Y * 3.77;
    m.ring(apex.to_array(), 0.231, 0.143, 1.2, 8, WOOD);
    for j in 0..9 {
        let (s, c) = (j as f32 * TAU / 9.).sin_cos();
        let q = apex + V::new(s * 0.67, 0.72 + noise(j) * 0.41, c * 0.67);
        m.ring(q.to_array(), 0.21, 0.57, 0.38, 7, LEAF);
        m.ring(
            (q + V::Y * 0.38).to_array(),
            0.57,
            0.097,
            0.58,
            7,
            [0.35, 0.57, 0.061],
        );
    }
}

fn guilds(m: &mut Mesh, p: V) {
    hall(m, p, 2.36, 2.28, 2.64, IVORY, OXIDE);
    let tower = p + V::Y * 2.26;
    block(m, tower, 1.16, 2.42, 1.62, OXIDE);
    for y in [1.19, 2.53, 3.28, 4.56] {
        let width = if y < 3. { 2.6 } else { 1.46 };
        block(m, p + V::Y * y, width, 0.121, width, WOOD);
        block(m, p + V::Y * (y + 0.121), width, 0.04, width, GILT);
    }
    roof(m, p + V::Y * 4.73, 1.71, 1.87, 0.96, SLATE);
    for side in [-1., 1.] {
        let q = p + V::new(side * 1.397, 0., 0.11);
        spire(m, q, 2.78, 0.398, TURQUOISE);
        block(m, q + V::new(0., 1.39, 0.389), 0.397, 1.134, 0.068, BLOOM);
        for j in 0..3 {
            block(
                m,
                q + V::new(0., 1.56 + j as f32 * 0.31, 0.438),
                0.19,
                0.15,
                0.05,
                GILT,
            )
        }
        let face = p + V::new(0., 3.995, 0.822 * side);
        let normal = V::Z * side;
        rod(m, face, face + normal * 0.074, 0.536, 0.536, GILT);
        let pivot = face + normal * 0.085;
        rod(m, pivot - normal * 0.02, pivot, 0.474, 0.474, SLATE);
        for i in 0..12 {
            let (x, y) = (i as f32 * TAU / 12.).sin_cos();
            block(
                m,
                pivot + V::new(x * 0.399, y * 0.399 - 0.029, 0.),
                0.061,
                0.058,
                0.06,
                IVORY,
            )
        }
        for end in [V::new(-0.176, 0.127, 0.), V::new(0.291, 0.17, 0.)] {
            rod(m, pivot, pivot + end, 0.04, 0.02, GILT)
        }
    }
}

fn observatory(m: &mut Mesh, p: V) {
    m.ring(p.to_array(), 1.941, 1.65, 3.91, 16, IVORY);
    for y in [0.25, 1.91, 3.82] {
        let radius = 2.12 - y * 0.052;
        m.ring(
            (p + V::Y * y).to_array(),
            radius,
            radius + 0.048,
            0.181,
            16,
            SLATE,
        );
        m.ring(
            (p + V::Y * (y + 0.18)).to_array(),
            radius + 0.08,
            radius + 0.08,
            0.07,
            16,
            GILT,
        );
    }
    for i in 0..16 {
        let (x, z) = (i as f32 * TAU / 16.).sin_cos();
        let dir = V::new(x, 0., z);
        let q = p + dir * 1.74 + V::Y * 2.29;
        m.ring(q.to_array(), 0.173, 0.14, 1.36, 6, GLASS);
        m.ring((p + dir * 1.92).to_array(), 0.114, 0.092, 1.9, 7, ASH);
    }
    let cap = p + V::Y * 4.07;
    for i in 0..8 {
        let ring = |j: usize| (j as f32 * TAU / 32.).sin_cos();
        let (y, r) = ring(i);
        let (t, s) = ring(i + 1);
        m.ring(
            (cap + V::Y * 1.86 * y).to_array(),
            1.86 * r,
            1.86 * s.max(0.),
            1.86 * (t - y),
            20,
            TURQUOISE,
        );
    }
    let axis = V::new(0.51, 0.65, 0.56).normalize();
    let lens = cap + axis * 3.96;
    rod(m, cap, lens, 0.314, 0.413, SLATE);
    for j in 0..4 {
        let bend = lens - axis * (j as f32 * 0.609);
        rod(m, bend - axis * 0.153, bend, 0.458, 0.448, GILT)
    }
    rod(
        m,
        lens,
        lens + axis * 0.033,
        0.364,
        0.344,
        [0.133, 0.618, 0.841],
    );
    for side in [-1., 1.] {
        let q = p + V::new(side * 1.85, 0., 1.64);
        spire(m, q, 2.32, 0.53, [0.164, 0.067, 0.37]);
    }
}

pub(super) fn build(m: &mut Mesh, k: Kind) {
    let p = V::Y * 0.088 - V::Z * 0.11;
    match k {
        Temple => gardens(m, p),
        Guild => guilds(m, p),
        Academy => observatory(m, p),
        _ => unreachable!("only registered wonder hosts"),
    }
}

#[test]
fn wonders_fit_host_parcels() {
    for k in [Temple, Guild, Academy] {
        let mut m = Mesh::default();
        build(&mut m, k);
        let r = k.size() as f32;
        assert!(
            m.0.iter()
                .all(|p| p[0].abs() <= r && p[2].abs() <= r && p[1] >= 0. && p[1] < 8.),
            "{k:?}"
        );
    }
}
