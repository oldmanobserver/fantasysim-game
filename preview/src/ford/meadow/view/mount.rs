//! Mounted street view. Cross sections run from the withers through the
//! poll and down the bridge of the nose. Local Z points along the street.
use super::*;
use std::f32::consts::TAU;

const CHESTNUT: Color = [0.426, 0.106, 0.035];
const UMBER: Color = [0.065, 0.021, 0.014];
const BRIDLE: Color = [0.058, 0.027, 0.021];
const BUCKLE: Color = [0.874, 0.46, 0.118];

fn ear(m: &mut Mesh, sign: f32, twitch: f32) {
    // The inner rim rolls into the forward-facing ear. The base is buried
    // in the poll, so ear rotation never separates it from the head.
    let section = [
        (0., 0.024, 0.024),
        (0.042, 0.038, 0.029),
        (0.087, 0.031, 0.025),
        (0.126, 0.017, 0.015),
        (0.148, 0.003, 0.004),
    ];
    let at = |i: usize, j: usize| {
        let (y, w, d) = section[i];
        let (sin, cos) = (TAU * j as f32 / 10.).sin_cos();
        let x = cos * w;
        let z = sin * d - sin.max(0.).powi(4) * d * 1.18;
        let pivot = twitch + 0.36;
        let (a, b) = pivot.sin_cos();
        V::new(
            sign * (0.072 + 0.223 * y + b * x + a * z),
            -0.464 + y,
            0.862 + y * (0.354 + twitch) + b * z - a * x,
        )
    };
    for i in 0..section.len() - 1 {
        for j in 0..10 {
            let gain = match j {
                1..=3 => 0.34,
                0 | 4 => 1.42,
                6 | 7 => 1.07,
                _ => 0.81,
            };
            let hue = if i == 3 {
                UMBER
            } else {
                CHESTNUT.map(|v| v * gain * (0.73 + i as f32 * 0.13))
            };
            quad(
                m,
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                hue,
            );
        }
    }
    let cap = V::new(sign * 0.105, -0.311, 0.862 + 0.148 * (0.354 + twitch));
    for j in 0..10 {
        m.tri(
            at(4, j).to_array(),
            at(4, j + 1).to_array(),
            cap.to_array(),
            UMBER,
        );
    }
}

fn mane(m: &mut Mesh, cycle: f32) {
    // Locks overlap along the crest. The off-centre part and swept tips
    // move a little later than the underlying neck during each footfall.
    for i in 0..19 {
        let z = 0.58 + 0.021 * i as f32;
        let y = -0.374 - 2.01 * (z - 0.808).powi(2);
        let phase = cycle - 3. * z;
        let part = (phase * 2.).sin() * 0.008 + 0.008 * (i as f32 * 0.79).sin();
        for s in [-1., 1.] {
            let key = i * 2 + u32::from(s > 0.);
            let w = 0.046 + noise(key) * 0.029;
            let sheen = 0.65 + noise(key + 11) * 0.69;
            let tint = UMBER.map(|v| v * sheen);
            let from = V::new(part, y - 0.003, z);
            let a = from + V::new(s * w * 0.39, 0.017, -0.012);
            let b = from + V::new(s * w * 0.74, 0.003, -0.038);
            let tip = from + V::new(s * w + phase.sin() * 0.008, -0.044, -0.088);
            let strip = V::new(0., 0.002, 0.019);
            for (left, right) in [(from, a), (a, b), (b, tip)] {
                let crest = (left + right) * 0.5 + V::Y * 0.004;
                quad(
                    m,
                    [left - strip, left + strip, crest + strip, crest - strip],
                    tint,
                );
                quad(
                    m,
                    [crest - strip, crest + strip, right + strip, right - strip],
                    tint.map(|v| v * 0.68),
                );
            }
        }
    }
}

fn tack(m: &mut Mesh, sign: f32, cycle: f32) {
    use crate::actors::rod;
    let cheek = V::new(0.124 * sign, -0.454, 0.948);
    let bit = V::new(0.119 * sign, -0.56, 1.094);
    let back = V::new(0.249 * sign, -0.268, 0.403);
    let loose = (bit + back) * 0.5 - V::Y * (0.008 + 0.008 * cycle.cos());
    // Two runs of narrow leather with a brass boss over the cheekpiece.
    for (a, b) in [(cheek, bit), (bit, loose), (loose, back)] {
        rod(m, a, b, 0.007, 0.007, BRIDLE);
    }
    let strap = |t: f32| {
        V::new(
            sign * (0.131 * (t * 1.32).sin()),
            -0.388 - 0.076 * t * t,
            0.821 + 0.126 * t,
        )
    };
    for j in 0..6 {
        let a = strap(j as f32 / 6.);
        let b = strap((j + 1) as f32 / 6.);
        let offset = V::Z * 0.017;
        quad(m, [a - offset, b - offset, b + offset, a + offset], BRIDLE);
    }
    rod(m, cheek, cheek - V::Z * 0.024, 0.022, 0.016, BUCKLE);
    rod(
        m,
        cheek - V::Z * 0.023,
        cheek - V::Z * 0.029,
        0.009,
        0.004,
        [1., 0.712, 0.284],
    );
}

/// Phase advances once per stride. The eye already contains the rider's
/// movement, so only the horse's relative nod and sway are added here.
pub(super) fn draw(m: &mut Mesh, eye: V, forward: V, phase: f32) {
    let start = m.0.len();
    let cycle = phase * TAU;
    let sections = [
        (0.236, -0.896, 0.213, 0.251),
        (0.488, -0.707, 0.172, 0.213),
        (0.663, -0.595, 0.143, 0.179),
        (0.763, -0.568, 0.127, 0.173),
        (0.854, -0.534, 0.125, 0.146),
        (0.936, -0.526, 0.129, 0.128),
        (1.024, -0.573, 0.126, 0.118),
        (1.129, -0.693, 0.095, 0.102),
        (1.206, -0.761, 0.081, 0.072),
        (1.238, -0.772, 0.041, 0.039),
    ];
    let at = |i: usize, j: usize| {
        let (z, y, w, h) = sections[i];
        let (s, c) = (TAU * j as f32 / 24.).sin_cos();
        V::new(s * w, y + h * c, z)
    };
    for i in 0..sections.len() - 1 {
        for j in 0..24 {
            let fur = 0.684 + 0.426 * (TAU * (j as f32 + 0.5) / 24.).cos().max(0.);
            let hue = if i >= 7 {
                UMBER
            } else {
                CHESTNUT.map(|v| v * fur)
            };
            quad(
                m,
                [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)],
                hue,
            );
        }
    }
    for sign in [-1., 1.] {
        ear(m, sign, 0.112 * (cycle + sign).sin());
        tack(m, sign, cycle);
    }
    mane(m, cycle);
    let right = forward.cross(V::Y);
    for v in &mut m.0[start..] {
        let z = v[2];
        let x = v[0] + 0.014 * z * cycle.sin();
        let y = v[1] + 0.013 * z * (2. * cycle).cos();
        v[..3].copy_from_slice(&(eye + forward * z + right * x + V::Y * y).to_array());
    }
}

#[test]
fn saddle_view_keeps_the_road_in_sight() {
    let eye = V::new(43., 2.76, -55.);
    for f in [V::X, -V::Z, (V::X + V::Z).normalize()] {
        for i in 0..8 {
            let mut m = Mesh::default();
            draw(&mut m, eye, f, i as f32 / 8.);
            assert!(m.0.len() < 5200);
            let mut visible = [false; 2];
            for v in &m.0 {
                let q = V::new(v[0], v[1], v[2]) - eye;
                let depth = q.dot(f);
                assert!(depth > 0.08);
                let slope = -q.y / depth;
                assert!(slope > 0.294);
                if slope < 0.38 {
                    visible[usize::from(q.dot(f.cross(V::Y)) > 0.)] = true;
                }
            }
            assert_eq!(visible, [true, true]);
        }
    }
}
