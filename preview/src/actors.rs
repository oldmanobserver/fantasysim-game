// Authored low-poly rigs. Local +X is forward, +Y up. The two-link leg
// solver works in the sagittal plane with stance feet fixed in world space.
use crate::scene::Mesh;
use glam::Vec3 as V;
use std::f32::consts::{PI, TAU};
type Color = [f32; 3];
const BOOT: Color = [0.115, 0.041, 0.018];
const SKIN: Color = [0.74, 0.36, 0.18];
const GOLD: Color = [0.94, 0.51, 0.064];
const CREAM: Color = [0.94, 0.79, 0.48];
const DARK: Color = [0.027, 0.014, 0.018];
pub fn rod(m: &mut Mesh, a: V, b: V, r: f32, s: f32, c: Color) {
    let axis = (b - a).normalize_or_zero();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let dir = |i: usize| {
        let (y, x) = (TAU * i as f32 / 8.).sin_cos();
        x * u + y * v
    };
    for i in 0..8 {
        let (d, e) = (dir(i), dir(i + 1));
        let (p, q, t, w) = (
            (a + d * r).to_array(),
            (a + e * r).to_array(),
            (b + d * s).to_array(),
            (b + e * s).to_array(),
        );
        m.tri(p, q, t, c);
        m.tri(q, w, t, c);
        m.tri(t, w, b.to_array(), c);
        m.tri(p, a.to_array(), q, c)
    }
}
fn oval(m: &mut Mesh, p: V, size: V, c: Color) {
    let point = |i: usize, j: usize| {
        let (y, h) = (PI * (j as f32 / 5. - 0.5)).sin_cos();
        let (z, x) = (TAU * i as f32 / 9.).sin_cos();
        (p + size * V::new(x * h, y, z * h)).to_array()
    };
    for i in 0..9 {
        for j in 0..5 {
            let (a, b, d, e) = (
                point(i, j),
                point(i + 1, j),
                point(i, j + 1),
                point(i + 1, j + 1),
            );
            m.tri(a, d, b, c);
            m.tri(b, d, e, c)
        }
    }
}
fn foot(phase: f32, stride: f32) -> V {
    let f = phase.rem_euclid(1.);
    if f < 0.5 {
        V::X * (0.25 - f) * stride
    } else {
        let u = (f - 0.5) * 2.;
        V::new(
            (-0.25 + 0.5 * u * u * (3. - 2. * u)) * stride,
            0.136 * (PI * u).sin(),
            0.,
        )
    }
}
fn knee(a: V, b: V, len: f32, sign: f32) -> V {
    let d = b - a;
    (a + b) * 0.5
        + V::new(-d.y, d.x, 0.).normalize_or_zero()
            * sign
            * (len * len - d.length_squared() * 0.25).max(0.).sqrt()
}
pub(crate) fn walker(m: &mut Mesh, phase: f32, short: bool, seed: u32) {
    let dye = seed.wrapping_mul(0x9e3779b9).rotate_left(13);
    let coat = [
        [0.67, 0.072, 0.019],
        [0.035, 0.31, 0.39],
        [0.43, 0.16, 0.32],
        [0.1, 0.29, 0.09],
        [0.16, 0.18, 0.42],
        [0.79, 0.36, 0.04],
    ][(dye % 6) as usize];
    let hair = [
        BOOT,
        [0.46, 0.134, 0.023],
        [0.66, 0.47, 0.17],
        [0.16, 0.061, 0.025],
    ][((dye >> 9) % 4) as usize];
    let (hip, width, len) = if short {
        (0.61, 0.255, 0.315)
    } else {
        (0.914, 0.192, 0.46)
    };
    let root = V::Y * (hip + 0.025 * (phase * TAU * 2.).cos());
    let shoulder = root + V::Y * 0.52;
    rod(m, root - V::Y * 0.10, shoulder, width * 1.15, width, coat);
    rod(
        m,
        root + V::Y * 0.07,
        root + V::Y * 0.16,
        width * 1.14,
        width * 1.12,
        BOOT,
    );
    oval(
        m,
        root + V::new(width * 1.15, 0.115, 0.),
        V::new(0.029, 0.054, 0.066),
        GOLD,
    );
    rod(
        m,
        shoulder - V::Y * 0.045,
        shoulder + V::Y * 0.053,
        width * 1.13,
        width * 0.78,
        if short { CREAM } else { GOLD },
    );
    let head = shoulder + V::Y * 0.235;
    oval(m, head, V::new(0.157, 0.21, 0.159), SKIN);
    oval(
        m,
        head + V::new(-0.061, 0.048, 0.),
        V::new(0.145, 0.195, 0.172),
        hair,
    );
    oval(m, head + V::X * 0.153, V::new(0.044, 0.048, 0.047), SKIN);
    if short {
        rod(
            m,
            head - V::Y * 0.32 + V::X * 0.106,
            head - V::Y * 0.045 + V::X * 0.077,
            0.057,
            0.162,
            hair,
        );
        rod(
            m,
            head + V::Y * 0.092,
            head + V::Y * 0.237,
            0.21,
            0.115,
            [0.17, 0.22, 0.27],
        );
        rod(
            m,
            head + V::Y * 0.095,
            head + V::Y * 0.135,
            0.214,
            0.209,
            GOLD,
        );
    } else if dye & 128 != 0 {
        rod(
            m,
            head + V::Y * 0.12,
            head + V::Y * 0.152,
            0.362,
            0.34,
            CREAM,
        );
        rod(
            m,
            head + V::Y * 0.15,
            head + V::Y * 0.331,
            0.203,
            0.105,
            GOLD,
        );
        rod(m, head + V::Y * 0.15, head + V::Y * 0.201, 0.21, 0.18, coat);
    }
    for side in [-1.0_f32, 1.] {
        let f = phase + side.max(0_f32) * 0.5;
        let offset = V::Z * (side * width * 0.52);
        let ankle = foot(f, if short { 0.92 } else { 1.16 }) + offset + V::Y * 0.093;
        let k = knee(root + offset, ankle, len, 1.);
        rod(m, root + offset, k, 0.096, 0.082, [0.094, 0.077, 0.088]);
        rod(m, k, ankle, 0.085, 0.068, BOOT);
        oval(
            m,
            ankle + V::new(0.045, -0.013, 0.),
            V::new(0.157, 0.083, 0.087),
            BOOT,
        );
        let arm = shoulder + V::Z * (side * width * 1.1) - V::Y * 0.065;
        let swing = -(TAU * f).cos() * 0.41;
        let elbow = arm + V::new(swing.sin(), -swing.cos(), side * 0.1) * 0.275;
        let hand = elbow + V::new((swing + 0.38).sin(), -(swing + 0.38).cos(), 0.) * 0.27;
        rod(m, arm, elbow, 0.11, 0.087, coat);
        rod(m, elbow, hand, 0.084, 0.057, CREAM);
        oval(m, hand, V::splat(0.078), SKIN);
        oval(
            m,
            head + V::new(0.132, 0.032, side * 0.074),
            V::splat(0.019),
            DARK,
        );
    }
}
fn sheep(m: &mut Mesh, phase: f32) {
    let wool = [0.96, 0.89, 0.69];
    let body = V::Y * (0.56 + 0.019 * (TAU * phase * 2.).cos());
    oval(m, body, V::new(0.54, 0.36, 0.317), wool);
    for i in 0..7 {
        let a = i as f32 * TAU / 7.;
        oval(
            m,
            body + V::new(a.cos() * 0.287, 0.135, a.sin() * 0.142),
            V::splat(0.225),
            wool,
        )
    }
    let h = body + V::new(0.495, 0.12 + 0.038 * (phase * TAU).sin(), 0.);
    oval(m, h, V::new(0.177, 0.225, 0.166), DARK);
    oval(m, h + V::Y * 0.187, V::new(0.19, 0.11, 0.18), wool);
    for s in [-1., 1.] {
        oval(
            m,
            h + V::new(0., 0.096, s * 0.19),
            V::new(0.087, 0.055, 0.131),
            BOOT,
        );
        oval(
            m,
            h + V::new(0.135, 0.039, s * 0.088),
            V::splat(0.025),
            CREAM,
        );
        for end in [-1., 1.] {
            let p = V::new(end * 0.307, 0., s * 0.145);
            let hoof = p + foot(phase + if s * end < 0. { 0.5 } else { 0. }, 0.76) + V::Y * 0.033;
            let top = p + body - V::Y * 0.141;
            let k = knee(top, hoof, 0.233, -end);
            rod(m, top, k, 0.071, 0.044, BOOT);
            rod(m, k, hoof, 0.043, 0.033, DARK);
            oval(m, hoof, V::new(0.062, 0.036, 0.045), DARK)
        }
    }
}
// Rounded racetrack. Phase follows travelled metres, independent of render rate.
pub fn troupe(m: &mut Mesh, time: f32, y: f32, seed: u32) {
    let half = 22. + PI * 0.78;
    for (i, start) in [15., 17., 19.].into_iter().enumerate() {
        let dist = time * 0.93 + start;
        let s = dist.rem_euclid(half * 2.);
        let u = s % half;
        let angle = ((u - 22.) / 0.78).max(0.);
        let mut x = u.min(22.) + 0.78 * angle.sin();
        let mut z = -0.78 * angle.cos();
        let mut yaw = angle;
        if s >= half {
            x = 22. - x;
            z = -z;
            yaw += PI
        }
        let first = m.0.len();
        if i == 2 {
            sheep(m, dist / 0.76)
        } else {
            walker(
                m,
                dist / if i == 0 { 1.16 } else { 0.92 },
                i == 1,
                seed.rotate_right(i as u32),
            )
        }
        let (sin, cos) = yaw.sin_cos();
        for p in &mut m.0[first..] {
            let (a, b) = (p[0], p[2]);
            p[0] = x - 70. + cos * a - sin * b;
            p[1] += y;
            p[2] = 10. + z + sin * a + cos * b;
        }
    }
}
#[test]
fn planted_feet_and_bounded_motion() {
    for stride in [0.76, 0.92, 1.16] {
        for i in 0..50 {
            let f = i as f32 / 100.;
            let p = foot(f, stride);
            assert!((p.x + f * stride - stride * 0.25).abs() < 1e-5);
            assert_eq!(p.y, 0.)
        }
    }
    for i in 0..40 {
        let mut m = Mesh::default();
        troupe(&mut m, i as f32 * 0.31, 0., 841);
        assert!(m
            .0
            .iter()
            .all(|p| p[1] >= -0.005 && p.iter().all(|x| x.is_finite())))
    }
}
