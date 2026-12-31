//! Street-facing shop houses and workshops, in local plot coordinates.
use super::*;
use enterprises::Premises;

pub(super) fn draw(m: &mut Mesh, p: V, k: Use, (w, d): (f32, f32), s: Premises) {
    let shop = k == Commerce;
    let worn = s.wear >= 2 || s.closed;
    let trim = if worn {
        [0.24, 0.19, 0.13]
    } else if s.cooperative {
        [0.16, 0.42, 0.11]
    } else if shop {
        [0.015, 0.34, 0.32]
    } else {
        BRICK
    };
    let plaster = if worn {
        [0.42, 0.32, 0.21]
    } else if shop {
        PLASTER
    } else {
        [0.58, 0.38, 0.23]
    };
    let gold = [0.99, 0.63, 0.09];
    let glass = if worn {
        [0.075, 0.06, 0.05]
    } else {
        [0.17, 0.29, 0.31]
    };
    let span = (w - 0.24).min(0.8 + 0.42 * f32::from(s.grade));
    let h = 1.05 + 0.54 * f32::from(s.grade);
    let depth = (d * 2. - 0.86).min(2.35);
    let face = p + V::Z * 0.35;
    let center = face - V::Z * (depth * 0.5);
    rect(
        m,
        p + V::Z * (1. - d),
        2. * w - 0.04,
        2. * d - 0.04,
        [17., if worn { 0.53 } else { 0.95 }, 0.],
    );
    block(m, center, span * 2., h, depth, plaster);
    block(m, center, span * 2. + 0.06, 0.17, depth + 0.04, ROCK);
    roof(
        m,
        center + V::Y * h,
        span * 2. + 0.2,
        depth + 0.18,
        0.49,
        if worn {
            ROCK
        } else if shop {
            BRICK
        } else {
            SLATE
        },
    );
    for level in 0..=s.grade {
        let y = 0.95 + f32::from(level) * 0.54;
        block(m, face + V::new(0., y, 0.03), span * 2., 0.07, 0.08, WOOD);
        for side in [-1., 1.] {
            let window = face + V::new(side * span * 0.62, y - 0.44, 0.035);
            block(m, window, 0.49 * span, 0.34, 0.05, glass);
            block(m, window + V::Z * 0.035, 0.035, 0.34, 0.035, WOOD);
            block(
                m,
                window + V::new(0., 0.15, 0.041),
                span * 0.52,
                0.035,
                0.04,
                WOOD,
            );
            if worn {
                for j in 0..=u8::from(s.closed) {
                    block(
                        m,
                        window + V::new(0., 0.05 + 0.15 * f32::from(j), 0.08),
                        span * 0.62,
                        0.104,
                        0.05,
                        WOOD,
                    );
                }
            }
        }
    }
    for x in [-span, span, -0.24, 0.24] {
        block(m, face + V::new(x, 0., 0.04), 0.068, h, 0.08, WOOD);
    }
    block(m, face + V::Z * 0.06, 0.42, 0.8, 0.07, WOOD);
    // Keep the mill stacks and side framing on a shuttered property.
    for side in [-1., 1.] {
        let wall = center + V::X * side * span;
        for z in [-0.47, 0., 0.47] {
            block(m, wall + V::Z * z * depth, 0.055, h, 0.07, WOOD);
        }
        for level in 0..=s.grade {
            block(
                m,
                wall + V::Y * (0.95 + f32::from(level) * 0.54),
                0.06,
                0.07,
                depth,
                WOOD,
            );
        }
    }
    if !shop {
        for i in 0..=s.grade.min(1) {
            let stack = center + V::new(if i == 0 { -0.52 } else { 0.52 }, h, -0.24);
            block(m, stack, 0.25, 0.87, 0.28, BRICK);
            block(m, stack + V::Y * 0.8, 0.32, 0.12, 0.34, ROCK);
        }
    }
    if s.closed {
        for i in 0..4 {
            block(
                m,
                face + V::new(0., 0.1 + i as f32 * 0.18, 0.12),
                0.65,
                0.105,
                0.048,
                ROCK,
            );
        }
        return;
    }
    if shop {
        for j in 0..9 {
            let x = (j as f32 - 4.) * span * 2. / 9.;
            let cloth = if j % 2 == 0 || worn { trim } else { PLASTER };
            let a = face + V::new(x, 0.87, 0.11);
            let b = a + V::new(0., -0.16, 0.42);
            let r = V::X * span / 9.;
            quad(m, [a - r, b - r, b + r, a + r], cloth);
            block(m, b - V::Y * 0.1, span * 2. / 9., 0.11, 0.045, cloth);
        }
        for side in [-1., 1.] {
            let counter = face + V::new(side * span * 0.63, 0., 0.41);
            block(m, counter, span * 0.64, 0.27, 0.31, WOOD);
            for i in -1..=1 {
                block(
                    m,
                    counter + V::new(i as f32 * 0.13, 0.27, 0.),
                    0.12,
                    0.11,
                    0.17,
                    if side > 0. { gold } else { BRICK },
                );
            }
        }
    } else {
        for i in 0..4 {
            block(
                m,
                face + V::new(-0.49, i as f32 * 0.09, 0.39),
                0.51,
                0.08,
                0.27,
                WOOD,
            );
        }
    }
    if s.district || s.cooperative {
        let mast = face + V::new(span, 0., 0.52);
        block(m, mast, 0.055, 1.6, 0.055, WOOD);
        block(m, mast + V::new(-0.14, 1.08, 0.), 0.27, 0.46, 0.04, trim);
        block(m, mast + V::new(-0.14, 1.19, 0.03), 0.13, 0.14, 0.025, gold);
        block(m, mast + V::Y * 1.6, 0.095, 0.095, 0.095, gold);
    }
}

#[test]
fn premises_obey_plot_boundaries() {
    for k in [Commerce, Industry] {
        for (w, d) in [(1., 1.), (1., 2.), (2., 3.)] {
            for grade in 0..=2 {
                for closed in [true, false] {
                    let mut m = Mesh::default();
                    draw(
                        &mut m,
                        V::ZERO,
                        k,
                        (w, d),
                        Premises {
                            grade,
                            closed,
                            district: true,
                            ..Default::default()
                        },
                    );
                    assert!(m.0.iter().all(|v| v[0].abs() <= w
                        && v[2] <= 1.
                        && v[2] >= 1. - 2. * d
                        && v.iter().all(|n| n.is_finite())));
                }
            }
        }
    }
}

/// Auxiliary buildings sit behind the original frontage. Leave the gate clear.
pub(super) fn extension(
    m: &mut Mesh,
    p: V,
    k: Use,
    (w, d): (f32, f32),
    style: u8,
    (grade, building, worn): (u8, bool, bool),
) {
    let trim = match (worn, style, k) {
        (true, _, _) => [0.28, 0.23, 0.18],
        (_, 1, _) => [0.53, 0.12, 0.08],
        (_, 2, _) => [0.04, 0.42, 0.22],
        (_, _, Commerce) => [0.035, 0.37, 0.42],
        (_, _, Industry) => SLATE,
        _ => BRICK,
    };
    let gold = [0.94, 0.56, 0.12];
    let post = p + V::new(0.14 - w, 0., 0.75);
    if building {
        for x in [0., 0.58, 1.16] {
            block(m, post + V::X * x, 0.064, 1.88, 0.064, WOOD);
        }
        for y in [0.37, 0.94, 1.51] {
            block(m, post + V::new(0.58, y, 0.), 1.29, 0.075, 0.24, WOOD);
        }
        block(m, post + V::new(0.27, 1.27, 0.13), 0.45, 0.32, 0.04, gold);
    } else {
        let h = 1.04 + 0.18 * f32::from(grade);
        block(m, post, 0.07, h, 0.07, WOOD);
        block(m, post + V::new(0.19, h - 0.53, 0.), 0.4, 0.47, 0.06, trim);
        for j in 0..grade {
            block(
                m,
                post + V::new(0.064 + 0.052 * f32::from(j), h - 0.41, 0.037),
                0.032,
                0.18,
                0.02,
                if worn { WOOD } else { gold },
            );
        }
    }
    if grade < 3 || d < 3. || w < 2. {
        return;
    }
    let wall = if worn || style == 1 { ROCK } else { PLASTER };
    let bays = if grade >= 6 {
        3
    } else if grade >= 4 {
        2
    } else {
        1
    };
    for n in 0..bays {
        let a = p + V::new(
            1. - w + 2. * n as f32 * (w - 1.) / (bays - 1).max(1) as f32,
            0.,
            2. - 2. * d,
        );
        if k == Farms && n % 2 == 0 {
            m.ring(a.to_array(), 0.57, 0.57, 1.76, 12, wall);
            for y in [0.44, 1.47] {
                m.ring((a + V::Y * y).to_array(), 0.59, 0.59, 0.08, 12, WOOD);
            }
            m.ring((a + V::Y * 1.76).to_array(), 0.72, 0.04, 0.57, 12, trim);
            continue;
        }
        let h = if k == Industry { 1.47 } else { 1.14 };
        block(m, a, 1.46, h, 1.27, wall);
        roof(m, a + V::Y * h, 1.74, 1.52, 0.48, trim);
        for x in [-0.65, 0., 0.65] {
            block(m, a + V::new(x, 0., 0.67), 0.08, h, 0.08, WOOD);
        }
        for x in [-0.32, 0.32] {
            block(
                m,
                a + V::new(x, 0., 0.65),
                0.51,
                0.83,
                0.05,
                if worn { WOOD } else { SLATE },
            );
        }
        if k == Industry {
            let flue = a + V::new(0.41, h, -0.27);
            block(m, flue, 0.33, 1.35, 0.33, BRICK);
            block(m, flue + V::Y * 1.28, 0.41, 0.16, 0.41, ROCK);
        } else if !worn {
            for i in -3..=3 {
                block(
                    m,
                    a + V::new(i as f32 * 0.21, 0.85, 0.78),
                    0.21,
                    0.11,
                    0.36,
                    if i % 2 == 0 { trim } else { gold },
                );
            }
        }
    }
}
#[test]
fn business_extension_mesh() {
    for kind in [Farms, Industry, Commerce] {
        for style in 0..3 {
            for grade in 0..=6 {
                let w = if grade < 3 { 1. } else { f32::from(grade) };
                for building in [true, false] {
                    let mut m = Mesh::default();
                    extension(
                        &mut m,
                        V::ZERO,
                        kind,
                        (w, w),
                        style,
                        (grade, building, false),
                    );
                    assert!(!m.0.is_empty());
                    assert!(m.0.iter().all(|v| v[0].abs() <= w
                        && v[2] <= 1.
                        && v[2] >= 1. - 2. * w
                        && v.iter().all(|n| n.is_finite())));
                }
            }
        }
    }
}
