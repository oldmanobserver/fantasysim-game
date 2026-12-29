//! Signature sites occupy one three-tile square, facing the service road.
use super::*;
use crate::actors::rod;
use landmarks::{dome, flag, halo};
use std::f32::consts::TAU;
const IRON: Color = [0.109, 0.13, 0.18];
const LIGHT: Color = [19., 1., 0.];
const BLUE: Color = [0.043, 0.14, 0.312];
const JADE: Color = [0.031, 0.342, 0.164];
const ICE: Color = [0.25, 0.919, 0.972];

fn radial(i: u32, n: u32) -> V {
    let (x, z) = (TAU * i as f32 / n as f32).sin_cos();
    V::new(x, 0., z)
}
fn wheel(m: &mut Mesh, c: V, r: f32, n: u32) {
    halo(m, c, r, V::X, GILT);
    for i in 0..n {
        let q = radial(i, n);
        let end = c + V::new(q.x, q.z, 0.) * r;
        rod(m, c, end, 0.046, 0.039, ASH);
        block(m, end - V::Y * 0.069, 0.138, 0.138, 0.161, GILT);
    }
    block(m, c - V::Y * 0.129, 0.258, 0.258, 0.255, GILT);
}
fn citizens(m: &mut Mesh, k: Kind, p: V) {
    match k {
        Exchange => {
            // An open loggia with a glass trading dome.
            for s in [-1., 1.] {
                hall(m, p + V::X * s * 1.76, 1.17, 3.63, 1.91, IVORY, OXIDE);
                for j in -2..3 {
                    let q = p + V::new(s * 1.024, 0., j as f32 * 0.84);
                    m.ring(q.to_array(), 0.12, 0.094, 2.14, 8, IVORY);
                    block(m, q + V::Y * 1.96, 0.32, 0.18, 0.31, GILT);
                }
            }
            block(m, p + V::Y * 2.14, 2.48, 0.23, 3.82, ASH);
            dome(m, p + V::Y * 2.37, 1.11, TURQUOISE);
        }
        Mint => {
            hall(m, p, 3.82, 2.83, 1.54, IVORY, BLUE);
            let t = p + V::Z * 1.48;
            for x in [-1.33, -0.75, 0.75, 1.33] {
                m.ring((t + V::X * x).to_array(), 0.177, 0.138, 1.71, 8, IVORY);
            }
            block(m, t + V::Y * 1.7, 3.38, 0.23, 0.754, GILT);
            for i in 0..6 {
                m.ring(
                    (p + V::Y * (2.08 + i as f32 * 0.193)).to_array(),
                    0.76,
                    0.76,
                    0.176,
                    12,
                    GILT,
                );
            }
            wheel(m, t + V::Y * 2.53, 0.496, 6);
        }
        Engineering => {
            hall(m, p - V::X * 0.63, 2.762, 3.42, 1.84, BRICK, SLATE);
            spire(m, p + V::X * 1.404, 3.98, 0.722, BLUE);
            let q = p + V::Z * 1.836;
            wheel(m, q + V::new(-1.064, 1.411, 0.), 0.807, 12);
            wheel(m, q + V::new(0.226, 1.08, 0.), 0.48, 8);
            flag(m, p + V::new(-0.68, 2.845, 0.), OXIDE);
        }
        Merchants => {
            hall(m, p - V::Z * 0.854, 4.37, 2.31, 1.51, PLASTER, OXIDE);
            for (i, c) in [TURQUOISE, OXIDE, BLUE].into_iter().enumerate() {
                let q = p + V::new((i as f32 - 1.) * 1.645, 0., 1.511);
                block(m, q, 1.37, 0.512, 0.682, WOOD);
                for s in [-1., 1.] {
                    block(m, q + V::X * s * 0.579, 0.078, 1.231, 0.073, WOOD);
                }
                for j in -3..=3 {
                    block(
                        m,
                        q + V::new(j as f32 * 0.202, 1.22, 0.),
                        0.202,
                        0.11,
                        1.477,
                        if j % 2 == 0 { IVORY } else { c },
                    );
                }
            }
        }
        Cathedral => {
            hall(m, p, 2.14, 4.11, 2.58, IVORY, BLUE);
            for s in [-1., 1.] {
                spire(m, p + V::new(s * 1.636, 0., 1.125), 3.84, 0.721, BLUE);
                hall(
                    m,
                    p + V::new(s * 1.388, 0., -0.646),
                    1.379,
                    1.806,
                    1.66,
                    IVORY,
                    BLUE,
                );
            }
            wheel(m, p + V::new(0., 2.06, 2.13), 0.5, 10);
            spire(m, p - V::Z * 1.315, 4.59, 0.649, GILT);
        }
        _ => unreachable!(),
    }
}

fn stonework(m: &mut Mesh, k: Kind, p: V) {
    let steps = p + V::Z * 1.456;
    for i in 0..4 {
        block(
            m,
            steps + V::Z * i as f32 * 0.263,
            1.77,
            0.32 - i as f32 * 0.073,
            0.265,
            ROCK,
        );
    }
    block(m, p - V::Z * 0.411, 4.733, 0.326, 3.606, IRON);
    let p = p + V::Y * 0.32;
    let span = if k == Ancestors { 1.307 } else { 1.917 };
    for side in [-1., 1.] {
        public_sites::stele(
            m,
            p + V::new(side * span, 0., 1.122),
            if k == Runes { 2.8 } else { 1.967 },
        );
    }
    match k {
        GreatForge => {
            for x in [-1.51, 0., 1.51] {
                let a = p + V::new(x, 0., -0.752);
                let h = if x == 0. { 3.823 } else { 2.926 };
                m.ring(a.to_array(), 0.836, 0.364, h, 8, IRON);
                for y in [0.42, 1.036, h - 0.192] {
                    let r = 0.921 - 0.451 * y / h;
                    m.ring((a + V::Y * y).to_array(), r, r, 0.148, 8, GILT);
                }
                m.ring((a + V::Y * h).to_array(), 0.381, 0., 0.423, 7, LIGHT);
                block(m, a + V::Z * 0.799, 0.614, 0.614, 0.24, LIGHT);
            }
            block(m, p + V::Z * 0.876, 1.189, 0.382, 0.79, ASH);
            block(m, p + V::new(0., 0.376, 0.876), 1.337, 0.091, 0.864, IRON);
        }
        Runes => {
            hall(m, p - V::Z * 0.634, 3.312, 2.524, 1.62, ROCK, BLUE);
            for i in 0..5 {
                let q = p + V::new((i as f32 - 2.) * 0.473, 1.913, -0.737);
                let h = 2.15 - (i as f32 - 2.).abs() * 0.491;
                m.ring(q.to_array(), 0.188, 0.27, h, 5, ICE);
                m.ring((q + V::Y * h).to_array(), 0.27, 0., 0.637, 5, TURQUOISE);
            }
            halo(m, p + V::new(0., 3.922, -0.36), 1.05, V::X, GILT);
        }
        Vault => {
            for i in 0..4 {
                let w = 4.34 - i as f32 * 0.716;
                let q = p + V::new(0., i as f32 * 0.741, -0.517);
                block(m, q, w, 0.744, w * 0.691, IRON);
                block(
                    m,
                    q + V::Y * 0.591,
                    w + 0.068,
                    0.15,
                    w * 0.691 + 0.046,
                    GILT,
                );
            }
            block(m, p + V::Z * 0.981, 1.906, 1.914, 0.402, ROCK);
            wheel(m, p + V::new(0., 0.932, 1.233), 0.757, 8);
        }
        Masons => {
            hall(m, p - V::X * 0.823, 2.492, 2.275, 1.354, ASH, SLATE);
            let q = p + V::X * 1.069;
            block(m, q, 0.289, 3.821, 0.289, WOOD);
            block(m, q + V::Y * 3.52, 2.681, 0.171, 0.189, WOOD);
            rod(
                m,
                q + V::Y * 2.41,
                q + V::new(-1.1, 3.521, 0.),
                0.088,
                0.081,
                WOOD,
            );
            let hook = q + V::new(-1.2, 2.702, 0.);
            block(m, hook, 0.04, 0.824, 0.04, GILT);
            block(m, hook - V::Y * 0.463, 0.788, 0.464, 0.628, ROCK);
            for i in 0..3 {
                block(
                    m,
                    q - V::Z * 1.067 + V::Y * i as f32 * 0.368,
                    1.385,
                    0.358,
                    0.663,
                    ROCK,
                );
            }
        }
        Ancestors => {
            hall(m, p - V::Z * 0.851, 3.713, 2.31, 2.408, IRON, SLATE);
            for s in [-1., 1.] {
                let q = p + V::X * s * 2.046;
                m.ring(q.to_array(), 0.621, 0.488, 2.839, 6, ROCK);
                block(m, q + V::Y * 2.832, 0.771, 0.773, 0.772, ASH);
                block(m, q + V::new(0., 3.221, 0.393), 0.694, 0.075, 0.09, LIGHT);
                m.ring((q + V::Y * 3.498).to_array(), 0.678, 0., 0.843, 6, GILT);
            }
            delve::arch(m, p + V::Z * 0.42, 0.614, true);
        }
        _ => unreachable!(),
    }
}

fn woodland(m: &mut Mesh, k: Kind, p: V) {
    m.ring(p.to_array(), 2.633, 2.61, 0.078, 16, [0.103, 0.297, 0.079]);
    let p = p + V::Y * 0.078;
    for i in 1..15 {
        canopy::flowers(m, p + radial(i, 16) * 2.257, 113 + i);
    }
    match k {
        SacredGrove => {
            for i in 1..6 {
                let q = p + radial(i, 6) * 1.716;
                public_sites::arbor(m, q, 2.716 + noise(i) * 0.993, 617 + i);
            }
            dome(m, p, 0.964, JADE);
            halo(m, p + V::Y * 1.846, 0.981, V::X, GILT);
        }
        Moonwell => {
            for (r, y, h, tint) in [
                (2., 0., 0.21, IVORY),
                (1.821, 0.207, 0.12, GILT),
                (1.69, 0.323, 0.063, TURQUOISE),
                (0.662, 0.376, 0.279, IVORY),
            ] {
                m.ring((p + V::Y * y).to_array(), r, r, h, 16, tint);
            }
            let c = p + V::Y * 2.54;
            for i in 0..9 {
                let q = |n: f32| {
                    let (x, y) = (n * TAU / 12. - 0.743).sin_cos();
                    c - V::new(x, y, 0.) * 1.411
                };
                let r = |n: f32| 0.041 + 0.281 * (n * std::f32::consts::PI / 9.).sin();
                rod(
                    m,
                    q(i as f32),
                    q(i as f32 + 1.),
                    r(i as f32),
                    r(i as f32 + 1.),
                    IVORY,
                );
            }
            m.ring((p + V::Y * 0.648).to_array(), 0.25, 0.156, 0.746, 8, ICE);
            dome(m, c, 0.43, ICE);
            m.ring((c - V::Y * 0.442).to_array(), 0., 0.431, 0.445, 10, ICE);
        }
        Archive => {
            hall(m, p, 2.452, 2.57, 1.834, IVORY, TURQUOISE);
            for side in [-1., 1.] {
                spire(m, p + V::new(side * 1.552, 0., -0.912), 2.976, 0.888, JADE);
                public_sites::arbor(
                    m,
                    p + V::new(side * 1.898, 0., 0.987),
                    2.597,
                    if side > 0. { 168 } else { 465 },
                );
            }
            dome(m, p + V::Y * 2.47, 0.963, TURQUOISE);
            flag(m, p + V::Y * 3.391, JADE);
        }
        Druids => {
            for i in 1..10 {
                let q = p + radial(i, 10) * 1.979;
                let h = 1.313 + noise(i + 472) * 1.217;
                m.ring(q.to_array(), 0.389, 0.275, h, 5, ROCK);
                m.ring((q + V::Y * h).to_array(), 0.279, 0.094, 0.346, 5, IVORY);
                m.ring(
                    (q + V::Y * (h - 0.288)).to_array(),
                    0.327,
                    0.32,
                    0.105,
                    5,
                    GILT,
                );
            }
            m.ring(p.to_array(), 0.683, 0.941, 0.721, 9, ASH);
            for i in 0..5 {
                m.ring(
                    (p + V::Y * 0.709 + radial(i, 5) * 0.32).to_array(),
                    0.274,
                    0.,
                    0.619 + noise(i) * 0.461,
                    6,
                    LIGHT,
                );
            }
        }
        LifeTree => {
            canopy::limb(
                m,
                &[
                    (p, 1.171),
                    (p + V::Y * 1.67, 0.698),
                    (p + V::Y * 3.31, 0.481),
                    (p + V::Y * 5.289, 0.203),
                ],
                12,
                422,
            );
            for i in 0..12 {
                let dir = radial(i, 12);
                let root = p + dir * 2.116;
                rod(m, root, p + V::Y * 1.294, 0.081, 0.448, WOOD);
                let h = 3.961 + (i % 3) as f32 * 0.548;
                let q = p + dir * (1.901 - (i % 3) as f32 * 0.377) + V::Y * h;
                rod(m, p + V::Y * 2.667, q, 0.348, 0.128, WOOD);
                canopy::leaves(m, q, 0.809, 77 + i, if i % 2 == 0 { 2. } else { 1. });
                m.ring((q - V::Y * 0.861).to_array(), 0., 0.139, 0.494, 6, LIGHT);
            }
            canopy::leaves(m, p + V::Y * 5.54, 1.18, 77, 2.);
            halo(m, p + V::Y * 2.956, 1.907, V::X, GILT);
        }
        _ => unreachable!(),
    }
}

pub(super) fn draw(m: &mut Mesh, k: Kind, p: V) {
    match k.signature() {
        Some(1) => citizens(m, k, p),
        Some(2) => stonework(m, k, p),
        Some(3) => woodland(m, k, p),
        _ => unreachable!(),
    }
}
