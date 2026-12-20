//! Dress the walking rig in local coordinates. Keep far crowds inexpensive.
use super::*;
use crate::actors::rod;
use std::f32::consts::TAU;

const BRASS: Color = [0.95, 0.52, 0.095];
const LEATHER: Color = [0.091, 0.036, 0.014];
const DYES: [Color; 6] = [
    BRICK,
    SLATE,
    [0.39, 0.094, 0.18],
    [0.042, 0.24, 0.13],
    [0.064, 0.136, 0.36],
    [0.73, 0.27, 0.03],
];

pub(super) fn distance(g: &Meadow, p: V) -> f32 {
    let (s, c) = g.camera.yaw.sin_cos();
    let (h, r) = g.camera.pitch.sin_cos();
    (g.camera.target + g.camera.radius * V::new(r * s, h, r * c)).distance(p)
}

pub(super) fn walker(m: &mut Mesh, phase: f32, dwarf: bool, elf: bool, seed: u32, distance: f32) {
    let dye = seed.wrapping_mul(0x9e3779b9).rotate_left(13);
    let cloth = if elf {
        [0.027, 0.39, 0.25]
    } else {
        DYES[(dye % 6) as usize]
    };
    let shoulder = if dwarf { 1.13 } else { 1.434 } + 0.025 * (phase * TAU * 2.).cos();
    let head = V::Y * (shoulder + 0.235);
    if distance > 17. {
        let w = if dwarf { 0.33 } else { 0.247 };
        if distance < 48. {
            let stride = (phase * TAU).cos() * 0.19;
            for side in [-1., 1.] {
                block(
                    m,
                    V::new(side * stride, 0., side * 0.105),
                    0.18,
                    shoulder - 0.5,
                    0.15,
                    LEATHER,
                )
            }
        }
        let base = if distance < 48. { shoulder - 0.67 } else { 0. };
        m.ring([0., base, 0.], w, w * 0.94, shoulder - base, 5, cloth);
        m.ring([0., shoulder, 0.], 0.126, 0.165, 0.33, 5, PLASTER);
        m.ring(
            [0., shoulder + 0.29, 0.],
            if dwarf || dye & 128 != 0 { 0.29 } else { 0.19 },
            0.112,
            if elf { 0.41 } else { 0.16 },
            5,
            if dwarf || dye & 128 != 0 { BRASS } else { WOOD },
        );
        return;
    }
    let first = m.0.len();
    crate::actors::walker(m, phase, dwarf, seed);
    // Draw a consistent merchant palette at both levels of detail.
    let skin = [
        [0.79, 0.40, 0.205],
        [0.54, 0.245, 0.125],
        [0.33, 0.113, 0.063],
        [0.89, 0.51, 0.29],
    ][((dye >> 6) % 4) as usize];
    for v in &mut m.0[first..] {
        if v[3..] == [0.74, 0.36, 0.18] {
            v[3..].copy_from_slice(&skin);
        }
    }
    let width = if dwarf { 0.255 } else { 0.192 };
    let waist = V::Y * (shoulder - 0.42);
    let scarf = if elf {
        [0.46, 0.69, 0.19]
    } else if dwarf {
        [0.82, 0.216, 0.031]
    } else {
        DYES[((dye % 6 + 3) % 6) as usize]
    };
    let hem_y = shoulder
        - if !dwarf && dye & 256 != 0 {
            0.965
        } else {
            0.68
        };
    let hem_width = width * if !dwarf && dye & 256 != 0 { 1.7 } else { 1.36 };
    m.ring(
        [0., hem_y, 0.],
        hem_width,
        width * 1.11,
        waist.y - hem_y,
        10,
        cloth,
    );
    m.ring(
        [0., hem_y, 0.],
        hem_width + 0.005,
        hem_width,
        0.029,
        10,
        BRASS,
    );
    m.ring(
        [0., shoulder - 0.05, 0.],
        width * 1.25,
        width * 0.9,
        0.105,
        10,
        scarf,
    );
    let pouch = waist + V::new(0.113, -0.134, -width * 1.09);
    let collar = V::new(width * 0.86, shoulder - 0.022, width * 0.64);
    let center = waist + V::new(width * 1.17, 0.157, 0.);
    rod(m, collar, center, 0.034, 0.037, LEATHER);
    rod(m, center, pouch + V::Y * 0.087, 0.036, 0.038, LEATHER);
    m.ring(pouch.to_array(), 0.086, 0.108, 0.152, 8, WOOD);
    m.ring(
        (pouch + V::Y * 0.14).to_array(),
        0.113,
        0.081,
        0.043,
        8,
        LEATHER,
    );
    for side in [-1., 1.] {
        let brow = head + V::new(0.144, 0.078, side * 0.057);
        rod(
            m,
            brow,
            brow + V::new(-0.035, 0.007, side * 0.059),
            0.015,
            0.01,
            LEATHER,
        );
        if !elf {
            let ear = head + V::new(-0.004, -0.018, side * 0.148);
            rod(
                m,
                ear,
                ear + V::new(-0.025, 0.067, side * 0.033),
                0.04,
                0.019,
                skin,
            );
        }
    }
    if !dwarf {
        rod(
            m,
            head + V::new(0.138, -0.077, -0.048),
            head + V::new(0.138, -0.077, 0.048),
            0.009,
            0.009,
            [0.34, 0.071, 0.031],
        );
    }
    let mantle = if dwarf { 0.31 } else { 0.235 };
    let hem = V::new(
        -mantle - 0.089 - (phase * TAU).cos() * 0.066,
        shoulder - 0.72,
        0.,
    );
    for side in [-1., 1.] {
        let a = V::new(-0.115, shoulder, side * mantle);
        let b = hem + V::Z * side * (mantle + 0.074);
        let fold = V::new(-mantle, shoulder + 0.034, 0.);
        quad(
            m,
            [a, b, hem, fold],
            cloth.map(|v| v * if side < 0. { 0.62 } else { 0.83 }),
        );
        rod(m, b, hem, 0.014, 0.014, BRASS);
        if elf {
            rod(
                m,
                head + V::Z * side * 0.14,
                head + V::new(-0.093, 0.135, side * 0.27),
                0.057,
                0.005,
                [0.77, 0.4, 0.19],
            );
        }
    }
    if dwarf {
        for side in [-1., 1.] {
            let tie = head + V::new(0.17, -0.234, side * 0.051);
            rod(m, tie, tie + V::Y * 0.048, 0.054, 0.055, BRASS)
        }
    } else if elf || dye & 128 != 0 {
        let tip = head + V::new(-0.21, 0.53, 0.12);
        rod(
            m,
            head + V::new(-0.053, 0.161, 0.125),
            tip,
            0.02,
            0.011,
            BRASS,
        );
        rod(
            m,
            tip - V::Y * 0.20,
            tip,
            0.064,
            0.004,
            if elf { cloth } else { BRICK },
        );
    } else {
        let bag = V::new(-0.324, shoulder - 0.37, 0.);
        block(m, bag, 0.17, 0.31, 0.35, WOOD);
        block(m, bag + V::new(-0.03, 0.18, 0.), 0.18, 0.115, 0.37, LEATHER);
        block(
            m,
            bag + V::new(-0.124, 0.135, 0.),
            0.021,
            0.067,
            0.055,
            BRASS,
        );
    }
}

/// Props follow the existing two-link arm rather than floating above a head.
pub(super) fn carry(m: &mut Mesh, phase: f32, dwarf: bool, meals: u32, minute: u16, seed: u32) {
    let lantern = !(370..1080).contains(&minute) && seed.is_multiple_of(3);
    if meals == 0 && !lantern {
        return;
    }
    let width = if dwarf { 0.255 } else { 0.192 };
    let shoulder = if dwarf { 1.13 } else { 1.434 } + 0.025 * (phase * TAU * 2.).cos();
    let swing = -(TAU * phase).cos() * 0.41;
    let hand = V::new(
        swing.sin() * 0.275 + (swing + 0.38).sin() * 0.27,
        shoulder - 0.065 - swing.cos() * 0.275 - (swing + 0.38).cos() * 0.27,
        -width * 1.1 - 0.0275,
    );
    let base = hand + V::new(0., -0.36, -0.127);
    let r = if meals > 0 { 0.164 } else { 0.089 };
    for side in [-1., 1.] {
        rod(
            m,
            hand,
            base + V::new(r * side, 0.175, 0.),
            0.017,
            0.015,
            LEATHER,
        );
    }
    if meals > 0 {
        for i in 0..5 {
            let low = base + V::Y * (i as f32 * 0.038);
            let w = 0.125 + 0.011 * i as f32;
            m.ring(
                low.to_array(),
                w,
                w + 0.013,
                0.038,
                8,
                if i % 2 == 0 {
                    [0.58, 0.26, 0.074]
                } else {
                    WOOD
                },
            );
        }
        for i in 0..meals.min(4) {
            let q = base
                + V::new(
                    if i % 2 == 0 { -0.066 } else { 0.066 },
                    0.184,
                    if i < 2 { -0.06 } else { 0.06 },
                );
            m.ring(
                q.to_array(),
                0.082,
                0.04,
                0.107,
                6,
                [BRICK, BRASS, [0.24, 0.47, 0.045], PLASTER][i as usize],
            );
        }
    } else {
        m.ring(base.to_array(), 0.094, 0.095, 0.034, 6, LEATHER);
        m.ring(
            (base + V::Y * 0.034).to_array(),
            r,
            r,
            0.141,
            6,
            [1., 0.52, 0.088],
        );
        m.ring(
            (base + V::Y * 0.175).to_array(),
            0.118,
            0.021,
            0.089,
            6,
            BRASS,
        );
    }
}

pub(super) fn cart(m: &mut Mesh, p: V, dir: V, travel: f32, full: bool, near: bool) {
    let first = m.0.len();
    let (s, c) = dir.z.atan2(dir.x).sin_cos();
    block(m, V::Y * 0.106, 0.47, 0.042, 0.324, LEATHER);
    for side in [-1., 1.] {
        block(
            m,
            V::new(side * 0.222, 0.148, 0.),
            0.026,
            0.132,
            0.328,
            WOOD,
        );
        let hub = V::new(0., 0.119, 0.198 * side);
        if near {
            for j in 0..3 {
                block(
                    m,
                    V::new(0., 0.148 + j as f32 * 0.048, 0.152 * side),
                    0.42,
                    0.04,
                    0.021,
                    [0.42, 0.158, 0.042],
                );
            }
            let rim = |i: usize| {
                let (sin, cos) = (TAU * i as f32 / 12. - travel / 0.108).sin_cos();
                hub + V::new(cos, sin, 0.) * 0.108
            };
            for j in 0..12 {
                rod(m, rim(j), rim(j + 1), 0.012, 0.012, LEATHER);
                if j % 2 == 0 {
                    rod(m, hub, rim(j), 0.008, 0.008, WOOD)
                }
            }
            rod(m, hub, hub + V::Z * side * 0.024, 0.03, 0.02, BRASS);
        } else {
            block(m, V::new(0., 0.148, 0.152 * side), 0.43, 0.138, 0.021, WOOD);
            rod(m, hub, hub + V::Z * side * 0.025, 0.109, 0.109, LEATHER);
        }
        if full {
            for z in [-0.074, 0.074] {
                let sack = V::new(side * 0.1, 0.153, z);
                m.ring(sack.to_array(), 0.068, 0.088, 0.16, 6, PLASTER);
                m.ring(
                    (sack + V::Y * 0.16).to_array(),
                    0.088,
                    0.025,
                    0.069,
                    6,
                    BRASS,
                );
                if near {
                    m.ring(
                        (sack + V::Y * 0.228).to_array(),
                        0.018,
                        0.03,
                        0.031,
                        5,
                        WOOD,
                    );
                }
            }
        }
        if near {
            rod(
                m,
                V::new(0.12, 0.128, side * 0.108),
                V::new(0.49, 0.21, side * 0.108),
                0.012,
                0.011,
                WOOD,
            );
        }
    }
    for v in &mut m.0[first..] {
        let (x, z) = (v[0], v[2]);
        v[0] = p.x + c * x - s * z;
        v[1] += p.y;
        v[2] = p.z + s * x + c * z;
    }
}

#[test]
fn detail_budget_and_wheel_travel() {
    let mut close = Mesh::default();
    let mut far = Mesh::default();
    walker(&mut close, 0.3, false, true, 46, 4.);
    walker(&mut far, 0.3, false, true, 46, 50.);
    assert!(far.0.len() * 8 < close.0.len());
    for i in 0..16 {
        let mut mesh = Mesh::default();
        cart(&mut mesh, V::ZERO, V::Z, i as f32 * 0.125, true, true);
        assert!(mesh
            .0
            .iter()
            .all(|v| v[1] > -0.002 && v[1] < 0.5 && v.iter().all(|x| x.is_finite())));
    }
}
