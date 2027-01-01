//! Basalt chambers cut into a jointed outcrop. Each exposed face has a
//! recessed gallery, with the broad ceremonial entrance facing its street.
use super::*;

const BASALT: Color = [0.106, 0.122, 0.152];
const ASH: Color = [0.24, 0.247, 0.263];
const BRONZE: Color = [0.58, 0.237, 0.063];
const GILT: Color = [0.94, 0.516, 0.145];
const VOID: Color = [0.016, 0.011, 0.022];
const FIRE: Color = [19., 1., 0.];

fn sigil(m: &mut Mesh, p: V, seed: u32) {
    let side = if seed.is_multiple_of(2) { 1. } else { -1. };
    let mut line = |x: f32, y: f32, u: f32, v: f32| {
        let a = p + V::new(x * side, y, 0.);
        let b = p + V::new(u * side, v, 0.);
        let n = (b - a).normalize().cross(V::Z) * 0.009;
        quad(m, [a + n, b + n, b - n, a - n], FIRE);
    };
    line(0., -0.18, 0., 0.18);
    line(0., 0.14, 0.059, 0.075);
    line(0.059, 0.075, 0., 0.013);
    line(-0.061, -0.019, 0., -0.076);
    line(0., -0.076, 0.06, -0.019);
}

// Recessed vault and its individual wedge stones. Local +Z points outward.
pub(super) fn arch(m: &mut Mesh, p: V, r: f32, door: bool) {
    let h = r * 1.67;
    let stone = r * 0.32;
    let lip = V::Z * 0.073;
    let center = p + V::Y * h;
    let curve = |i: f32| {
        let (s, c) = (std::f32::consts::PI * i / 9.).sin_cos();
        V::new(c, s, 0.)
    };
    let glow = if door { BRONZE } else { FIRE };
    for i in 0..9 {
        let a = curve(i as f32);
        let b = curve(i as f32 + 1.);
        let edge = if i == 4 {
            GILT
        } else if i % 2 == 0 {
            ASH
        } else {
            BASALT
        };
        let l = center + a * r;
        let u = center + b * r;
        let oa = l + a * stone;
        let ob = u + b * stone;
        m.tri(center.to_array(), l.to_array(), u.to_array(), glow);
        quad(m, [l, l + lip, u + lip, u], BRONZE);
        quad(m, [l + lip, oa + lip, ob + lip, u + lip], edge);
        quad(m, [oa, ob, ob + lip, oa + lip], edge);
    }
    block(
        m,
        p - V::Z * 0.006,
        2. * r,
        h,
        0.012,
        if door { WOOD } else { FIRE },
    );
    for side in [-1., 1.] {
        let q = p + V::X * side * (r + stone * 0.5) + lip * 0.4;
        block(m, q, stone, h, 0.09, ASH);
        block(m, q + V::Y * (h - 0.042), stone + 0.032, 0.043, 0.115, GILT);
        block(
            m,
            p + V::new(side * r * 0.53, 0., 0.015),
            0.024,
            h + r * 0.77,
            0.023,
            VOID,
        );
    }
    block(m, p + V::Z * 0.018, 0.028, h + r, 0.026, VOID);
    for y in [h * 0.2, h * 0.85] {
        block(
            m,
            p + V::new(0., y, 0.037),
            r * 2.,
            0.024,
            0.023,
            if door { GILT } else { VOID },
        );
    }
    if door {
        sigil(m, p + V::new(0., h * 0.52, 0.053), 0);
    }
}

fn gallery(m: &mut Mesh, door: bool, seed: u32) {
    block(m, V::ZERO, 1.48, 1.11, 0.048, VOID);
    if door {
        arch(m, V::new(0., 0.12, 0.029), 0.303, true);
        for i in 0..3 {
            let t = i as f32;
            block(
                m,
                V::new(0., 0., 0.115 + t * 0.099),
                0.76 + t * 0.079,
                0.119 - t * 0.033,
                0.103,
                ASH,
            );
        }
    } else {
        for x in [-0.274, 0.274] {
            arch(m, V::new(x, 0.308, 0.029), 0.191, false);
        }
        block(m, V::Z * 0.041, 1.18, 0.296, 0.154, BASALT);
        block(m, V::new(0., 0.267, 0.058), 1.21, 0.043, 0.193, BRONZE);
    }
    for side in [-1., 1.] {
        let q = V::new(side * 0.621, 0., 0.065);
        block(m, q, 0.192, 1.167, 0.155, BASALT);
        for (y, w, h, c) in [
            (0., 0.275, 0.179, ASH),
            (0.179, 0.25, 0.043, BRONZE),
            (0.853, 0.237, 0.048, GILT),
            (0.901, 0.264, 0.126, ASH),
        ] {
            block(m, q + V::Y * y, w, h, w, c);
        }
        block(m, q + V::new(0., 0.269, 0.081), 0.151, 0.546, 0.012, VOID);
        sigil(m, q + V::new(0., 0.54, 0.09), seed);
    }
    block(m, V::new(0., 1.027, 0.066), 1.57, 0.106, 0.237, ASH);
    block(m, V::new(0., 1.136, 0.069), 1.61, 0.033, 0.24, BRONZE);
}

// Twin galleries frame a clear central aisle beneath the cutaway camera.
pub(super) fn arcades(m: &mut Mesh, p: V, w: f32, d: f32, house: u32) {
    let h = 1.27 + 0.18 * (w - 3.);
    for side in [-1., 1.] {
        let center = p + V::new(side * (w - 1.), 0.063, 1. - d);
        rect(m, center, 1.34, 2. * d - 2., BRONZE);
        rect(
            m,
            center + V::Y * 0.007,
            1.17,
            2. * d - 2.15,
            [0.06, 0.19, 0.21],
        );
        for i in 1..d as usize {
            let at = center + V::Z * (d - 2. * i as f32);
            block(m, at, 0.69, 0.24, 0.69, ASH);
            m.ring(
                (at + V::Y * 0.24).to_array(),
                0.29,
                0.24,
                h - 0.24,
                8,
                BASALT,
            );
            for y in [0.27, h - 0.12] {
                m.ring((at + V::Y * y).to_array(), 0.33, 0.33, 0.09, 8, GILT);
            }
            block(m, at + V::Y * h, 0.74, 0.15, 0.72, BRONZE);
            block(m, at + V::Y * (h + 0.15), 0.47, 0.12, 0.47, FIRE);
        }
        let crest = center + V::Z * (1.96 - d);
        block(m, crest, 1.21, h + 0.24, 0.16, BASALT);
        sigil(m, crest + V::new(0., 0.4, 0.1), house);
    }
}
// The retained basalt slab and steps are the same for the furnished cutaway
// and the district view. The back gallery and outdoor walls sit beyond it.
pub(super) fn foundation(m: &mut Mesh, p: V, w: f32, d: f32) {
    let fp = interior::home::footprint(w, d);
    let center = p + V::Z * (1. - d);
    block(m, center, w * 2. - 0.035, 0.057, d * 2. - 0.035, BASALT);
    let q = p + V::new(0., 0.057, fp.center);
    block(
        m,
        q,
        2. * fp.half.x + 0.074,
        0.026,
        2. * fp.half.z + 0.075,
        ASH,
    );
    let front = fp.center + fp.half.z;
    let walk = p + V::new((1. - w) * 0.5, 0.058, (front + 1.) * 0.5);
    block(m, walk, w - 0.48, 0.022, 0.98 - front, ASH);
    for sign in [-1., 1.] {
        block(
            m,
            walk + V::new(sign * (w - 0.547) * 0.5, 0.022, 0.),
            0.021,
            0.005,
            0.974 - front,
            BRONZE,
        );
    }
}

pub(super) fn home(m: &mut Mesh, p: V, id: Id, w: f32, d: f32) {
    let seed = u32::from(id) * 117;
    foundation(m, p, w, d);
    let fp = interior::home::footprint(w, d);
    let q = p + V::Y * 0.061;
    let rear = q + V::Z * (1.14 - 2. * d);
    block(m, rear, 1.93, 1.22, 0.21, BASALT);
    let start = m.0.len();
    gallery(m, false, seed);
    for v in &mut m.0[start..] {
        v[0] += rear.x;
        v[1] += rear.y;
        v[2] += rear.z + 0.12;
    }
    let textile = [
        [0.65, 0.064, 0.035],
        [0.019, 0.30, 0.31],
        [0.23, 0.085, 0.38],
    ][id as usize % 3];
    // Larger halls have a hearth to one side and a pantry opposite it.
    if w >= 2. {
        block(m, rear, w * 2. - 0.17, 1.19, 0.2, BASALT);
    }
    if w >= 2. && d >= 2. {
        let hearth = rear + V::new(w - 0.603, 0., 0.286);
        block(m, hearth, 0.812, 0.716, 0.41, ASH);
        block(m, hearth + V::Y * 0.712, 0.89, 0.118, 0.5, BRONZE);
        block(m, hearth + V::Z * 0.211, 0.544, 0.493, 0.048, VOID);
        block(m, hearth + V::Z * 0.27, 0.757, 0.085, 0.312, BASALT);
        for i in 0..5 {
            let flame = hearth + V::new((i as f32 - 2.) * 0.084, 0.085, 0.265);
            m.ring(
                flame.to_array(),
                0.082,
                0.,
                0.112 + noise(seed + i) * 0.253,
                5,
                FIRE,
            );
        }
        let pantry = rear + V::new(0.62 - w, 0., 0.235);
        block(m, pantry, 0.828, 0.97, 0.171, WOOD);
        for n in 0..3 {
            let shelf = pantry + V::new(0., 0.095 + n as f32 * 0.31, 0.117);
            block(m, shelf, 0.842, 0.049, 0.279, BRONZE);
            for i in 0..4 {
                let jar = shelf + V::new((i as f32 - 1.5) * 0.19, 0.05, 0.023);
                m.ring(
                    jar.to_array(),
                    0.077,
                    0.047,
                    0.121 + noise(seed + n * 4 + i) * 0.083,
                    6,
                    if i % 2 == 0 { PLASTER } else { textile },
                );
            }
        }
    }
    for row in 0..d as u32 {
        let t = q - V::Z * (2. * row as f32);
        for side in [-1., 1.] {
            let edge = t + V::X * (w - 0.08) * side;
            block(m, edge, 0.14, 0.31, 1.94, ASH);
            block(m, edge + V::Y * 0.31, 0.15, 0.035, 1.95, BRONZE);
            let post = edge + V::Z * 0.82;
            block(m, post, 0.16, 0.55, 0.18, BASALT);
            block(m, post + V::Y * 0.55, 0.14, 0.14, 0.14, FIRE);
            block(m, post + V::Y * 0.69, 0.16, 0.04, 0.16, GILT);
        }
    }
    // A single lived-in hall replaces the repeated dormitory painted onto
    // every tile. Keep the entry and its warm metal inlay on the same axis.
    let room = p + V::new(0., 0.086, fp.center);
    let (x, z) = (fp.half.x, fp.half.z);
    let entry = room + V::Z * (z - 0.382);
    rect(m, entry, 0.46, 0.61, GILT);
    rect(m, entry + V::Y * 0.004, 0.429, 0.575, textile);
    // The arched sill takes up the rear of a single-depth chamber.
    let back = room - V::Z * (z - if d < 2. { 0.759 } else { 0.435 });
    for side in [-1., 1.] {
        if d < 2. && side > 0. {
            continue;
        }
        let bed = back + V::X * side * (x - 0.316);
        block(m, bed, 0.37, 0.17, 0.724, WOOD);
        block(m, bed + V::Y * 0.17, 0.355, 0.045, 0.705, PLASTER);
        block(
            m,
            bed + V::new(0., 0.213, 0.097),
            0.362,
            0.042,
            0.482,
            textile,
        );
        block(
            m,
            bed + V::new(0., 0.211, -0.233),
            0.293,
            0.052,
            0.137,
            [0.97, 0.88, 0.68],
        );
        if d > 1. {
            // The outer sleeping screens leave the family passage open.
            let divider = room + V::new(side * (x - 0.235), 0., 1.235 - z);
            block(m, divider, 0.33, 0.13, 0.057, ASH);
            block(m, divider + V::Y * 0.13, 0.344, 0.021, 0.061, BRONZE);
        }
    }
    let large = w > 1. && d > 1.;
    let table = room
        + if large {
            V::new(x - 0.65, 0., z - 0.53)
        } else {
            V::new(0.464, 0., z - 0.196)
        };
    block(m, table, 0.106, 0.209, 0.106, WOOD);
    block(
        m,
        table + V::Y * 0.209,
        if large { 0.79 } else { 0.46 },
        0.039,
        if large { 0.32 } else { 0.247 },
        BRONZE,
    );
    block(m, table + V::Y * 0.248, 0.07, 0.103, 0.07, FIRE);
    // The low threshold leaves a visible route to the street.
    for side in [-1., 1.] {
        block(
            m,
            q + V::new(side * 0.61, 0., 0.9),
            0.5,
            0.145,
            0.15,
            BASALT,
        );
    }
}
#[test]
fn carved_rooms_fit_their_parcels() {
    for (w, d) in [(1., 1.), (2., 2.), (1., 3.), (3., 3.), (4., 4.)] {
        let mut m = Mesh::default();
        home(&mut m, V::ZERO, 417, w, d);
        assert!(m.0.iter().all(|v| v[0].abs() <= w
            && v[2] <= 1.
            && v[2] >= 1. - 2. * d
            && v.iter().all(|x| x.is_finite())));
        assert!(m.0.iter().any(|v| v[3] == FIRE[0]));
    }
}
