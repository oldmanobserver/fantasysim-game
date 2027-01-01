//! Interior joinery varies by the residents of the home. Mixed families
//! alternate styles around the windows instead of replacing one with another.
use super::*;
use crate::actors::rod;

fn window(m: &mut Mesh, p: V, axis: V, kind: usize, cloth: Color) {
    let x = V::new(axis.z, 0., -axis.x);
    let beam = |m: &mut Mesh, a: V, b: V, r, c| rod(m, p + a, p + b, r, r, c);
    let point = |a: f32, b: f32| x * a + V::Y * b;
    match kind {
        0 => {
            // Timber braces under the lintel.
            for side in [-1., 1.] {
                beam(
                    m,
                    point(side * 0.288, -0.195),
                    point(side * 0.129, 0.199),
                    0.023,
                    WOOD,
                );
            }
            beam(m, point(-0.319, 0.207), point(0.319, 0.207), 0.029, OAK);
        }
        1 => {
            // Coursed stone piers, bronze lintel.
            for sign in [-1., 1.] {
                for i in 0..5 {
                    block(
                        m,
                        p + point(sign * 0.201, i as f32 * 0.086 - 0.207),
                        0.081,
                        0.081,
                        0.081,
                        if i % 2 == 0 { ROCK } else { SLATE },
                    );
                }
            }
            beam(m, point(-0.259, 0.224), point(0.259, 0.224), 0.033, BRASS);
        }
        2 => {
            // Branches meet above the window.
            for sign in [-1., 1.] {
                let a = point(sign * 0.202, -0.196);
                let b = point(sign * 0.145, 0.167);
                beam(m, a, b, 0.018, WOOD);
                beam(m, b, point(0., 0.239), 0.016, WOOD);
                for i in 0..4 {
                    let q = a.lerp(b, i as f32 * 0.26);
                    beam(m, q, q + point(sign * 0.084, 0.044), 0.024, JADE);
                }
            }
        }
        3 => {
            // Counterweighted brass sash.
            for side in [-1., 1.] {
                let a = point(side * 0.209, 0.195);
                let b = point(side * 0.209, -0.114);
                beam(m, a, b, 0.006, INK);
                beam(m, b, b + V::Y * 0.119, 0.022, BRASS);
                rod(m, p + a, p + a - axis * 0.037, 0.039, 0.039, BRASS);
            }
            beam(m, point(-0.201, 0.193), point(0.201, 0.193), 0.017, BRASS);
        }
        4 => {
            // Round timber surround with painted wedges.
            let edge = |i: usize| {
                let theta = i as f32 * std::f32::consts::TAU / 16.;
                point(theta.cos() * 0.211, theta.sin() * 0.211)
            };
            for i in 0..16 {
                beam(
                    m,
                    edge(i),
                    edge(i + 1),
                    0.031,
                    if i % 4 == 0 { cloth } else { OAK },
                );
            }
        }
        5 => {
            // Copper crown over a stepped stone jamb.
            for sign in [-1., 1.] {
                beam(
                    m,
                    point(sign * 0.198, -0.2),
                    point(sign * 0.198, 0.151),
                    0.03,
                    ROCK,
                );
                beam(
                    m,
                    point(sign * 0.225, 0.149),
                    point(0., 0.251),
                    0.035,
                    BRICK,
                );
                beam(
                    m,
                    point(sign * 0.154, 0.139),
                    point(0., 0.222),
                    0.014,
                    BRASS,
                );
            }
        }
        6 => {
            // Heavy crossed timbers with iron straps.
            for side in [-1., 1.] {
                beam(
                    m,
                    point(side * 0.245, -0.19),
                    point(side * 0.165, 0.223),
                    0.04,
                    WOOD,
                );
                for y in [-0.118, 0.095] {
                    beam(
                        m,
                        point(side * 0.139, y),
                        point(side * 0.278, y),
                        0.022,
                        INK,
                    );
                }
            }
            beam(m, point(-0.262, 0.192), point(0.262, 0.192), 0.037, WOOD);
        }
        _ => {
            // Slatted, hinged sun shades.
            for i in 0..5 {
                let q = point(0., i as f32 * 0.068 - 0.123);
                let color = if i % 2 == 0 { JADE } else { OAK };
                beam(m, q - x * 0.175, q + x * 0.175, 0.016, color);
            }
            for sign in [-1., 1.] {
                beam(
                    m,
                    point(sign * 0.177, -0.166),
                    point(sign * 0.177, 0.176),
                    0.018,
                    BRASS,
                );
            }
        }
    }
}

fn balcony(m: &mut Mesh, d: f32) {
    // The lip stays inside the existing setback (front wall at local lot z=0.22).
    let edge = V::Z * (d + 0.348);
    let p = V::Z * (d + 0.174) - V::Y * 0.046;
    rect(m, p, -0.844, 0.348, ROCK);
    block(m, p, 0.844, 0.046, 0.348, ROCK);
    for i in -4..=4 {
        let q = edge + V::X * (i as f32 * 0.099);
        block(m, q, 0.029, 0.231, 0.029, BRICK);
        m.ring((q + V::Y * 0.167).to_array(), 0.039, 0.014, 0.063, 6, BRASS);
    }
    block(m, edge + V::Y * 0.226, 0.838, 0.027, 0.042, BRASS);
    for side in [-1., 1.] {
        let q = edge + V::X * (side * 0.396) - V::Z * 0.171;
        block(m, q, 0.034, 0.225, 0.336, BRICK);
        block(m, q + V::Y * 0.225, 0.045, 0.027, 0.365, BRASS);
    }
}

fn loom(m: &mut Mesh, p: V, cloth: Color) {
    for sign in [-1., 1.] {
        let post = p + V::X * (sign * 0.209);
        block(m, post, 0.034, 0.552, 0.044, WOOD);
        block(m, post, 0.047, 0.039, 0.235, OAK);
    }
    for y in [0.122, 0.517] {
        block(m, p + V::Y * y, 0.433, 0.031, 0.037, OAK);
    }
    for i in -8..=8 {
        block(
            m,
            p + V::new(i as f32 * 0.021, 0.155, 0.),
            0.005,
            0.364,
            0.005,
            LINEN,
        );
    }
    for i in 0..10 {
        block(
            m,
            p + V::new(0., 0.152 + i as f32 * 0.022, -0.004),
            0.362,
            0.022,
            0.014,
            if i % 4 == 0 { BRASS } else { cloth },
        );
    }
}

pub(super) fn features(m: &mut Mesh, s: &Plan, level: usize, view: V, cloth: Color) {
    let (w, d) = (s.half.x, s.half.z);
    let mask = s.textile.roots;
    let mut roots = (0..8)
        .filter(|i| mask & (1 << i) != 0)
        .cycle()
        .skip(level - 1);
    for axis in [V::X, -V::X, V::Z, -V::Z] {
        for sign in [-1., 1.] {
            let kind = roots.next().unwrap_or(0);
            if axis.dot(view) > 0.1 {
                continue;
            }
            let (radius, offset) = if axis.x == 0. {
                (d, w * 0.63)
            } else {
                (w, d * 0.46)
            };
            let center = axis * (radius - 0.081)
                + V::Y * 0.487
                + V::new(axis.z, 0., -axis.x) * sign * offset;
            window(m, center, axis, kind, cloth);
        }
    }

    let p = V::Z * (d - 0.203);
    if mask & 32 != 0 {
        balcony(m, d);
    } else {
        match level {
            1 => {
                // Low toy chest at the nursery end of the landing.
                block(m, p, 0.462, 0.175, 0.211, WOOD);
                block(m, p + V::Y * 0.175, 0.478, 0.027, 0.229, OAK);
                for j in -2..=2 {
                    block(
                        m,
                        p + V::new(j as f32 * 0.074, 0.202, 0.),
                        0.071,
                        if j % 2 == 0 { 0.123 } else { 0.064 },
                        0.071,
                        if j % 2 == 0 { cloth } else { BRICK },
                    );
                }
            }
            2 => detail::fixture(m, &Fixture::Library, p, 0.5, 0.2, cloth),
            _ => loom(m, p, cloth),
        }
    }
    match level {
        1 => {
            let q = s.upstairs(0, "Playing").unwrap().0 - V::X * 0.254;
            for (i, color) in [JADE, BRICK, BRASS].into_iter().enumerate() {
                block(
                    m,
                    q + V::new(0., 0.009, (i as f32 - 1.) * 0.065),
                    0.059,
                    0.055,
                    0.058,
                    color,
                );
            }
            block(m, q + V::Y * 0.064, 0.05, 0.048, 0.051, SLATE);
        }
        2 => {
            // Reference folios and wall maps in the study.
            for sign in [-1., 1.] {
                if view.x * sign > 0. {
                    continue;
                }
                let at = V::X * (sign * (w - 0.084)) + V::Y * 0.329;
                block(m, at, 0.032, 0.361, 0.539, WOOD);
                let q = at - V::X * (0.019 * sign) + V::Y * 0.025;
                block(m, q, 0.011, 0.309, 0.492, LINEN);
                for j in -2..=2 {
                    let a = q + V::new(-0.008 * sign, 0.121 + 0.031 * j as f32, 0.079 * j as f32);
                    block(
                        m,
                        a,
                        0.009,
                        0.067,
                        0.097,
                        if j % 2 == 0 { JADE } else { SLATE },
                    );
                }
            }
        }
        _ => {
            // Attic workshop. Keep rafters clear of standing head height.
            for sign in [-1., 1.] {
                if view.x * sign > 0. {
                    continue;
                }
                for offset in [-0.82, 0., 0.82] {
                    let a = V::new(sign * (w - 0.078), 0.585, d * offset);
                    let b = a + V::new(-sign * 0.386, 0.176, 0.);
                    rod(m, a, b, 0.04, 0.04, WOOD);
                    block(m, a, 0.063, 0.197, 0.068, OAK);
                }
            }
            let q = s.upstairs(0, "Reading").unwrap().0 + V::new(-0.195, 0.258, 0.306);
            for i in 0..3 {
                let spool = q + V::Z * ((i as f32 - 1.) * 0.072);
                m.ring(
                    spool.to_array(),
                    0.029,
                    0.029,
                    0.089,
                    9,
                    [JADE, BRICK, LINEN][i],
                );
                m.ring(
                    (spool + V::Y * 0.089).to_array(),
                    0.034,
                    0.034,
                    0.013,
                    9,
                    OAK,
                );
            }
        }
    }
}
