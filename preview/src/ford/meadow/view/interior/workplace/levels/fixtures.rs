//! Front bays of larger production buildings. Keep the middle of each room clear.
use super::*;

pub(super) fn brewhouse(m: &mut Mesh, p: V, level: usize) {
    if level == 0 {
        let metal = if p.x < 0. { COPPER } else { OAK };
        m.ring(p.to_array(), 0.17, 0.17, 0.073, 12, INK);
        m.ring(
            (p + V::Y * 0.073).to_array(),
            0.154,
            0.179,
            0.361,
            12,
            metal,
        );
        for (y, r) in [(0.097, 0.166), (0.388, 0.184)] {
            m.ring((p + V::Y * y).to_array(), r, r, 0.028, 12, BRASS);
        }
        if p.x < 0. {
            // Copper kettle and swan neck.
            m.ring(
                (p + V::Y * 0.434).to_array(),
                0.179,
                0.034,
                0.099,
                12,
                COPPER,
            );
            let neck = p + V::Y * 0.667;
            let spout = neck + V::X * 0.222;
            for (a, b) in [
                (p + V::Y * 0.53, neck),
                (neck, spout),
                (spout, spout - V::Y * 0.237),
            ] {
                crate::actors::rod(m, a, b, 0.025, 0.025, BRASS);
            }
        } else {
            // Open mash tun and paddle.
            m.ring((p + V::Y * 0.434).to_array(), 0.168, 0.16, 0.009, 12, BRASS);
            let top = p + V::new(0.111, 0.71, 0.);
            crate::actors::rod(m, p + V::Y * 0.44, top, 0.016, 0.016, WOOD);
            block(m, top, 0.082, 0.026, 0.038, WOOD);
        }
        return;
    }
    table(m, p, 0.537, 0.311, 0.282);
    let q = p + V::Y * 0.282;
    if level >= 2 && p.x < 0. {
        book(m, q - V::X * 0.115);
        pot(m, q + V::X * 0.109, COPPER, WATER);
    } else {
        for j in -2..=2 {
            let bottle = q + V::X * j as f32 * 0.098;
            let tint = if p.x < 0. { JADE } else { SLATE };
            for (h, a, b, d, c) in [
                (0., 0.041, 0.041, 0.104, tint),
                (0.104, 0.041, 0.018, 0.034, tint),
                (0.138, 0.018, 0.018, 0.046, tint),
                (0.184, 0.016, 0.016, 0.015, OAK),
                (0.028, 0.042, 0.042, 0.044, IVORY),
            ] {
                m.ring((bottle + V::Y * h).to_array(), a, b, d, 8, c);
            }
        }
    }
}

pub(super) fn metalwork(m: &mut Mesh, p: V, level: usize, staff: bool) {
    if level == 0 && p.x < 0. {
        // Forge opening faces inward.
        let start = m.0.len();
        oven(m, p, staff);
        for v in &mut m.0[start..] {
            v[0] = 2. * p.x - v[0];
            v[2] = 2. * p.z - v[2];
        }
        return;
    }
    table(m, p, 0.51, 0.302, 0.294);
    let q = p + V::Y * 0.294;
    if level == 0 {
        pot(m, q + V::X * 0.095, INK, WATER);
        hammer(m, q - V::X * 0.133, SLATE);
    } else if p.x < 0. && level == 1 {
        // Bench grinder with stand, axle and hand crank.
        for x in [-0.079, 0.079] {
            block(m, q + V::X * x, 0.037, 0.184, 0.204, WOOD);
        }
        let axle = q + V::Y * 0.165;
        crate::actors::rod(
            m,
            axle - V::X * 0.046,
            axle + V::X * 0.046,
            0.144,
            0.144,
            ROCK,
        );
        crate::actors::rod(
            m,
            axle - V::X * 0.191,
            axle + V::X * 0.191,
            0.026,
            0.026,
            BRASS,
        );
        block(m, axle + V::X * 0.182, 0.024, 0.084, 0.04, INK);
        block(m, axle + V::new(0.206, 0.084, 0.), 0.076, 0.029, 0.033, OAK);
    } else {
        let tint = if level > 1 { COPPER } else { SLATE };
        for row in 0..3 {
            for col in 0..(3 - row) {
                let at = q + V::new(
                    (col as f32 - 1. + row as f32 * 0.5) * 0.126,
                    row as f32 * 0.063,
                    0.,
                );
                block(m, at, 0.119, 0.063, 0.226, tint);
                block(m, at + V::Y * 0.063, 0.062, 0.005, 0.044, BRASS);
            }
        }
    }
}

#[test]
fn production_bays_stay_inside_front_strip() {
    for level in 0..4 {
        for x in [-1., 1.] {
            let p = V::X * x;
            let mut m = Mesh::default();
            brewhouse(&mut m, p, level);
            metalwork(&mut m, p, level, true);
            assert!(m.0.iter().all(|v| (v[0] - x).abs() < 0.31
                && v[2].abs() < 0.24
                && v[1] >= 0.
                && v[1] < RISE));
        }
    }
}
