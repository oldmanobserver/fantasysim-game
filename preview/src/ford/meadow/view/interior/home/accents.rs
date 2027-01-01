//! Domestic details are fixed to existing furniture or the visible wall.
//! Nothing hangs in a doorway or takes space from the walking lanes.
use super::*;

pub(super) fn bookcase(m: &mut Mesh, at: V, seed: u32) {
    // Firewood below, family books and a stoneware bottle above.
    block(m, at, 0.137, 0.022, 0.329, WOOD);
    for z in [-0.151, 0.151] {
        block(m, at + V::Z * z, 0.14, 0.418, 0.024, WOOD);
    }
    for (y, z) in [
        (0.062, -0.087),
        (0.062, 0.),
        (0.062, 0.087),
        (0.127, -0.043),
        (0.127, 0.043),
    ] {
        let log = at + V::new(0., y, z);
        crate::actors::rod(
            m,
            log - V::X * 0.068,
            log + V::X * 0.062,
            0.039,
            0.039,
            WOOD,
        );
        crate::actors::rod(
            m,
            log + V::X * 0.061,
            log + V::X * 0.066,
            0.034,
            0.034,
            [0.69, 0.417, 0.184],
        );
    }
    for y in [0.181, 0.378] {
        block(m, at + V::Y * y, 0.158, 0.024, 0.336, OAK);
    }
    for (i, c) in [JADE, BRICK, SLATE, LINEN, BRASS].into_iter().enumerate() {
        let spine = at + V::new(0.012, 0.206, i as f32 * 0.053 - 0.106);
        block(
            m,
            spine,
            0.099,
            0.095 + noise(seed + i as u32) * 0.064,
            0.046,
            c,
        );
        block(
            m,
            spine + V::new(0.051, 0.032, 0.),
            0.004,
            0.009,
            0.041,
            BRASS,
        );
    }
    bottle(m, at + V::new(0., 0.402, -0.092), JADE);
    block(m, at + V::new(0., 0.402, 0.043), 0.118, 0.024, 0.136, BRICK);
}

fn sill(m: &mut Mesh, p: V, axis: V, flower: Color) {
    let center = p + V::Y * 0.327;
    block(m, center - V::Y * 0.024, 0.137, 0.024, 0.164, OAK);
    m.ring(center.to_array(), 0.033, 0.051, 0.073, 8, BRICK);
    m.ring(
        (center + V::Y * 0.06).to_array(),
        0.056,
        0.056,
        0.017,
        8,
        [0.61, 0.253, 0.071],
    );
    let stem = center + V::Y * 0.072;
    for i in [-1., 0., 1.] {
        let tip = stem + V::Y * if i == 0. { 0.113 } else { 0.067 } + axis * i * 0.042;
        crate::actors::rod(m, stem, tip, 0.011, 0.005, [0.12, 0.314, 0.041]);
        m.ring(tip.to_array(), 0.027, 0.018, 0.039, 6, flower);
    }
}

pub(super) fn accents(m: &mut Mesh, s: &Plan, view: V, dye: Color) {
    let (w, d) = (s.half.x, s.half.z);
    if d <= 1. {
        return;
    }
    if view.x <= 0.1 {
        sill(
            m,
            V::new(w - 0.071, 0., 0.46 * d + 0.074),
            V::Z,
            [0.922, 0.152, 0.053],
        );
    }
    if view.z >= -0.1
        && !s
            .beds
            .iter()
            .enumerate()
            .any(|(i, p)| p.y > 0.3 && (i < s.address.occupants || s.address.lodging))
    {
        // Small framed landscape on the solid pier between the two windows.
        let p = V::new(if w > 1. { 0.364 } else { 0. }, 0.424, -d + 0.07);
        block(m, p, 0.288, 0.207, 0.021, WOOD);
        block(m, p + V::new(0., 0.017, 0.012), 0.254, 0.172, 0.012, BRASS);
        block(
            m,
            p + V::new(0., 0.028, 0.021),
            0.233,
            0.152,
            0.01,
            [0.20, 0.429, 0.604],
        );
        block(m, p + V::new(0., 0.028, 0.029), 0.233, 0.059, 0.01, JADE);
        block(
            m,
            p + V::new(0.062, 0.129, 0.032),
            0.036,
            0.036,
            0.008,
            LINEN,
        );
        for x in [-0.07, -0.021] {
            let base = p + V::new(x, 0.069, 0.041);
            m.tri(
                (base - V::X * 0.042).to_array(),
                (base + V::X * 0.042).to_array(),
                (base + V::Y * 0.078).to_array(),
                [0.035, 0.149, 0.079],
            );
        }
    }
    // A short geometric border and repeated lozenges woven into the runner.
    let n = if d > 1.4 { 5 } else { 4 };
    for i in 0..n {
        let p = V::new(0., 0.008, d - 0.243 - i as f32 * 0.264);
        for (offset, c) in [(0.096, BRASS), (0.073, dye), (0.036, LINEN)] {
            quad(
                m,
                [
                    p - V::X * offset,
                    p + V::Z * offset,
                    p + V::X * offset,
                    p - V::Z * offset,
                ]
                .map(|v| v - V::Y * (offset * 0.021)),
                c,
            );
        }
    }
    if w < 1. {
        // An open book left on the storage chest.
        let p = V::new(w - 0.267, 0.218, -d + 1.388);
        book(m, p);
    }
}

pub(super) fn bedding(m: &mut Mesh, p: V, slot: usize, dye: Color) {
    if p.y < 0.2 {
        let drawer = p + V::new(0., 0.013, 0.207);
        block(m, drawer, 0.247, 0.081, 0.29, WOOD);
        block(
            m,
            drawer + V::new(0., 0.033, 0.147),
            0.058,
            0.025,
            0.015,
            BRASS,
        );
    }
    let fold = p + V::new(0., 0.226, 0.108 + 0.066 * (slot % 2) as f32);
    block(m, fold, 0.362, 0.018, 0.073, dye.map(|c| c * 0.74 + 0.149));
    for x in [-0.117, 0., 0.117] {
        block(m, fold + V::new(x, 0.018, 0.), 0.029, 0.003, 0.031, LINEN);
    }
}

// Two existing use positions share one frame, quilt and headboard. Keep the
// mattress height and pillow positions identical to the individual berths.
pub(super) fn double_bed(m: &mut Mesh, s: &Plan, cloth: Color) {
    let p = (s.beds[1] + s.beds[3]) * 0.5 - V::new(0., 0.255, 0.293);
    table(m, p, 0.787, 0.724, 0.132);
    block(m, p + V::new(0., 0.092, -0.36), 0.808, 0.242, 0.037, WOOD);
    block(m, p + V::new(0., 0.328, -0.36), 0.811, 0.032, 0.042, OAK);
    block(m, p + V::Y * 0.132, 0.781, 0.065, 0.696, LINEN);
    for sign in [-1., 1.] {
        let x = sign * 0.2095;
        block(
            m,
            p + V::new(x, 0.195, -0.236),
            0.286,
            0.052,
            0.137,
            [1., 0.912, 0.783],
        );
        let base = p + V::new(x, 0.012, 0.181);
        block(m, base, 0.279, 0.079, 0.331, WOOD);
        block(
            m,
            base + V::new(0., 0.027, 0.172),
            0.062,
            0.024,
            0.014,
            BRASS,
        );
    }
    block(m, p + V::new(0., 0.168, 0.103), 0.782, 0.057, 0.489, cloth);
    for z in [0.26, 0.302] {
        block(m, p + V::new(0., 0.224, z), 0.781, 0.005, 0.018, LINEN);
    }
    block(
        m,
        p + V::new(0., 0.226, -0.083),
        0.779,
        0.022,
        0.086,
        cloth.map(|u| u * 0.64 + 0.184),
    );
    for offset in -2..=2 {
        let at = p + V::new(offset as f32 * 0.147, 0.226, 0.104);
        let x = V::X * 0.059;
        let z = V::Z * 0.071;
        quad(m, [at - x, at + z, at + x, at - z], BRASS);
        let inset = at + V::Y * 0.002;
        quad(
            m,
            [
                inset - x * 0.68,
                inset + z * 0.68,
                inset + x * 0.68,
                inset - z * 0.68,
            ],
            cloth,
        );
    }
}

pub(super) fn kitchen(m: &mut Mesh, s: &Plan, view: V) {
    let (w, d) = (s.half.x, s.half.z);
    if w <= 1. || d <= 1. {
        return;
    }
    // The hotplate sits alongside stacked fuel. An open pot sits above coals.
    let pot = V::new(s.hearth.x, 0.359, d - 0.192);
    m.ring(
        pot.to_array(),
        0.069,
        0.068,
        0.006,
        10,
        [0.812, 0.19, 0.026],
    );
    for sign in [-1., 1.] {
        let p = pot + V::X * sign * 0.051;
        block(m, p + V::Y * 0.006, 0.027, 0.011, 0.029, BRASS);
    }
    if view.x > -0.1 {
        // Brass rail, two pans and a copper ladle in the pier between windows.
        let p = V::new(-w + 0.097, 0.661, 0.157);
        block(m, p, 0.037, 0.031, 0.348, WOOD);
        for i in 0..2 {
            let center = p + V::new(0.014, -0.143 + 0.036 * i as f32, -0.095 + i as f32 * 0.139);
            block(m, center, 0.021, 0.15 - 0.036 * i as f32, 0.019, BRASS);
            let r = 0.071 - i as f32 * 0.018;
            crate::actors::rod(
                m,
                center - V::X * 0.011,
                center + V::X * 0.016,
                r,
                r,
                [0.614, 0.183, 0.065],
            );
            crate::actors::rod(
                m,
                center + V::X * 0.014,
                center + V::X * 0.019,
                r * 0.73,
                r * 0.73,
                BRASS,
            );
        }
        let spoon = p + V::new(0.019, -0.135, 0.144);
        block(m, spoon, 0.014, 0.153, 0.013, OAK);
        crate::actors::rod(
            m,
            spoon - V::X * 0.016,
            spoon + V::X * 0.019,
            0.033,
            0.02,
            BRASS,
        );
    }
    // A low wool mat, clear of the working aisle and the central runner.
    let mat = V::new(-w + 0.529, 0.002, d - 0.531);
    rect(m, mat, 0.839, 0.31, [0.423, 0.141, 0.067]);
    for sign in [-1., 1.] {
        rect(
            m,
            mat + V::new(sign * 0.373, 0.001, 0.),
            0.022,
            0.289,
            LINEN,
        );
    }
}
