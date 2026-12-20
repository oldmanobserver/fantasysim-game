//! Market frontage in the same local parcel frame as the counter and awning.
use super::*;
use std::f32::consts::TAU;

const GOLD: Color = [0.97, 0.515, 0.059];
const BLUE: Color = [0.019, 0.068, 0.395];
const BRONZE: Color = [0.178, 0.087, 0.031];

fn lamp(m: &mut Mesh, p: V, glass: Color, size: f32) {
    // A mesh ring with a tagged tint is interpreted as UVs. Build the paper
    // facets explicitly to carry the same lamp pigment across all vertices.
    let point = |i: u32, y: f32, r: f32| {
        let (x, z) = (TAU * (i % 6) as f32 / 6.).sin_cos();
        p + V::new(x * r, -y, z * r) * size
    };
    for i in 0..6 {
        for (a, b, c, d, shade) in [
            (0., 0., 0.061, 0.073, BRONZE),
            (0.061, 0.073, 0.147, 0.113, glass),
            (0.147, 0.113, 0.257, 0.076, glass),
            (0.257, 0.076, 0.297, 0., GOLD),
        ] {
            let l = point(i, a, b);
            let r = point(i + 1, a, b);
            let tip = point(i, c, d);
            let end = point(i + 1, c, d);
            if b > 0. {
                m.tri(l.to_array(), tip.to_array(), r.to_array(), shade);
            }
            if d > 0. {
                m.tri(r.to_array(), tip.to_array(), end.to_array(), shade);
            }
        }
    }
}

fn banner(m: &mut Mesh, top: V, side: f32) {
    // A folded blue and gold gonfalon below a projecting bracket.
    let x = V::X * side;
    let down = -V::Y;
    let q = top + x * 0.185;
    block(m, q, 0.426, 0.044, 0.052, GOLD);
    let mid = q + V::Z * 0.036;
    let tip = mid + down * 0.468;
    for sign in [-1., 1.] {
        let a = q + x * 0.17 * sign;
        let b = a + down * 0.636;
        quad(
            m,
            [mid, a, b, tip],
            if sign > 0. {
                BLUE
            } else {
                [0.032, 0.099, 0.52]
            },
        );
        let seam = V::Z * 0.003;
        let edge = x * sign * 0.016;
        quad(m, [a + seam, a + edge, b + edge, b + seam], GOLD);
        quad(
            m,
            [b + seam, tip + seam, tip + down * 0.026, b + down * 0.026],
            GOLD,
        );
    }
    let center = mid + down * 0.258 + V::Z * 0.005;
    let ray = |i: u32| {
        let (s, c) = (TAU * i as f32 / 16.).sin_cos();
        center + V::new(s, c, 0.) * if i.is_multiple_of(2) { 0.131 } else { 0.057 }
    };
    for j in 0..16 {
        m.tri(
            center.to_array(),
            ray(j + 1).to_array(),
            ray(j).to_array(),
            GOLD,
        );
    }
}

pub(super) fn draw(m: &mut Mesh, p: V, id: Id, w: f32, d: f32) {
    let seed = hash(id.into());
    let extent = w - 0.092;
    let tall = w > 1.;
    let height = if tall { 2.53 } else { 2.285 } + 0.18 * noise(id.into());
    let origin = p + V::Z * if d > 1. { 0.795 } else { 0.832 };
    let primary = if seed.is_multiple_of(2) { 1. } else { -1. };
    for sign in [-1., 1.] {
        let post = origin + V::X * (extent * sign);
        block(m, post, 0.078, height + 0.04, 0.078, WOOD);
        block(m, post, 0.167, 0.29, 0.167, ROCK);
        m.ring(
            (post + V::Y * (height + 0.04)).to_array(),
            0.085,
            0.,
            0.169,
            6,
            GOLD,
        );
        if sign == primary || (tall && seed.is_multiple_of(3)) {
            banner(m, post + V::Y * (height - 0.45), -sign);
        }
    }
    let steps = if tall { 12 } else { 8 };
    let sag = if tall { 0.292 } else { 0.172 };
    let wire = |k: u32| {
        let t = 2. * k as f32 / steps as f32 - 1.;
        origin + V::new(t * extent, height - sag * (1. - t * t), 0.)
    };
    let accent = if seed & 4 == 0 { 19.1 } else { 19.2 };
    for k in 0..steps {
        let a = wire(k);
        let b = wire(k + 1);
        for v in [V::Y * 0.01, V::Z * 0.01] {
            quad(m, [a - v, b - v, b + v, a + v], BRONZE);
        }
        if k == steps / 2 || (tall && (k == 2 || k == 10)) {
            let tag = if (k == steps / 2) == (seed & 8 == 0) {
                19.
            } else {
                accent
            };
            lamp(m, a, [tag, 1., 0.], if tall { 1. } else { 0.86 });
        } else if k % 2 == 1 && k < steps - 1 {
            let flag = if (k + seed % 4) % 4 < 2 { BRICK } else { BLUE };
            let left = a.lerp(b, 0.1);
            let right = a.lerp(b, 0.9);
            let tip = a.lerp(b, 0.55) + V::new(0.014, -0.23, 0.066);
            let low = left.lerp(tip, 0.23);
            let high = right.lerp(tip, 0.23);
            quad(m, [left, low, high, right], GOLD);
            m.tri(low.to_array(), tip.to_array(), high.to_array(), flag);
        }
    }
}

#[test]
fn frontage_is_supported_and_fits() {
    for id in 0..32 {
        for w in [1., 2., 3.] {
            let mut m = Mesh::default();
            draw(&mut m, V::ZERO, id, w, w);
            assert!(m.0.len() <= 1200, "{} vertices", m.0.len());
            assert!(m
                .0
                .iter()
                .all(|v| v[0].abs() < w && v[1] >= 0. && v[2] > 0.67 && v[2] < 1.));
            assert!(m.0.iter().any(|v| v[1] == 0.));
            assert!(m
                .0
                .iter()
                .filter(|v| v[3] >= 19.)
                .all(|v| v[1] > 1.7 && v[4] == 1. && v[5] == 0.));
        }
    }
}
