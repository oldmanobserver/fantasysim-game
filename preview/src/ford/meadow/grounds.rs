use super::architecture::{cottage, stall};
use super::*;
const LEAF: Color = [0.095, 0.31, 0.055];
const STRAW: Color = [0.94, 0.57, 0.094];
// Lobed canopies use the same leaf pigments as the wild groves. Keep chips
// and fruit solid-coloured so they catch the sun without emitting light.
fn cluster(m: &mut Mesh, p: V, r: V, seed: u32, color: Color) {
    let point = |i: u32| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 5. + noise(seed) * 3.).sin_cos();
        p + r * V::new(s, noise(seed.wrapping_add(i % 5)) * 0.44 - 0.22, c)
    };
    for i in 0..5 {
        let a = point(i).to_array();
        let b = point(i + 1).to_array();
        m.tri(a, b, (p + V::Y * r.y).to_array(), color);
        let mut deep = color;
        deep[1] *= 0.75;
        m.tri(b, a, (p - V::Y * r.y * 0.8).to_array(), deep);
    }
}
fn fruit(m: &mut Mesh, p: V) {
    let seed = p.x.to_bits() ^ p.z.to_bits().rotate_left(7);
    let h = 0.88 + noise(seed) * 0.29;
    m.ring(p.to_array(), 0.078, 0.036, h, 7, WOOD);
    cluster(
        m,
        p + V::Y * (h + 0.23),
        V::new(0.32, 0.42, 0.31),
        seed,
        [15., 1.14, 1.],
    );
    for i in 0..8 {
        let n = seed.wrapping_add(i);
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let q = p + V::new(s * 0.237, h + noise(n) * 0.35 - 0.184, c * 0.237);
        cluster(
            m,
            q,
            V::new(0.215, 0.269, 0.21),
            n,
            [
                15.,
                0.81 + noise(n) * 0.42,
                if i % 3 == 0 { 2. } else { 1. },
            ],
        );
        if i % 3 != 0 {
            cluster(
                m,
                q + V::new(s * 0.181, -0.08, c * 0.181),
                V::splat(0.057),
                n,
                [0.85, 0.054, 0.019],
            );
        }
    }
}
fn border(m: &mut Mesh, p: V, run: V, wood: bool, id: Id) {
    if run.length() < 0.01 {
        return;
    }
    if wood {
        for h in [0.064, 0.157] {
            block(
                m,
                p + V::Y * h,
                run.x.abs().max(0.033),
                0.044,
                run.z.abs().max(0.033),
                WOOD,
            );
        }
    } else {
        let n = (run.length() * 2.75).ceil() as u32;
        let size = run.abs() / n as f32 * 0.87 + V::new(0.065, 0., 0.065);
        for i in 0..n {
            let seed = id as u32 * 73 + i;
            let q = p + run * ((i as f32 + 0.5) / n as f32 - 0.5) + V::Y * 0.095;
            cluster(
                m,
                q,
                size + V::Y * (0.117 + noise(seed) * 0.098),
                seed,
                [15., 0.75 + 0.49 * noise(seed + 11), 2.],
            );
        }
    }
}
fn garden(m: &mut Mesh, p: V, w: f32, d: f32, gold: bool) {
    rect(m, p + V::Y * 0.014, w, d, [0.31, 0.15, 0.049]);
    let n = (w * 3.18).ceil() as usize;
    let step = w / n as f32;
    for i in 0..n {
        let a = p + V::X * ((i as f32 + 0.5) * step - w * 0.5);
        let value = noise(i as u32 + 27);
        let h = if gold {
            0.201 + 0.125 * value
        } else {
            0.104 + 0.097 * value
        };
        let c = if gold { STRAW } else { [0.34, 0.59, 0.078] };
        let c = c.map(|v| v * (0.76 + value * 0.32));
        let run = V::Z * d * 0.47;
        for sign in [-1., 1.] {
            let base = a + V::X * (step * sign * 0.459);
            let head = a + V::new(step * sign * 0.317, h, 0.);
            quad(
                m,
                [base - run, base + run, head + run, head - run],
                if gold { [0.57, 0.31, 0.045] } else { LEAF },
            );
        }
        rect(m, a + V::Y * h, step * 0.64, d * 0.95, c);
        for j in 0..(d * 2.25).ceil() as u32 {
            let q = a + V::new(0., h, d * (noise(i as u32 * 67 + j) - 0.5) * 0.87);
            let x = V::X * step * 0.266;
            m.tri(
                (q - x).to_array(),
                (q + x).to_array(),
                (q + V::new(0., 0.082, 0.056)).to_array(),
                c.map(|v| v * 1.16),
            )
        }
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
fn windmill(m: &mut Mesh, p: V, id: Id) {
    m.ring(p.to_array(), 0.65, 0.42, 2.06, 10, PLASTER);
    for h in [0.28, 1.21, 2.] {
        let r = 0.67 - h * 0.11;
        m.ring((p + V::Y * h).to_array(), r, r, 0.072, 10, WOOD);
    }
    m.ring(
        (p + V::Y * 2.06).to_array(),
        0.63,
        0.07,
        0.68,
        10,
        [18., 0.92, 0.],
    );
    block(m, p + V::Z * 0.61, 0.316, 0.62, 0.079, WOOD);
    let axle = p + V::new(0., 1.84, 0.70);
    block(m, axle - V::Z * 0.17, 0.196, 0.171, 0.49, WOOD);
    for i in 0..4 {
        let (s, c) =
            (i as f32 * std::f32::consts::FRAC_PI_2 + noise(id.into()) * 0.68 + 0.19).sin_cos();
        let u = V::new(s, c, 0.);
        let v = V::new(-c, s, 0.);
        let mut board = |a: f32, b: f32, low: f32, high: f32, tint| {
            let q = axle + V::Z * if tint == WOOD { 0.018 } else { 0. };
            quad(
                m,
                [
                    q + u * a + v * low,
                    q + u * b + v * low,
                    q + u * b + v * high,
                    q + u * a + v * high,
                ],
                tint,
            );
        };
        board(0., 1.42, -0.03, 0.031, WOOD);
        board(0.46, 1.39, 0., 0.27, [1., 0.81, 0.48]);
        board(0.46, 1.39, 0.26, 0.28, WOOD);
        for j in 0..5 {
            let t = 0.46 + j as f32 * 0.23;
            board(t, t + 0.023, 0., 0.28, WOOD)
        }
    }
}
fn barn(m: &mut Mesh, p: V) {
    block(m, p, 1.51, 1.03, 1.38, BRICK);
    roof(m, p + V::Y * 1.03, 1.78, 1.66, 0.59, [18., 0.8, 1.]);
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
pub(super) fn square(m: &mut Mesh, p: V, id: Id, w: f32, d: f32) {
    rect(m, p + V::Z * (1. - d), 2. * w, 2. * d, [17., 1.17, 1.]);
    let start = m.0.len();
    fountain::draw(m, V::ZERO);
    let q = p + V::new(-0.78, 0.016, -0.71);
    for v in &mut m.0[start..] {
        v[0] = q.x + 0.81 * v[0];
        v[1] += q.y;
        v[2] = q.z + 0.81 * v[2];
    }
    let offset = p + V::new(1.13, 0., -0.89);
    stall(m, offset, id);
    // The ropes cross the back of the court, leaving the jets visible from the street.
    garlands::draw(m, p - V::Z * (2. * d - 0.36), id, w, d);
    for x in [-1.53, 0., 1.53] {
        let pot = p + V::new(x, 0., 1.52 - 2. * d);
        m.ring(pot.to_array(), 0.19, 0.29, 0.44, 8, BRICK);
        cluster(
            m,
            pot + V::Y * 0.59,
            V::new(0.36, 0.37, 0.34),
            id as u32,
            [15., 1., 2.],
        );
    }
}
#[test]
fn court_remains_inside_shop() {
    let mut m = Mesh::default();
    square(&mut m, V::ZERO, 37, 2., 2.);
    assert!(m
        .0
        .iter()
        .all(|v| v[0].abs() <= 2. && (-3.0..=1.).contains(&v[2])));
}
pub(super) fn draw(m: &mut Mesh, p: V, k: Use, id: Id, w: f32, d: f32) {
    let rear = 1. - 2. * d;
    let center = p + V::Z * (1. - d);
    let grass = if floor(id) == 1 {
        [0.36, 0.27, 0.23]
    } else if floor(id) == 2 {
        [0.44, 0.235, 0.086]
    } else if matches!(k, Industry | Commerce) {
        [17., 0.75 + noise(id.into()) * 0.15, 0.]
    } else {
        [16., 0.81 + noise(id as u32) * 0.22, 0.34]
    };
    rect(m, center, w * 2. - 0.03, d * 2. - 0.03, grass);
    let gate = if w >= 2. { -w + 1. } else { 0. };
    let path = p + V::new(gate, 0.013, 0.);
    rect(m, path, 0.4, 2., [17., 0.91, 0.]);
    for j in 0..5 {
        let seed = id as u32 * 3 + j;
        let q = path + V::new(0.052 * (noise(seed) - 0.5), 0.009, 0.835 - j as f32 * 0.312);
        rect(
            m,
            q,
            0.254 + noise(seed + 1) * 0.093,
            0.23 + noise(seed) * 0.055,
            ROCK.map(|c| c * (1.05 + noise(seed + 2) * 0.48)),
        );
    }
    if w > 1. && k != Farms {
        rect(
            m,
            p + V::new(gate * 0.5, 0.015, 0.52),
            gate.abs() + 0.4,
            0.32,
            [0.72, 0.51, 0.26],
        );
    }
    let wood = k == Farms || hash(id.into()).is_multiple_of(3);
    for s in [-1., 1.] {
        let edge = (w - 0.07) * s;
        let post = gate + s * 0.31;
        let side = center + V::X * edge;
        border(m, side, V::Z * (2. * d - 0.22), wood, id);
        border(
            m,
            p + V::new((edge + post) * 0.5, 0., 0.91),
            V::X * (edge - post),
            wood,
            id,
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
    border(
        m,
        p + V::Z * (rear + 0.07),
        V::X * (w * 2. - 0.22),
        wood,
        id,
    );
    if k == Farms && w > 1. {
        house(m, p + V::new(gate, 0., -0.22), Homes, id, 0.77);
        let shed = p + V::new(w - 1.1, 0., -0.31);
        if w >= 3. && hash(id.into()).is_multiple_of(2) {
            windmill(m, shed, id)
        } else {
            barn(m, shed)
        }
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
            stall(m, q, id);
            garlands::draw(m, p, id, w, d);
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
        for i in 0..7 {
            let seed = id as u32 * 7 + i;
            let h = 0.17 + 0.089 * noise(seed);
            let q = p + V::new(
                0.376 + i as f32 * 0.073,
                h * 0.43,
                0.618 + noise(seed + 7) * 0.091,
            );
            cluster(m, q, V::new(0.089, h * 0.59, 0.099), seed, [15., 1., 1.]);
            let petal = if i % 2 == 0 {
                STRAW
            } else {
                [0.96, 0.045, 0.087]
            };
            cluster(
                m,
                q + V::Y * (h * 0.54),
                V::new(0.056, 0.04, 0.059),
                seed,
                petal,
            );
        }
    }
}
