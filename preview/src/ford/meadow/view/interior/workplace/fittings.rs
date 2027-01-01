//! Reusable stations sized to fit a 0.40 × 0.50 work area.
use super::*;

pub(super) const COPPER: Color = [0.75, 0.284, 0.09];
pub(super) const WATER: Color = [0.046, 0.396, 0.632];
pub(super) const IVORY: Color = [0.99, 0.932, 0.796];

pub(super) fn pot(m: &mut Mesh, p: V, color: Color, liquid: Color) {
    m.ring(p.to_array(), 0.083, 0.124, 0.13, 10, color);
    m.ring((p + V::Y * 0.13).to_array(), 0.124, 0.109, 0.025, 10, BRASS);
    m.ring(
        (p + V::Y * 0.155).to_array(),
        0.103,
        0.103,
        0.003,
        10,
        liquid,
    );
    for side in [-1., 1.] {
        block(
            m,
            p + V::new(side * 0.131, 0.106, 0.),
            0.052,
            0.024,
            0.066,
            INK,
        );
    }
}

pub(super) fn oven(m: &mut Mesh, p: V, lit: bool) {
    block(m, p, 0.385, 0.18, 0.36, ROCK);
    block(m, p + V::Y * 0.18, 0.375, 0.22, 0.33, BRICK);
    m.ring((p + V::Y * 0.4).to_array(), 0.18, 0.11, 0.11, 10, BRICK);
    block(m, p + V::new(0., 0.51, 0.), 0.15, 0.173, 0.14, ROCK);
    block(m, p + V::new(0., 0.18, 0.165), 0.253, 0.167, 0.018, INK);
    for i in -1..=1 {
        let q = p + V::new(i as f32 * 0.068, 0.18, 0.185);
        block(m, q, 0.049, 0.032, 0.09, WOOD);
        if lit {
            m.ring(
                (q + V::Y * 0.032).to_array(),
                0.03,
                0.,
                if i == 0 { 0.108 } else { 0.071 },
                6,
                GLOW,
            );
        }
    }
    for x in [-0.15, 0.15] {
        for y in [0.185, 0.274] {
            block(m, p + V::new(x, y, 0.164), 0.057, 0.08, 0.054, PLASTER);
        }
    }
    block(m, p + V::new(0., 0.357, 0.161), 0.362, 0.04, 0.059, PLASTER);
}

pub(super) fn barrel(m: &mut Mesh, p: V, wood: Color) {
    m.ring(p.to_array(), 0.106, 0.131, 0.155, 10, wood);
    m.ring((p + V::Y * 0.155).to_array(), 0.131, 0.106, 0.155, 10, wood);
    for y in [0.048, 0.236] {
        m.ring((p + V::Y * y).to_array(), 0.12, 0.12, 0.025, 10, INK);
    }
    m.ring((p + V::Y * 0.31).to_array(), 0.105, 0.095, 0.014, 10, BRASS);
}

pub(super) fn bench(m: &mut Mesh, p: V) -> V {
    table(m, p, 0.38, 0.395, 0.262);
    p + V::Y * 0.262
}

pub(super) fn hammer(m: &mut Mesh, p: V, metal: Color) {
    block(m, p, 0.043, 0.029, 0.239, OAK);
    block(m, p + V::Z * 0.081, 0.131, 0.056, 0.062, metal);
}

pub(super) fn anvil(m: &mut Mesh, p: V) {
    block(m, p, 0.226, 0.182, 0.212, WOOD);
    for (y, w, h) in [
        (0.182, 0.285, 0.035),
        (0.217, 0.129, 0.061),
        (0.278, 0.355, 0.054),
    ] {
        block(m, p + V::Y * y, w, h, 0.154, INK);
    }
    block(m, p + V::Y * 0.332, 0.355, 0.014, 0.154, SLATE);
}

pub(super) fn place(m: &mut Mesh, p: V, c: Color) {
    m.ring(p.to_array(), 0.074, 0.089, 0.014, 12, IVORY);
    m.ring((p + V::Y * 0.014).to_array(), 0.063, 0.037, 0.039, 8, c);
}

pub(super) fn seat(m: &mut Mesh, p: V, c: Color) {
    table(m, p, 0.192, 0.17, 0.144);
    block(m, p + V::Y * 0.144, 0.182, 0.018, 0.168, c);
    block(m, p + V::Z * 0.076, 0.196, 0.314, 0.034, OAK);
}

pub(super) fn desk(m: &mut Mesh, p: V, c: Color) {
    table(m, p - V::Z * 0.096, 0.37, 0.22, 0.253);
    book(m, p + V::new(-0.038, 0.253, -0.091));
    bottle(m, p + V::new(0.124, 0.253, -0.122), INK);
    seat(m, p + V::Z * 0.134, c);
}

pub(super) fn produce(m: &mut Mesh, p: V, colors: [Color; 2]) {
    block(m, p, 0.342, 0.062, 0.22, WOOD);
    for row in [-1., 1.] {
        block(
            m,
            p + V::new(0., 0.056, row * 0.106),
            0.346,
            0.041,
            0.023,
            OAK,
        );
        for i in -1..=1 {
            let q = p + V::new(i as f32 * 0.104, 0.063, row * 0.049);
            m.ring(
                q.to_array(),
                0.045,
                0.031,
                0.062,
                6,
                colors[usize::from(row > 0.)],
            );
            block(m, q + V::Y * 0.061, 0.017, 0.021, 0.018, JADE);
        }
    }
}

pub(super) fn gem(m: &mut Mesh, p: V, c: Color) {
    m.ring(p.to_array(), 0.011, 0.055, 0.071, 5, c);
    m.ring(
        (p + V::Y * 0.071).to_array(),
        0.055,
        0.023,
        0.027,
        5,
        c.map(|x| x * 1.38),
    );
}
