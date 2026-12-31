//! Local grounds face +Z. Seating uses the same measurements as the timber stands.
use super::*;

const TURF: Color = [0.054, 0.226, 0.119];
const IRIS: Color = [0.24, 0.091, 0.44];
const MOON: Color = [0.47, 0.92, 1.];

fn layout(k: Kind) -> (u32, f32) {
    match k {
        Archery => (2, 3.4),
        RaceTrack => (3, 5.2),
        _ => (2, 5.2),
    }
}

fn stands(m: &mut Mesh, k: Kind) {
    let (rows, width) = layout(k);
    for side in [-1., 1.] {
        for row in 0..rows {
            let radius = k.size() as f32 - 0.26 - row as f32 * 0.32;
            let rise = (rows - row) as f32 * 0.22;
            let p = V::new(0., 0.08, side * radius);
            let start = m.0.len();
            block(m, p, width, rise, 0.32, WOOD);
            block(m, p + V::Y * rise, width, 0.04, 0.31, ASH);
            if k == Archery {
                for v in &mut m.0[start..] {
                    v.swap(0, 2);
                    v[2] = -v[2];
                }
            }
        }
    }
}

pub(in super::super) fn seat(k: Kind, n: u32) -> V {
    let (rows, width) = layout(k);
    let per_row = k.capacity() / (2 * rows);
    let row = rows - 1 - (n / 2 / per_row) % rows;
    let across = width * ((((n / 2) % per_row) as f32 + 0.5) / per_row as f32 - 0.5);
    let sign = if n.is_multiple_of(2) { 1. } else { -1. };
    let distance = sign * (k.size() as f32 - 0.26 - row as f32 * 0.32);
    let y = 0.12 + (rows - row) as f32 * 0.22;
    if k == Archery {
        V::new(distance, y, across)
    } else {
        V::new(across, y, distance)
    }
}

pub(super) fn track(m: &mut Mesh) {
    stands(m, RaceTrack);
    let p = V::Y * 0.09;
    // Banded oval with contrasting inner and outer rails.
    for (r, s, c) in [
        (1., 0.97, IVORY),
        (0.97, 0.81, OXIDE),
        (0.81, 0.79, GILT),
        (0.79, 0.63, BRICK),
        (0.63, 0.60, IVORY),
        (0.60, 0., TURF),
    ] {
        let start = m.0.len();
        m.ring(p.to_array(), r, s, 0., 36, c);
        for v in &mut m.0[start..] {
            v[0] *= 2.85;
            v[2] *= 1.88;
        }
    }
    for side in [-1., 1.] {
        let gate = p + V::new(-0.46, 0., side * 1.49);
        for s in [-1., 1.] {
            block(m, gate + V::Z * (s * 0.43), 0.09, 1.16, 0.09, WOOD);
        }
        for n in 0..7 {
            block(
                m,
                gate + V::new(0., 1.16, (n - 3) as f32 * 0.14),
                0.17,
                0.14,
                0.14,
                if n % 2 == 0 { IVORY } else { GLASS },
            );
        }
        let stall = p + V::X * (side * 0.81);
        for x in [-0.41, 0.41] {
            for z in [-0.38, 0.38] {
                block(m, stall + V::new(x, 0., z), 0.08, 0.93, 0.08, WOOD);
            }
        }
        roof(
            m,
            stall + V::Y * 0.92,
            1.13,
            1.13,
            0.51,
            if side < 0. { TURQUOISE } else { OXIDE },
        );
        landmarks::flag(m, stall + V::Y * 1.43, GILT);
    }
}

pub(super) fn field(m: &mut Mesh) {
    stands(m, RuneField);
    let p = V::Y * 0.13;
    block(m, V::Y * 0.08, 5.87, 0.05, 4.25, TURF);
    block(m, p, 0.046, 0.01, 4.21, IVORY);
    m.ring((p + V::Y * 0.015).to_array(), 0.65, 0.6, 0.01, 16, IVORY);
    for (side, c) in [(-1., IRIS), (1., TURQUOISE)] {
        let base = p + V::X * side * 2.14;
        m.ring(base.to_array(), 0.66, 0., 0.04, 8, c);
        for (h, b, t, col) in [
            (0.04, 0.49, 0.38, ROCK),
            (0.28, 0.38, 0.44, GILT),
            (0.52, 0., 0.29, MOON),
            (0.76, 0.29, 0., c),
        ] {
            m.ring((base + V::Y * h).to_array(), b, t, 0.24, 5, col);
        }
        landmarks::halo(m, base + V::Y * 0.86, 0.55, V::Z, MOON);
        for sign in [-1., 1.] {
            let tower = base + V::new(-0.1, 0., sign * 1.58);
            m.ring(tower.to_array(), 0.31, 0.24, 1.15, 6, SLATE);
            m.ring((tower + V::Y * 1.15).to_array(), 0.41, 0., 0.72, 6, c);
            landmarks::flag(m, tower + V::Y * 1.87, c);
            block(
                m,
                p + V::new(side * 0.84, 0., sign * 1.08),
                0.51,
                0.45,
                0.7,
                ROCK,
            );
        }
    }
}

pub(super) fn range(m: &mut Mesh) {
    stands(m, Archery);
    block(m, V::Y * 0.08, 2.46, 0.035, 3.88, TURF);
    block(m, V::new(0., 0.117, 1.19), 2.41, 0.02, 0.06, IVORY);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.59;
        let p = V::new(x, 0.12, -1.37);
        block(m, p, 0.085, 1., 0.09, WOOD);
        block(m, p + V::Z * 1.34, 0.028, 0.01, 2.36, ASH);
        let face = p + V::Y * 0.91;
        for (r, s, c) in [
            (0.27, 0.20, IRIS),
            (0.20, 0.14, MOON),
            (0.14, 0.08, OXIDE),
            (0.08, 0., GILT),
        ] {
            let start = m.0.len();
            m.ring([0.; 3], r, s, 0., 16, c);
            for v in &mut m.0[start..] {
                v[0] += face.x;
                v[1] = face.y + v[2];
                v[2] = face.z + 0.06;
            }
        }
        landmarks::halo(m, face + V::Z * 0.06, 0.26, V::X, IVORY);
    }
    for x in [-1.13, 1.13] {
        let p = V::new(x, 0.12, -1.72);
        block(m, p, 0.085, 1.4, 0.085, WOOD);
        m.ring((p + V::Y * 1.4).to_array(), 0.15, 0.1, 0.32, 6, MOON);
        m.ring((p + V::Y * 1.72).to_array(), 0.22, 0., 0.32, 6, IRIS);
    }
}

pub(super) fn pavilion(m: &mut Mesh) {
    stands(m, Pavilion);
    for side in [-1., 1.] {
        for sign in [-1., 1.] {
            let p = V::new(side * 1.59, 0.08, sign * 1.12);
            for x in [-0.75, 0.75] {
                block(m, p + V::X * x, 0.1, 1.49, 0.1, WOOD);
            }
            let tint = if side == sign { TURQUOISE } else { OXIDE };
            roof(m, p + V::Y * 1.47, 1.95, 1.47, 0.68, tint);
            block(m, p + V::Y * 1.32, 1.88, 0.16, 1.39, IVORY);
            block(m, p, 1., 0.49, 0.49, WOOD);
            block(m, p + V::Y * 0.49, 1.15, 0.08, 0.59, ASH);
            for i in -1..=1 {
                m.ring(
                    (p + V::new(i as f32 * 0.35, 0.57, 0.)).to_array(),
                    0.07,
                    0.14,
                    0.23,
                    7,
                    if i == 0 { GILT } else { tint },
                );
            }
        }
    }
    m.ring([0., 0.08, 0.], 0.72, 0.52, 0.57, 8, SLATE);
    m.ring([0., 0.65, 0.], 0.18, 0.13, 0.36, 8, GILT);
    m.ring([0., 1.01, 0.], 0.13, 0.48, 0.52, 8, GILT);
    m.ring([0., 1.53, 0.], 0.48, 0., 0.01, 8, IVORY);
}

#[test]
fn stands_keep_every_ticket_inside_the_ground() {
    for k in [Archery, RuneField, Pavilion, RaceTrack] {
        let mut seats = Vec::new();
        for i in 0..k.capacity() {
            let p = seat(k, i);
            assert!(p.x.abs().max(p.z.abs()) < k.size() as f32);
            assert!(!seats.contains(&p));
            seats.push(p);
        }
    }
}
