use super::architecture::{cottage, residence, stall, Facade};
use super::*;
const LEAF: Color = [0.095, 0.31, 0.055];
const STRAW: Color = [0.94, 0.57, 0.094];
// Lobed canopies use the same leaf pigments as the wild groves. Keep chips
// and fruit solid-coloured so they catch the sun without emitting light.
fn cluster(m: &mut Mesh, p: V, r: V, seed: u32, color: Color) {
    let first = m.0.len();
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
    smooth::round(m, first, p, r);
}
// A rounded shoulder, tucked stem and shallow highlight keep apples
// legible from the street without replacing the orchard with a billboard.
fn apple(m: &mut Mesh, p: V, i: u32) {
    let start = m.0.len();
    let hue = [0.84, 0.038 + noise(i) * 0.054, 0.014];
    let radius = 0.055 + 0.014 * noise(i + 32);
    let edge = |k: f32| {
        let (s, c) = (k * std::f32::consts::TAU / 6.).sin_cos();
        p + V::new(s, 0.14, c) * radius
    };
    for k in 0..6 {
        let a = edge(k as f32);
        let b = edge(k as f32 + 1.);
        for y in [0.92, -0.96] {
            m.tri(
                a.to_array(),
                b.to_array(),
                (p + V::Y * radius * y).to_array(),
                hue,
            );
        }
    }
    smooth::round(m, start, p, V::ONE);
    let stem = p + V::Y * radius * 0.89;
    quad(
        m,
        [
            stem,
            stem + V::new(0.038, 0.025, 0.024),
            stem + V::new(0.071, 0.045, 0.),
            stem + V::new(0.03, 0.036, -0.032),
        ],
        LEAF,
    );
}
fn fruit(m: &mut Mesh, p: V) {
    let seed = p.x.to_bits() ^ p.z.to_bits().rotate_left(7);
    let h = 0.88 + noise(seed) * 0.29;
    m.ring(p.to_array(), 0.078, 0.036, h, 7, WOOD);
    let seed = seed % 100000;
    let blossom = noise(seed + 28) > 0.63;
    foliage::spray(m, p + V::Y * (h + 0.23), 0.34, 2., 1.14, seed);
    for i in 0..8 {
        let n = seed + i;
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let axis = V::new(s, 0., c);
        let q = p + axis * 0.231 + V::Y * (h + noise(n) * 0.38 - 0.19);
        foliage::spray(
            m,
            q,
            0.225,
            if blossom && i % 2 == 0 {
                4.
            } else if i % 3 == 0 {
                1.
            } else {
                2.
            },
            0.89 + 0.23 * noise(n),
            n,
        );
        if i % 2 == 0 {
            let twig = q + axis * 0.123 + V::Y * 0.083;
            foliage::spray(m, twig, 0.139, 2., 1.21, n + 71);
        }
        if i % 3 != 0 {
            let a = q + axis * 0.172 - V::Y * 0.091;
            if blossom {
                landscape::bloom(m, a + V::Y * 0.18, 0.084, n);
            } else {
                apple(m, a, n);
            }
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
        let size = run.abs() / n as f32 * 0.41 + V::new(0.065, 0., 0.065);
        for i in 0..n {
            let seed = id as u32 * 73 + i;
            let q = p + run * ((i as f32 + 0.5) / n as f32 - 0.5) + V::Y * 0.095;
            let tangent = run.normalize();
            let height = 0.117 + noise(seed) * 0.098;
            for side in [-1., 1.] {
                let stem = q + tangent * (side * 0.087) + V::Y * (height * 0.77);
                let leaf = tangent * 0.052 + V::Y * 0.029;
                let tip = stem + V::Y * 0.041;
                let across = tangent.cross(V::Y) * 0.058;
                quad(
                    m,
                    [stem - leaf, tip - across, stem + leaf, tip + across],
                    [15., 1.19, 2.],
                );
                if seed.is_multiple_of(3) {
                    landscape::bloom(m, tip, 0.043, seed);
                }
            }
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
    // Keep the seed tied to the property, including when the camera orbits.
    let seed = hash(p.x.to_bits() ^ p.z.to_bits().rotate_left(9)) % 100000;
    let rows = (w * 3.18).ceil() as u32;
    let spacing = w / rows as f32;
    let count = (d * if gold { 6.5 } else { 4. }).ceil() as u32;
    let stride = d / count as f32;
    for i in 0..rows {
        let x = spacing * (i as f32 + 0.5) - w * 0.5;
        let row = seed + i * 701;
        let mut prev = p + V::new(x, 0.079, -d * 0.5);
        let edge = V::X * spacing * 0.42;
        for j in 0..count {
            let k = row + j * 17;
            let ripeness = noise(k);
            let z = stride * (j as f32 + 1.) - d * 0.5;
            let next = p + V::new(x, 0.065 + 0.038 * ripeness, z);
            let base = if gold { [0.62, 0.34, 0.058] } else { LEAF };
            quad(
                m,
                [prev - edge, prev + edge, next + edge, next - edge],
                base.map(|v| v * (0.81 + 0.26 * ripeness)),
            );
            let root = prev.lerp(next, 0.4 + noise(k + 1) * 0.2) - V::Y * 0.063;
            prev = next;
            let (sn, cs) = (noise(k + 2) * std::f32::consts::PI).sin_cos();
            let axis = V::new(sn, 0., cs);
            if gold {
                // A sheaf carries two offset ears. The lower blades cross
                // the row so the profile also reads from the end of the bed.
                let breeze = spacing * (0.07 + 0.067 * (3. * z + x).sin());
                for (t, sign) in [(3, -1.), (9, 1.)] {
                    let v = noise(k + t);
                    let stalk = root + V::X * sign * spacing * 0.15;
                    let tip = stalk + V::new(breeze + sign * spacing * 0.06, 0.17 + 0.092 * v, 0.);
                    let wing = if sign < 0. { axis } else { axis.cross(V::Y) };
                    let blade = wing * stride.min(spacing) * 0.36;
                    let tint = [0.81 + 0.17 * v, 0.41 + 0.26 * v, 0.056 + 0.084 * v];
                    m.tri(
                        (stalk - blade).to_array(),
                        (stalk + blade).to_array(),
                        tip.to_array(),
                        tint,
                    );
                    m.tri(
                        (stalk - V::X * 0.044).to_array(),
                        (stalk + V::X * 0.044).to_array(),
                        (tip + V::X * sign * spacing * 0.143 - V::Y * 0.03).to_array(),
                        tint.map(|c| c * 0.82),
                    );
                    let ear = V::new(0.019, 0.064 + 0.026 * noise(k + t + 1), 0.);
                    let side = blade * 0.59;
                    let mid = tip + ear * 0.38;
                    quad(
                        m,
                        [tip - ear * 0.29, mid - side, tip + ear, mid + side],
                        [0.99, 0.64 + 0.21 * noise(k + t + 2), 0.12 + 0.18 * v],
                    );
                }
            } else {
                for sign in [-1., 1.] {
                    let span = axis.cross(V::Y) * stride.min(spacing) * 0.27;
                    let heart = root + V::Y * (0.11 + ripeness * 0.06);
                    let leaf = axis * sign * spacing.min(stride) * 0.38;
                    let shoulder = heart + leaf * 0.44;
                    quad(
                        m,
                        [
                            root,
                            shoulder - span,
                            heart + leaf - V::Y * 0.023,
                            shoulder + span,
                        ],
                        [0.21 + 0.17 * ripeness, 0.47 + 0.17 * noise(k + 5), 0.053],
                    );
                }
            }
        }
    }
}
fn house(m: &mut Mesh, p: V, k: Use, id: Id, scale: f32, repaired: bool) {
    let start = m.0.len();
    cottage(m, p, k, id, repaired);
    for v in &mut m.0[start..] {
        v[0] = p.x + (v[0] - p.x) * scale;
        v[2] = p.z + (v[2] - p.z) * scale;
    }
}
#[path = "windmill.rs"]
mod windmill;
pub(super) use windmill::{mill_view, sails};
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
pub(super) fn draw(
    m: &mut Mesh,
    p: V,
    k: Use,
    id: Id,
    (w, d): (f32, f32),
    repaired: bool,
    state: Facade,
) {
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
    let wood = state.grade == 0 && (k == Farms || hash(id.into()).is_multiple_of(3));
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
                p + V::new(edge, 0., (0.95 - i as f32).max(rear + 0.07)),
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
        house(m, p + V::new(gate, 0., -0.22), Homes, id, 0.77, false);
        let shed = p + V::new(w - 1.1, 0., -0.31);
        if windmill::hosts(id, w) {
            windmill::tower(m, p + windmill::seat(w))
        } else {
            barn(m, shed)
        }
        let silo = p + V::new(
            if windmill::hosts(id, w) {
                w - 1.31
            } else {
                w - 1.73
            },
            0.,
            -1.59,
        );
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
            if !windmill::hosts(id, w) || w >= 4. {
                fruit(m, p + V::new(gate + 1.24, 0., 0.13));
            }
            garden(m, p + V::new(0., 0., -1.48), w * 2. - 4.32, 1.1, false)
        }
        if w >= 4. && !windmill::hosts(id, w) {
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
        let split = if flock::grazing(id, w, d) {
            let mid = p + V::new(3.02 - w, 0., rear + 0.21 + len * 0.5);
            border(m, mid, V::Z * len, true, id);
            for side in [-1., 0., 1.] {
                block(m, mid + V::Z * len * 0.49 * side, 0.073, 0.285, 0.077, WOOD);
            }
            for i in 0..29 {
                let seed = id as u32 + 73 * i;
                let at = mid - V::X * (0.12 + 2.54 * noise(seed))
                    + V::Z * len * 0.46 * (2. * noise(seed + 11) - 1.);
                let dx = V::X * 0.047;
                m.tri(
                    (at - dx).to_array(),
                    (at + dx).to_array(),
                    (at + V::Y * (0.06 + noise(seed + 13) * 0.049)).to_array(),
                    LEAF,
                );
                if i % 4 == 1 {
                    landscape::bloom(m, at + V::Y * 0.074, 0.054, seed);
                }
            }
            2.94
        } else {
            0.
        };
        garden(
            m,
            p + V::new(split * 0.5, 0., rear + 0.21 + len * 0.5),
            2. * w - 0.45 - split,
            len,
            id.is_multiple_of(2),
        );
        garden(m, p + V::new(gate, 0., -1.55), 1.53, 0.77, false);
        return;
    }
    let dwelling = view::interior::home::footprint(w, d);
    // The street threshold stays fixed while the rear court recedes with the house.
    let back = dwelling.center - dwelling.half.z;
    let large = w >= 4. && d >= 4.;
    let store = state.features & 8 != 0 && w >= 2. && d >= 3.;
    let court = if large { back - 1. } else { -d - 0.4 };
    let z = if k == Homes {
        dwelling.center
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
            house(m, q - V::Z * 0.35, k, id, 1.28, false);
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
            house(m, p - V::Z * 0.32, Homes, id, 0.59, false);
            garden(m, p + V::new(0.56, 0., 0.47), 0.54, 0.56, true)
        }
        Homes => {
            let start = m.0.len();
            residence(m, q, k, id, repaired, state);
            // Widen the bays and extend the walls without widening a door or
            // stretching the front steps into the street on deep properties.
            for v in &mut m.0[start..] {
                let x = v[0] - q.x;
                let z = v[2] - q.z;
                let side = ((x.abs() - 0.23) / 0.5).clamp(0., 1.);
                let overhang = (z.abs() - 0.625).max(0.);
                // On a single frontage only 0.2 units remain for shutters,
                // balcony trim and the eaves. Compress just those projections.
                let trim = if w < 2. {
                    0.42 * (x.abs() - 0.73).max(0.)
                } else {
                    0.
                };
                v[0] += x.signum() * (side * (dwelling.half.x - 0.73) - trim);
                v[2] = q.z
                    + z.signum()
                        * (z.abs().min(0.625) * dwelling.half.z / 0.625
                            + overhang * if d < 2. && z < 0. { 0.21 } else { 0.85 });
            }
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
            repaired,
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
        if state.wear >= 2 {
            disrepair(m, p, w, d, id, state);
            return;
        }
        if state.grade > 0 {
            courtyard(m, p, w, d, id, state.grade);
            let silk = [[0.61, 0.09, 0.15], [0.12, 0.28, 0.55], [0.11, 0.38, 0.24]]
                [(hash(state.house) % 3) as usize];
            if store {
                repair_store(m, p + store_position(w, d, state.grade), silk);
            }
            if state.features & 1 != 0 {
                let staff = p + V::new(w - 0.24, 0., 0.54);
                block(m, staff, 0.04, 1.75, 0.04, WOOD);
                block(m, staff + V::new(-0.22, 1.13, 0.), 0.42, 0.56, 0.03, silk);
                block(
                    m,
                    staff + V::new(-0.22, 1.28, 0.02),
                    0.11,
                    0.24,
                    0.02,
                    [0.97, 0.74, 0.22],
                );
            }
            if w >= 3. && d >= 3. {
                let at = p + V::new(w - 1., 0., if large { back + 0.3 } else { -2.65 });
                if state.features & 2 != 0 {
                    m.ring(at.to_array(), 0.7, 0.68, 0.12, 20, ROCK);
                    m.ring(
                        (at + V::Y * 0.12).to_array(),
                        0.58,
                        0.59,
                        0.03,
                        20,
                        [0.11, 0.45, 0.52],
                    );
                }
                if state.features & 4 != 0 {
                    let arbour = at - V::X * (2. * w - 2.);
                    for s in [-1., 1.] {
                        for t in [-1., 1.] {
                            block(
                                m,
                                arbour + V::new(s * 0.39, 0., t * 0.39),
                                0.085,
                                1.02,
                                0.085,
                                WOOD,
                            );
                        }
                    }
                    roof(m, arbour + V::Y * 1.02, 1.22, 1.22, 0.61, silk);
                }
            }
            if state.grade >= 3 && w >= 3. {
                for side in [-1., 1.] {
                    let wing = q + V::new(side * (dwelling.half.x + 0.54), 0., -0.18);
                    // Wings share the main house's joist heights. A shorter
                    // service wing still gets a full window for each level.
                    let main = state.storeys.clamp(1, 4);
                    let wing_levels = if hash(state.house) % 2 == 1 && side > 0. {
                        main.min(3)
                    } else {
                        (main - 1).max(1)
                    };
                    let h = 0.15 + 0.836 * wing_levels as f32;
                    block(
                        m,
                        wing,
                        0.93,
                        h,
                        1.1,
                        if state.culture == 1 { ROCK } else { PLASTER },
                    );
                    if state.culture == 2 {
                        cluster(
                            m,
                            wing + V::Y * (h + 0.41),
                            V::new(0.52, 0.68, 0.49),
                            u32::from(id),
                            LEAF,
                        );
                    } else if state.culture == 1 {
                        for x in [-0.38, 0.38] {
                            block(m, wing + V::new(x, 0., 0.55), 0.14, h, 0.15, ROCK);
                        }
                    }
                    if state.grade >= 4 && hash(state.house).is_multiple_of(2) {
                        m.ring((wing + V::Y * h).to_array(), 0.69, 0.035, 1.05, 8, silk);
                        m.ring(
                            (wing + V::Y * (h + 1.05)).to_array(),
                            0.07,
                            0.,
                            0.18,
                            6,
                            STRAW,
                        );
                    } else {
                        roof(m, wing + V::Y * h, 1.12, 1.29, 0.58, SLATE);
                    }
                    for level in 0..wing_levels {
                        let at = wing + V::new(0., 0.398 + 0.836 * level as f32, 0.56);
                        block(m, at, 0.348, 0.345, 0.04, WOOD);
                        block(
                            m,
                            at + V::new(0., 0.037, 0.024),
                            0.273,
                            0.27,
                            0.018,
                            [0.035, 0.12, 0.145],
                        );
                        block(m, at + V::new(0., 0.037, 0.037), 0.029, 0.27, 0.014, WOOD);
                        block(m, at + V::new(0., 0.181, 0.037), 0.273, 0.026, 0.014, WOOD);
                    }
                }
            }
            if state.grade >= 4 && d >= 3. && w >= 3. {
                estate_gate(m, p, w, state.house, silk);
                if state.grade >= 5 {
                    // Stone drive through the arbour to the carriage doors.
                    let gravel = [0.56, 0.45, 0.31];
                    let run = 2. * d - 3.8;
                    rect(m, p + V::new(1. - w, 0.032, -run * 0.5), 0.63, run, gravel);
                    rect(
                        m,
                        p + V::new(1.26 - w, 0.033, -run + 0.2),
                        1.15,
                        0.44,
                        gravel,
                    );
                    rect(m, p + V::new(0., 0.034, court), 2. * w - 1.8, 0.41, gravel);
                    for sign in [-1., 1.] {
                        for j in 0..4 {
                            let shrub = p + V::new(
                                sign * (w - 1.86 + j as f32 * 0.26),
                                0.21,
                                if large { back + 1.19 } else { -d + 0.12 },
                            );
                            cluster(m, shrub, V::new(0.18, 0.23, 0.17), u32::from(id) + j, LEAF);
                        }
                    }
                    // Extend the main roof into the court, leaving the fountain clear.
                    let hall_depth = if large { 1.04 + (d - 4.) * 0.48 } else { 1.64 };
                    let hall = p + V::Z
                        * if large {
                            back - hall_depth * 0.5
                        } else {
                            -3.13
                        };
                    let height = 2.06 + 0.34 * f32::from(state.grade - 5);
                    let span = if state.grade == 5 { 2.06 } else { 3.1 };
                    block(m, hall, span, height, hall_depth, PLASTER);
                    roof(
                        m,
                        hall + V::Y * height,
                        span + 0.18,
                        hall_depth + 0.16,
                        0.9,
                        SLATE,
                    );
                    for side in [-1., 1.] {
                        for y in [0.36, 1.3] {
                            for z in [-0.31 * hall_depth, 0., 0.31 * hall_depth] {
                                let window = hall + V::new(side * span * 0.5, y, z);
                                block(m, window, 0.06, 0.52, 0.23, WOOD);
                                block(m, window + V::Y * 0.52, 0.13, 0.061, 0.31, silk);
                            }
                        }
                    }
                    if state.grade == 7 {
                        let tower = hall + V::Y * (height + 0.39);
                        m.ring(tower.to_array(), 0.54, 0.54, 1.29, 8, ROCK);
                        m.ring((tower + V::Y * 1.29).to_array(), 0.73, 0.01, 0.97, 8, silk);
                    }
                }
                if state.grade >= 5 {
                    // Founder's bronze on a stepped plinth beside the water.
                    let base = p + V::new(
                        if large { w - 2.91 } else { 1.42 },
                        0.,
                        if large { rear + 1.04 } else { court },
                    );
                    block(m, base, 0.62, 0.17, 0.62, ROCK);
                    block(m, base + V::Y * 0.17, 0.43, 0.56, 0.43, PLASTER);
                    let bronze = [0.14, 0.35, 0.27];
                    m.ring((base + V::Y * 0.73).to_array(), 0.23, 0.12, 0.65, 7, bronze);
                    m.ring((base + V::Y * 1.38).to_array(), 0.12, 0.09, 0.21, 7, bronze);
                }
                if state.grade >= 5 && w >= 4. {
                    for s in [-1., 1.] {
                        let wall = p + V::new(s * (w - 0.14), 0., 1. - d);
                        block(m, wall, 0.16, 0.77, 2. * d - 0.32, ROCK);
                        block(m, wall + V::Y * 0.77, 0.21, 0.08, 2. * d - 0.29, SLATE);
                        // Keep the carriage house and family lodge. On a
                        // short lot leave a bay behind the latter for stores.
                        let inset = if store && s > 0. && (d < 5. || w < 5.) && state.grade >= 6 {
                            0.49
                        } else {
                            0.
                        };
                        let lodge = p + V::new(s * (w - 1.52), 0., 3. - 2. * d + inset);
                        if s < 0. {
                            block(m, lodge, 1.71, 0.96, 1.23, WOOD);
                            roof(m, lodge + V::Y * 0.96, 1.98, 1.53, 0.5, silk);
                            for x in [-0.41, 0.41] {
                                let door = lodge + V::new(x, 0., 0.62);
                                block(m, door, 0.63, 0.81, 0.03, [0.064, 0.03, 0.016]);
                                block(m, door + V::Y * 0.32, 0.72, 0.08, 0.08, STRAW);
                            }
                        } else if state.grade >= 6 {
                            house(
                                m,
                                lodge,
                                Homes,
                                id,
                                if state.grade == 7 { 0.94 } else { 0.65 },
                                false,
                            );
                        } else if !store || (w >= 5. && d >= 5.) {
                            fruit(m, lodge);
                        }
                    }
                    block(
                        m,
                        p + V::Z * (1.14 - 2. * d),
                        2. * w - 0.28,
                        0.77,
                        0.16,
                        ROCK,
                    );
                }
                let basin = p + V::Z * if large { rear + 1.04 } else { court };
                m.ring(basin.to_array(), 0.62, 0.64, 0.26, 16, ROCK);
                m.ring(
                    (basin + V::Y * 0.26).to_array(),
                    0.55,
                    0.55,
                    0.02,
                    16,
                    [0.14, 0.52, 0.68],
                );
                m.ring(
                    (basin + V::Y * 0.28).to_array(),
                    0.18,
                    0.09,
                    0.61,
                    8,
                    PLASTER,
                );
            }
        }
        if d > 1. {
            // A sheltered entry on deep garden plots. The central opening
            // aligns with the existing fanlight and the path from the gate.
            let key = hash(id as u32 + 172);
            if !(key >> 9).is_multiple_of(3) {
                let porch = q + V::Z * (dwelling.half.z + 0.206);
                let ink = if key & 8 != 0 {
                    WOOD
                } else {
                    [0.039, 0.174, 0.132]
                };
                for s in [-1., 1.] {
                    let post = porch + V::X * s * 0.248;
                    block(m, post, 0.055, 0.734, 0.061, ink);
                    block(m, post, 0.092, 0.142, 0.094, ROCK);
                    block(m, post + V::Y * 0.656, 0.087, 0.089, 0.086, WOOD);
                    landscape::bloom(m, post + V::new(s * 0.056, 0.641, 0.032), 0.062, id as u32);
                }
                let beam = porch + V::Y * 0.729;
                block(m, beam, 0.601, 0.049, 0.089, WOOD);
                roof(
                    m,
                    beam - V::Z * 0.082 + V::Y * 0.048,
                    0.643,
                    0.369,
                    0.189,
                    if key & 8 == 0 { SLATE } else { BRICK },
                );
            }
            if d > 2. && !(large && state.grade >= 4) {
                fruit(m, p + V::new(-0.43, 0., rear + 0.61));
                if !store || w >= 3. {
                    garden(m, p + V::new(0.41, 0., rear + 0.71), 0.68, 0.94, false);
                }
                if w >= 2. && state.grade < 5 {
                    let seat = p + V::new(-0.42, 0., back - 0.49);
                    block(m, seat, 0.58, 0.14, 0.24, WOOD);
                    block(m, seat - V::Z * 0.11, 0.58, 0.32, 0.055, WOOD);
                    if store && w < 3. {
                        rect(m, p + V::new(0.82, 0.024, back - 0.54), 0.88, 0.421, ROCK);
                    } else if id.is_multiple_of(3) {
                        fruit(m, p + V::new(0.42, 0., back - 0.5))
                    } else if id.is_multiple_of(2) {
                        garden(m, p + V::new(0.43, 0., back - 0.66), 0.58, 0.84, false)
                    }
                }
            }
        }
        if d <= 1. {
            return;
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
            landscape::bloom(m, q + V::Y * (h * 0.46), 0.068, seed);
        }
    }
}

// Keep the dry store off the drive and out of the main house cutaway.
// The rear orchard yields one fruit tree on a compact mansion plot.
fn store_position(w: f32, d: f32, grade: u8) -> V {
    let rear = 1. - 2. * d;
    if w >= 5. && d >= 5. {
        V::new(w - 1.16, 0., rear + 3.54)
    } else if w >= 4. && d >= 4. {
        V::new(w - 1.24, 0., rear + if grade >= 6 { 0.88 } else { 1.82 })
    } else {
        V::new(w - 0.874, 0., rear + 0.821)
    }
}
fn repair_store(m: &mut Mesh, at: V, trim: Color) {
    let timber = [0.514, 0.267, 0.104];
    let iron = [0.118, 0.133, 0.144];
    let brass = [0.88, 0.532, 0.129];
    block(m, at, 1.172, 0.065, 0.834, ROCK);
    let p = at + V::Y * 0.065;
    for side in [-1., 1.] {
        for z in [-0.323, 0.319] {
            block(
                m,
                p + V::new(side * 0.508, 0., z),
                0.074,
                0.731,
                0.072,
                WOOD,
            );
        }
        block(
            m,
            p + V::new(side * 0.506, 0., -0.104),
            0.046,
            0.661,
            0.432,
            timber,
        );
    }
    block(m, p - V::Z * 0.343, 1.026, 0.672, 0.053, WOOD);
    // Open front under a short canopy, with a rack of split timber ends.
    for y in [0.019, 0.322] {
        block(
            m,
            p + V::new(-0.249, y, -0.061),
            0.424,
            0.037,
            0.482,
            timber,
        );
    }
    for i in 0..5 {
        let start = p + V::new(
            -0.376 + 0.122 * (i % 3) as f32 + if i > 2 { 0.06 } else { 0. },
            if i > 2 { 0.228 } else { 0.119 },
            0.164,
        );
        crate::actors::rod(m, start - V::Z * 0.432, start, 0.058, 0.059, WOOD);
        crate::actors::rod(m, start, start + V::Z * 0.014, 0.048, 0.048, STRAW);
    }
    for i in 0..4 {
        let tile = p + V::new(-0.252, 0.359 + 0.037 * i as f32, 0.039);
        block(
            m,
            tile,
            0.319,
            0.034,
            0.245,
            if i % 2 == 0 { BRICK } else { SLATE },
        );
    }
    // Hardware chest, iron-bound cask and a long-handled mallet.
    let chest = p + V::new(0.172, 0., -0.143);
    block(m, chest, 0.364, 0.188, 0.279, timber);
    block(m, chest + V::Y * 0.188, 0.384, 0.036, 0.293, WOOD);
    block(
        m,
        chest + V::new(0., 0.134, 0.144),
        0.067,
        0.079,
        0.017,
        brass,
    );
    let cask = p + V::new(0.261, 0., 0.186);
    m.ring(cask.to_array(), 0.122, 0.131, 0.284, 10, timber);
    for y in [0.037, 0.219] {
        m.ring((cask + V::Y * y).to_array(), 0.135, 0.135, 0.031, 10, iron);
    }
    let tool = p + V::new(0.163, 0.23, -0.227);
    block(m, tool, 0.038, 0.313, 0.036, STRAW);
    block(m, tool + V::Y * 0.297, 0.195, 0.069, 0.085, iron);
    block(m, p + V::Y * 0.66, 1.11, 0.071, 0.758, WOOD);
    roof(m, p + V::Y * 0.731, 1.206, 0.847, 0.304, SLATE);
    block(m, p + V::new(0., 0.683, 0.389), 1.084, 0.044, 0.045, trim);
}

#[test]
fn paid_stores_fit_the_yard_and_clear_the_sleeping_wing() {
    for (w, d, g) in [
        (2., 3., 2),
        (3., 3., 4),
        (4., 4., 5),
        (4., 4., 6),
        (4., 5., 6),
        (5., 5., 6),
        (5., 5., 7),
    ] {
        let mut m = Mesh::default();
        repair_store(&mut m, store_position(w, d, g), BRICK);
        let fp = view::interior::home::footprint(w, d);
        assert!(m.0.iter().all(|v| v[0] > 0.
            && v[0] < w - 0.21
            && v[2] > 1.26 - 2. * d
            && (v[2] < fp.center - fp.half.z - 0.3 || v[0] > fp.half.x + 0.3)));
    }
}

fn estate_gate(m: &mut Mesh, p: V, w: f32, house: u32, silk: Color) {
    let post = p + V::new(1. - w, 0., 0.86);
    rect(
        m,
        post + V::new(0., 0.031, -0.86),
        0.71,
        1.8,
        [0.58, 0.49, 0.38],
    );
    for s in [-1., 1.] {
        block(m, post + V::X * (s * 0.46), 0.15, 1.36, 0.18, ROCK);
    }
    block(m, post + V::Y * 1.36, 1.16, 0.15, 0.23, PLASTER);
    let shield = post + V::new(0., 1.17, 0.119);
    block(m, shield, 0.34, 0.45, 0.025, silk);
    let count = 1 + hash(house) % 3;
    for j in 0..count {
        block(
            m,
            shield + V::new((j as f32 - (count - 1) as f32 / 2.) * 0.092, 0.09, 0.014),
            0.051,
            0.26,
            0.012,
            STRAW,
        );
    }
}
pub(super) fn hall_standards(m: &mut Mesh, p: V, w: f32, state: Facade) {
    let silk = [[0.61, 0.09, 0.15], [0.12, 0.28, 0.55], [0.11, 0.38, 0.24]]
        [(hash(state.house) % 3) as usize];
    for s in [-1., 1.] {
        let at = p + V::new(s * (w - 0.4), 0., 0.41);
        m.ring(at.to_array(), 0.21, 0.14, 1.83, 8, ROCK);
        block(m, at + V::new(-s * 0.28, 1., 0.), 0.54, 0.74, 0.05, silk);
        m.ring((at + V::Y * 1.83).to_array(), 0.22, 0., 0.36, 8, STRAW);
    }
}
fn courtyard(m: &mut Mesh, p: V, w: f32, d: f32, id: Id, grade: u8) {
    let gate = if w >= 2. { 1. - w } else { 0. };
    for sign in [-1., 1.] {
        let post = p + V::new(gate + sign * 0.31, 0., 0.9);
        block(m, post, 0.13, 0.38, 0.13, ROCK);
        block(m, post + V::Y * 0.38, 0.16, 0.04, 0.16, PLASTER);
        if grade >= 2 {
            m.ring(
                (post + V::Y * 0.42).to_array(),
                0.055,
                0.069,
                0.13,
                6,
                [19., 1., 0.],
            );
            m.ring(
                (post + V::Y * 0.55).to_array(),
                0.094,
                0.,
                0.09,
                6,
                [0.11, 0.29, 0.23],
            );
        }
        let bed = p + V::new(sign * (w - 0.43), 0.02, 0.74);
        block(m, bed, 0.44, 0.11, 0.17, BRICK);
        for j in 0..4 {
            let sprig = bed + V::new(j as f32 * 0.095 - 0.144, 0.17, 0.);
            cluster(m, sprig, V::new(0.083, 0.11, 0.084), id as u32 + j, LEAF);
            landscape::bloom(m, sprig + V::Y * 0.105, 0.075, id as u32 + j);
        }
        if d >= 2. {
            let pot = p + V::new(sign * (w - 0.26), 0., 0.27);
            m.ring(pot.to_array(), 0.096, 0.133, 0.21, 8, BRICK);
            block(m, pot + V::Y * 0.2, 0.05, 0.28, 0.05, WOOD);
            for j in 0..grade.min(3) {
                cluster(
                    m,
                    pot + V::Y * (0.47 + 0.23 * f32::from(j)),
                    V::new(0.17, 0.19, 0.17),
                    u32::from(id) + u32::from(j),
                    [0.036, 0.245, 0.106],
                );
            }
        }
    }
}
fn disrepair(m: &mut Mesh, p: V, w: f32, d: f32, id: Id, state: Facade) {
    use crate::actors::rod;
    for j in 0..u32::from(state.wear) * 2 {
        let seed = u32::from(id) + j * 71;
        let q = p + V::new(
            (w - 0.19) * (if j % 2 == 0 { 1. } else { -1. }),
            0.04,
            0.76 - noise(seed) * (2. * d - 0.44),
        );
        cluster(m, q, V::new(0.109, 0.16, 0.125), seed, [0.32, 0.29, 0.067]);
    }
    let Some(rebuilding) = state.vacancy else {
        return;
    };
    let front = p + V::Z * 0.82;
    if !rebuilding {
        for sign in [-1., 1.] {
            rod(
                m,
                front + V::new(-0.34, 0.32 + 0.19 * sign, 0.),
                front + V::new(0.34, 0.32 - 0.19 * sign, 0.),
                0.047,
                0.047,
                WOOD,
            );
        }
        return;
    }
    let h = 1.36 + 0.52 * f32::from(state.grade);
    for x in [-0.8, 0., 0.8] {
        block(m, front + V::X * x, 0.065, h + 0.37, 0.065, WOOD);
    }
    for y in [h * 0.5, h] {
        block(m, front + V::Y * y, 1.78, 0.057, 0.27, [0.67, 0.41, 0.18]);
        for s in [-1., 1.] {
            rod(
                m,
                front + V::new(0., y - h * 0.5, 0.039),
                front + V::new(0.8 * s, y, 0.039),
                0.029,
                0.029,
                WOOD,
            );
        }
    }
    block(m, front + V::Y * (h + 0.31), 1.74, 0.04, 0.048, WOOD);
    for j in 0..5 {
        block(
            m,
            front + V::new(0.53, 0.13 * j as f32, 0.102),
            0.31,
            0.05,
            0.07,
            STRAW,
        );
    }
}

#[test]
fn crops_stay_inside_their_beds_and_repeat() {
    for (w, d, gold) in [(0.54, 0.56, true), (2.61, 2.68, true), (0.58, 1.72, false)] {
        let mut first = Mesh::default();
        let mut second = Mesh::default();
        garden(&mut first, V::ZERO, w, d, gold);
        garden(&mut second, V::ZERO, w, d, gold);
        assert_eq!(first.0, second.0);
        assert!(first.0.len() < (w * d * 850.) as usize + 96);
        for v in first.0 {
            assert!(v[0].abs() <= w * 0.5 + 0.0001 && v[2].abs() <= d * 0.5 + 0.0001);
            assert!((0.0..0.41).contains(&v[1]));
        }
    }
}
