use super::*;
const LEAF: Color = [0.095, 0.31, 0.055];
const STRAW: Color = [0.94, 0.57, 0.094];
fn fruit(m: &mut Mesh, p: V) {
    m.ring(p.to_array(), 0.07, 0.046, 0.72, 6, WOOD);
    m.ring((p + V::Y * 0.43).to_array(), 0.18, 0.41, 0.39, 7, LEAF);
    m.ring(
        (p + V::Y * 0.82).to_array(),
        0.41,
        0.11,
        0.48,
        7,
        [0.18, 0.41, 0.044],
    );
    for x in [-0.19, 0.12] {
        block(m, p + V::new(x, 0.79, 0.35), 0.086, 0.09, 0.09, BRICK)
    }
}
fn garden(m: &mut Mesh, p: V, w: f32, d: f32, gold: bool) {
    rect(m, p + V::Y * 0.014, w, d, [0.31, 0.15, 0.049]);
    let n = (w * 3.6).ceil() as usize;
    let step = w / n as f32;
    for i in 0..n {
        let a = p + V::X * ((i as f32 + 0.5) * step - w * 0.5);
        block(m, a, step * 0.69, 0.12, d * 0.96, LEAF);
        let c = if gold { STRAW } else { [0.4, 0.62, 0.078] };
        block(
            m,
            a + V::Y * 0.12,
            step * 0.55,
            if gold { 0.16 } else { 0.065 },
            d * 0.94,
            c,
        );
    }
}
fn house(m: &mut Mesh, p: V, k: Use, id: Id, scale: f32) {
    let start = m.0.len();
    cottage(m, p, k, id);
    for v in &mut m.0[start..] {
        v[0] = p.x + (v[0] - p.x) * scale;
        v[2] = p.z + (v[2] - p.z) * scale;
    }
}
fn barn(m: &mut Mesh, p: V) {
    block(m, p, 1.51, 1.03, 1.38, BRICK);
    roof(m, p + V::Y * 1.03, 1.78, 1.66, 0.59, SLATE);
    for s in [-1., 1.] {
        let q = p + V::Z * s * 0.7;
        block(m, q, 0.88, 0.84, 0.05, WOOD);
        for x in [-0.7, -0.42, 0., 0.42, 0.7] {
            block(m, q + V::X * x, 0.05, 1., 0.08, PLASTER)
        }
        block(m, q + V::Y * 0.84, 1.5, 0.069, 0.09, PLASTER);
        for i in 0..14 {
            let x = i as f32 * 0.055 - 0.36;
            block(
                m,
                q + V::new(x, 0.41 + x * s, 0.05),
                0.078,
                0.082,
                0.04,
                PLASTER,
            )
        }
    }
}
pub(super) fn draw(m: &mut Mesh, p: V, k: Use, id: Id, w: f32, d: f32) {
    let rear = 1. - 2. * d;
    let center = p + V::Z * (1. - d);
    let grass = if floor(id) == 1 {
        [0.36, 0.27, 0.23]
    } else if floor(id) == 2 {
        [0.44, 0.235, 0.086]
    } else if matches!(k, Industry | Commerce) {
        [0.54, 0.39, 0.19]
    } else {
        [0.245 + noise(id as u32) * 0.065, 0.48, 0.097]
    };
    rect(m, center, w * 2. - 0.03, d * 2. - 0.03, grass);
    let gate = if w >= 2. { -w + 1. } else { 0. };
    let path = p + V::new(gate, 0.013, 0.);
    rect(m, path, 0.4, 2., [0.72, 0.51, 0.26]);
    if w > 1. && k != Farms {
        rect(
            m,
            p + V::new(gate * 0.5, 0.015, 0.52),
            gate.abs() + 0.4,
            0.32,
            [0.72, 0.51, 0.26],
        );
    }
    let rail = if k == Farms || (k == Homes && id.is_multiple_of(3)) {
        WOOD
    } else {
        [0.135, 0.285, 0.043]
    };
    for s in [-1., 1.] {
        let edge = (w - 0.07) * s;
        let post = gate + s * 0.31;
        let side = center + V::X * edge;
        block(m, side, 0.07, 0.17, 2. * d - 0.13, rail);
        block(
            m,
            p + V::new((edge + post) * 0.5, 0., 0.91),
            (edge - post).abs(),
            0.16,
            0.095,
            rail,
        );
        for x in [post, edge] {
            block(m, p + V::new(x, 0., 0.91), 0.1, 0.26, 0.105, WOOD)
        }
        for i in 1..=(2. * d) as i32 {
            block(
                m,
                p + V::new(edge, 0., 0.95 - i as f32),
                0.09,
                0.245,
                0.09,
                WOOD,
            )
        }
    }
    block(m, p + V::Z * (rear + 0.07), w * 2. - 0.12, 0.16, 0.07, rail);
    if k == Farms && w > 1. {
        house(m, p + V::new(gate, 0., -0.22), Homes, id, 0.77);
        barn(m, p + V::new(w - 1.1, 0., -0.31));
        let silo = p + V::new(w - 1.73, 0., -1.59);
        m.ring(silo.to_array(), 0.346, 0.346, 1.4, 12, ROCK);
        m.ring(
            (silo + V::Y * 1.4).to_array(),
            0.397,
            0.012,
            0.47,
            12,
            BRICK,
        );
        for y in [0.25, 1.24] {
            m.ring((silo + V::Y * y).to_array(), 0.358, 0.358, 0.064, 12, WOOD)
        }
        rect(
            m,
            p + V::new(w - 1.1, 0.009, 0.38),
            1.52,
            1.2,
            [0.61, 0.41, 0.21],
        );
        for x in [0.42, 0.81] {
            block(m, p + V::new(w - x, 0., -1.66), 0.36, 0.39, 0.45, STRAW);
        }
        if w >= 3. {
            fruit(m, p + V::new(gate + 1.24, 0., 0.13));
            garden(m, p + V::new(0., 0., -1.48), w * 2. - 4.32, 1.1, false)
        }
        if w >= 4. {
            let well = p + V::new(0.56, 0., -0.21);
            m.ring(well.to_array(), 0.33, 0.33, 0.34, 10, ROCK);
            m.ring(
                (well + V::Y * 0.34).to_array(),
                0.245,
                0.245,
                0.01,
                10,
                SLATE,
            );
            for s in [-1., 1.] {
                block(m, well + V::X * s * 0.29, 0.061, 0.82, 0.07, WOOD)
            }
            roof(m, well + V::Y * 0.82, 0.9, 0.75, 0.27, BRICK);
        }
        let len = -rear - 2.32;
        garden(
            m,
            p + V::new(0., 0., rear + 0.21 + len * 0.5),
            2. * w - 0.45,
            len,
            id.is_multiple_of(2),
        );
        garden(m, p + V::new(gate, 0., -1.55), 1.53, 0.77, false);
        return;
    }
    let z = if k == Homes && d >= 2. {
        -0.43 - noise(id as u32 + 37) * 0.49
    } else if d >= 2. {
        -0.69
    } else {
        -0.14
    };
    let q = p + V::Z * z;
    match k {
        Commerce => {
            stall(m, q);
            if d > 1. && !id.is_multiple_of(4) {
                block(m, q - V::Z * 1.09, 1.42, 1.08, 0.83, PLASTER);
                roof(m, q + V::new(0., 1.08, -1.09), 1.66, 1.05, 0.48, SLATE);
            }
            if w > 1. {
                let sign = q + V::new(-1.26, 0., 0.74);
                block(m, sign, 0.065, 1.12, 0.065, WOOD);
                block(m, sign + V::Y * 0.81, 0.45, 0.25, 0.07, color(Commerce));
            }
            if w > 1. {
                fruit(m, q + V::X * 1.33)
            }
        }
        Clinic | School => {
            house(m, q - V::Z * 0.35, k, id, 1.28);
            for s in [-1., 1.] {
                fruit(m, q + V::new((w - 0.6) * s, 0., -1.55));
                if k == School {
                    for j in 0..3 {
                        block(
                            m,
                            q + V::new(s * 1.98, 0., 0.54 - j as f32 * 0.66),
                            0.94,
                            0.23,
                            0.26,
                            WOOD,
                        )
                    }
                } else {
                    garden(m, q + V::new(s * 1.47, 0., 0.25), 0.58, 1.72, false)
                }
            }
        }
        Farms => {
            house(m, p - V::Z * 0.32, Homes, id, 0.59);
            garden(m, p + V::new(0.56, 0., 0.47), 0.54, 0.56, true)
        }
        _ => house(
            m,
            q,
            k,
            id,
            if w > 1. {
                0.96
            } else {
                0.68 + noise(id as u32) * 0.094
            },
        ),
    }
    if matches!(k, Commerce | Industry) {
        if d >= 3. {
            let shed = p + V::Z * (-2.91);
            block(m, shed, 1.32, 0.71, 0.95, WOOD);
            roof(
                m,
                shed + V::Y * 0.71,
                1.54,
                1.13,
                0.35,
                if k == Commerce { BRICK } else { SLATE },
            );
            block(m, shed + V::Z * 0.48, 0.55, 0.58, 0.04, ROCK);
        }
        for i in 0..3 {
            let pos = if d > 1. {
                V::new(-0.48 + i as f32 * 0.49, 0., rear + 0.54)
            } else {
                V::new(-0.69 + 0.13 * i as f32, 0., 0.57)
            };
            let size = if d > 1. { 0.36 } else { 0.12 };
            block(m, p + pos, size, size * 1.15, size, WOOD);
            block(
                m,
                p + pos + V::Y * size,
                size * 1.1,
                0.04,
                size * 1.1,
                STRAW,
            )
        }
        if w > 1. && k == Industry {
            for j in 0..4 {
                block(
                    m,
                    q + V::new(1.47, j as f32 * 0.154, 0.),
                    0.44,
                    0.142,
                    1.7,
                    WOOD,
                )
            }
        }
    }
    if k == Homes {
        if d > 1. {
            fruit(m, p + V::new(-0.43, 0., rear + 0.61));
            garden(m, p + V::new(0.41, 0., rear + 0.71), 0.68, 0.94, false);
            if d > 2. {
                let seat = p + V::new(-0.42, 0., -2.81);
                block(m, seat, 0.58, 0.14, 0.24, WOOD);
                block(m, seat - V::Z * 0.11, 0.58, 0.32, 0.055, WOOD);
                if id.is_multiple_of(3) {
                    fruit(m, p + V::new(0.42, 0., -2.18))
                } else if id.is_multiple_of(2) {
                    garden(m, p + V::new(0.43, 0., -2.55), 0.58, 1.43, false)
                }
            }
        }
        for i in 0..4 {
            let a = p + V::new(0.38 + i as f32 * 0.12, 0., 0.651);
            block(m, a, 0.113, 0.18, 0.13, LEAF);
            block(
                m,
                a + V::Y * 0.18,
                0.082,
                0.085,
                0.09,
                if i % 2 == 0 { STRAW } else { BRICK },
            )
        }
    }
}
