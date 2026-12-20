//! Road-oriented structures. The parcel transform rotates the entire local kit.
use super::*;
const GLASS: Color = [0.035, 0.12, 0.145];
const GLOW: Color = [1., 0.52, 0.088];
const OAK: Color = [0.122, 0.048, 0.024];

fn way(m: &mut Mesh, p: V, id: Id, k: Use, city: &City) {
    let stone = k == Stone;
    let connected = |dx: i32, dz: i32| {
        tile(i32::from(id % SIDE) + dx, i32::from(id % PLANE / SIDE) + dz)
            .and_then(|i| city.world.lots.get(&(i + floor(id) * PLANE)))
            .is_some_and(|lot| lot.kind.road())
    };
    // Encode the lit curb in the paving material. Keep junctions clear.
    let mut side = 0;
    if stone && ((id % SIDE) + (id % PLANE / SIDE)).is_multiple_of(3) {
        for (i, (dx, dz)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
            if connected(dx, dz) {
                continue;
            }
            side = i + 1;
            let q = p + V::new(dx as f32 * 0.81, 0.02, dz as f32 * 0.81);
            m.ring(q.to_array(), 0.13, 0.066, 0.28, 6, ROCK);
            m.ring((q + V::Y * 0.28).to_array(), 0.051, 0.034, 0.92, 6, OAK);
            m.ring((q + V::Y * 1.2).to_array(), 0.11, 0.15, 0.27, 6, GLOW);
            m.ring((q + V::Y * 1.47).to_array(), 0.2, 0., 0.19, 6, SLATE);
            break;
        }
    }
    let ink = |value| [17. + side as f32 * 0.1, value, if stone { 1. } else { 0. }];
    rect(m, p, 2., 2., ink(1.));
    for s in [-1., 1.] {
        for x_edge in [false, true] {
            let (x, z) = if x_edge { (s as i32, 0) } else { (0, s as i32) };
            if connected(x, z) {
                continue;
            }
            let outward = if x_edge { V::X } else { V::Z } * s;
            let along = if x_edge { V::Z } else { V::X };
            let strip = |m: &mut Mesh, t: f32, h: f32, width: f32, c| {
                let q = p + outward * t + V::Y * h;
                if x_edge {
                    rect(m, q, width, 2., c)
                } else {
                    rect(m, q, 2., width, c)
                }
            };
            strip(m, 0.91, 0.004, 0.18, ink(0.72));
            if stone {
                for i in 0..5 {
                    let q = p + outward * 0.91 + along * (i as f32 * 0.4 - 0.8) + V::Y * 0.017;
                    let c = [0.52, 0.436, 0.355].map(|v| v * (0.90 + 0.26 * noise(id as u32 + i)));
                    if x_edge {
                        rect(m, q, 0.15, 0.383, c)
                    } else {
                        rect(m, q, 0.383, 0.15, c)
                    }
                }
            } else {
                strip(m, 0.48, 0.009, 0.113, ink(0.8));
                strip(m, 0.97, 0.015, 0.058, [0.38, 0.35, 0.13]);
            }
        }
    }
}

pub(super) fn build(m: &mut Mesh, p: V, l: Lot, id: Id, (w, d): (f32, f32), city: &City) {
    let k = l.kind;
    if k.road() {
        way(m, p, id, k, city);
        return;
    }
    if l.built() {
        grounds::draw(m, p, k, id, w, d);
        return;
    }
    let center = p + V::Z * (1. - d);
    let accent = color(k);
    let base = if k.special() {
        [0.49, 0.37, 0.20]
    } else {
        [0.165, 0.31, 0.12]
    };
    let blend = |t: f32| std::array::from_fn(|i| base[i] + (accent[i] - base[i]) * t);
    rect(m, center, w * 2. - 0.036, d * 2. - 0.036, blend(0.28));
    for sign in [-1., 1.] {
        for a in [-0.45, 0.45] {
            rect(
                m,
                center + V::new(sign * (w - 0.07), 0.012, a * d),
                0.042,
                0.65 * d,
                blend(0.75),
            );
            rect(
                m,
                center + V::new(a * w, 0.012, sign * (d - 0.07)),
                0.65 * w,
                0.042,
                blend(0.75),
            )
        }
    }
    if l.progress == 0 {
        return;
    }
    let t = l.progress as f32;
    block(m, p, 1.47, 0.12, 1.28, ROCK);
    for x in [-0.70, 0.70] {
        for z in [-0.58, 0.58] {
            block(m, p + V::new(x, 0., z), 0.075, t * 0.194, 0.075, WOOD)
        }
    }
    if l.progress >= 3 {
        block(m, p, 1.36, (t - 2.) * 0.23, 1.13, PLASTER)
    }
    if l.progress >= 5 {
        block(m, p + V::Y * 0.91, 1.56, 0.062, 1.32, WOOD)
    }
}

// Thin decorative panels avoid four hidden faces for every trim and window.
fn face(m: &mut Mesh, q: V, u: V, v: V, c: Color) {
    quad(m, [q - u - v, q + u - v, q + u + v, q - u + v], c);
}
fn steep(m: &mut Mesh, p: V, h: f32, clay: Color, wall: Color) {
    let apex = p + V::Y * h;
    for s in [-1., 1.] {
        let end = p + V::Z * 0.66 * s;
        let x = V::X * 0.8;
        m.tri(
            (end - x).to_array(),
            (end + x).to_array(),
            (end + V::Y * h).to_array(),
            wall,
        );
        for side in [-1., 1.] {
            m.tri(
                (end + x * side).to_array(),
                (end + V::new(0.64 * side, h * 0.196, 0.)).to_array(),
                (end + V::Y * h).to_array(),
                wall,
            );
        }
        for j in [-1., 1.] {
            let r = end + V::Z * (0.012 * s) + V::X * (j * 0.31);
            face(
                m,
                r + V::Y * (0.18 * h),
                V::X * 0.022,
                V::Y * (0.18 * h),
                OAK,
            );
        }
        face(
            m,
            end + V::new(0., h * 0.41, s * 0.013),
            V::X * 0.045,
            V::Y * (h * 0.41),
            OAK,
        );
        let edge = p + V::X * (0.91 * s);
        let mid = p + V::new(0.64 * s, 0.196 * h, 0.);
        let run = V::Z * 0.79;
        for (a, b) in [(edge, mid), (mid, apex)] {
            quad(m, [a - run, a + run, b + run, b - run], clay);
            for z in [-1., 1.] {
                let f = a + run * z;
                let g = b + run * z;
                quad(m, [f, g, g - V::Y * 0.065, f - V::Y * 0.065], WOOD);
            }
        }
        face(m, edge - V::Y * 0.035, run, V::Y * 0.035, OAK);
    }
    block(m, apex - V::Y * 0.038, 0.12, 0.085, 1.67, WOOD)
}

// Projecting attic with its own pitched roof, flashing and mullion.
// Local X points down the slope and local Z follows the main ridge.
fn dormer(m: &mut Mesh, p: V, pitch: f32, side: f32, clay: Color, wall: Color) {
    let x = V::X * side;
    let sill = p + x * 0.67 + V::Z * 0.26 + V::Y * (0.147 * pitch);
    let edge = sill + V::Y * (pitch * 0.47);
    let peak = edge + V::Y * 0.216;
    for s in [-1., 1.] {
        let z = V::Z * s;
        let a = edge + z * 0.183;
        m.tri(edge.to_array(), a.to_array(), peak.to_array(), wall);
        quad(
            m,
            [
                a,
                a - x * 0.42,
                sill - x * 0.42 + z * 0.183,
                sill + z * 0.183,
            ],
            wall,
        );
        let fascia = edge + z * 0.227 + x * 0.052;
        let ridge = peak + x * 0.052;
        quad(
            m,
            [fascia, fascia - x * 0.583, ridge - x * 0.583, ridge],
            clay,
        );
        quad(
            m,
            [fascia, ridge, ridge - V::Y * 0.033, fascia - V::Y * 0.033],
            OAK,
        );
    }
    let q = (sill + edge) * 0.5;
    face(m, q, V::Z * 0.184, V::Y * pitch * 0.236, WOOD);
    face(m, q + x * 0.008, V::Z * 0.122, V::Y * pitch * 0.161, GLASS);
    face(
        m,
        q + x * 0.016,
        V::Z * 0.014,
        V::Y * pitch * 0.169,
        PLASTER,
    );
}

pub(super) fn cottage(m: &mut Mesh, p: V, k: Use, id: Id) {
    let key = hash(u32::from(id) + 172);
    let civic = matches!(k, Clinic | School);
    let tall = civic || k == Industry || key % 7 < 3;
    let y = if tall { 1.48 } else { 0.91 } + noise(key) * 0.15;
    let pitch = 0.65 + noise(key ^ 519) * 0.44;
    let style = match k {
        School => 3.,
        Clinic => 2.,
        Industry => 1.,
        _ if floor(id) == 1 => 1.,
        _ if floor(id) == 2 => 2.,
        _ => [0., 0., 1., 0., 4., 0., 4.][(key % 7) as usize],
    };
    let clay = [18., 0.78 + noise(key ^ 75) * 0.46, style];
    let wall = match k {
        Clinic => [0.95, 0.88, 0.68],
        School => [0.88, 0.58, 0.29],
        Industry => [0.52, 0.30, 0.17],
        _ => [
            PLASTER,
            [0.92, 0.77, 0.57],
            [0.79, 0.52, 0.29],
            [0.96, 0.69, 0.31],
        ][(key % 4) as usize],
    };
    block(m, p, 1.55, 0.15, 1.34, ROCK);
    block(m, p + V::Y * 0.15, 1.46, y - 0.15, 1.25, wall);
    if tall {
        block(m, p + V::Y * 0.77, 1.59, 0.085, 1.37, OAK);
        block(m, p + V::Y * 0.855, 1.55, y - 0.855, 1.32, wall);
    }
    steep(m, p + V::Y * y, pitch, clay, wall);
    if !civic && pitch > 0.74 {
        dormer(
            m,
            p + V::Y * y,
            pitch,
            if key % 2 == 1 { -1. } else { 1. },
            clay,
            wall,
        );
    }
    let shutters = [
        [0.03, 0.183, 0.162],
        [0.282, 0.075, 0.032],
        [0.04, 0.129, 0.236],
    ][(key % 3) as usize];
    for s in [-1., 1.] {
        for level in 0..=usize::from(tall) {
            let bottom = if level == 0 { 0.14 } else { 0.85 };
            let top = if level == 0 && tall { 0.77 } else { y };
            let z = if level == 0 { 0.63 } else { 0.667 };
            let f = p + V::new(0., (top + bottom) * 0.5, z * s);
            let up = V::Y * ((top - bottom) * 0.5);
            for x in [-0.706, -0.234, 0.234, 0.706] {
                face(m, f + V::X * x, V::X * 0.034, up, OAK)
            }
            face(m, f + up + V::Z * 0.008 * s, V::X * 0.78, V::Y * 0.041, OAK);
            for x in [-0.463, 0.463] {
                let q = f + V::new(x, 0., s * 0.007);
                face(m, q, V::X * 0.159, V::Y * 0.202, WOOD);
                face(m, q + V::Z * 0.007 * s, V::X * 0.115, V::Y * 0.157, GLASS);
                face(m, q + V::Z * 0.014 * s, V::X * 0.013, V::Y * 0.16, WOOD);
                face(m, q + V::Z * 0.014 * s, V::X * 0.121, V::Y * 0.014, WOOD);
            }
            let side = p + V::new((z + 0.114) * s, (top + bottom) * 0.5, 0.);
            for at in [-0.57, 0., 0.57] {
                face(m, side + V::Z * at, V::Z * 0.032, up, OAK)
            }
            for at in [-0.286, 0.286] {
                let q = side + V::Z * at;
                face(m, q, V::Z * 0.114, V::Y * 0.17, GLASS);
                face(m, q + V::X * (0.008 * s), V::Z * 0.117, V::Y * 0.013, WOOD);
                for a in [-1., 1.] {
                    face(
                        m,
                        q + V::Z * (a * 0.169),
                        V::Z * 0.048,
                        V::Y * 0.178,
                        shutters,
                    );
                }
                if level == 0 {
                    block(m, q - V::Y * 0.212, 0.12, 0.044, 0.355, ROCK);
                }
            }
        }
    }
    block(m, p + V::Z * 0.64, 0.374, 0.679, 0.07, OAK);
    block(m, p + V::Z * 0.78, 0.50, 0.089, 0.235, ROCK);
    block(m, p + V::new(0.11, 0.328, 0.69), 0.049, 0.044, 0.03, GLOW);
    if !civic {
        let lintel = p + V::new(0., 0.758, 0.642);
        for s in [-1., 1.] {
            let q = lintel + V::X * (0.276 * s);
            quad(
                m,
                [
                    q,
                    q + V::Z * 0.27 - V::Y * 0.091,
                    q + V::Z * 0.27 - V::Y * 0.132,
                    q - V::Y * 0.051,
                ],
                OAK,
            );
        }
        face(
            m,
            lintel + V::new(0., -0.045, 0.135),
            V::X * 0.302,
            V::new(0., -0.045, 0.135),
            clay,
        );
        face(
            m,
            lintel + V::new(0., -0.114, 0.27),
            V::X * 0.302,
            V::Y * 0.024,
            WOOD,
        );
    }
    let chimney = p + V::new(if key % 2 == 1 { 0.49 } else { -0.49 }, y, -0.23);
    let height = if k == Industry { 1.52 } else { pitch * 0.91 };
    block(m, chimney, 0.218, height, 0.219, ROCK);
    block(m, chimney + V::Y * height, 0.27, 0.092, 0.275, BRICK);
    if k == Industry {
        let forge = p + V::new(0.49, 0., 0.72);
        block(m, forge, 0.56, 0.63, 0.38, ROCK);
        block(m, forge + V::new(0., 0.12, 0.199), 0.34, 0.32, 0.032, GLOW)
    } else if civic {
        let q = p + V::new(0., y, 0.49);
        let height = if k == School { 1.31 } else { 0.84 };
        block(m, q, 0.63, height, 0.59, wall);
        let crest = q + V::new(0., height - 0.29, 0.31);
        if k == Clinic {
            block(m, crest, 0.44, 0.124, 0.06, [0.018, 0.29, 0.24]);
            block(
                m,
                crest - V::Y * 0.158,
                0.125,
                0.44,
                0.06,
                [0.018, 0.29, 0.24],
            )
        } else {
            block(m, crest - V::Y * 0.108, 0.31, 0.36, 0.06, OAK);
            m.ring(
                (crest + V::Z * 0.058).to_array(),
                0.126,
                0.051,
                0.178,
                8,
                GLOW,
            )
        }
        let top = q + V::Y * height;
        block(m, top, 0.739, 0.078, 0.723, WOOD);
        m.ring((top + V::Y * 0.076).to_array(), 0.53, 0.028, 0.67, 8, clay);
        m.ring((top + V::Y * 0.72).to_array(), 0.069, 0.014, 0.178, 6, GLOW)
    } else if tall {
        block(m, p + V::new(0., 0.78, 0.747), 1.15, 0.085, 0.234, WOOD);
        for x in [-0.46, 0.46] {
            block(
                m,
                p + V::new(x, 0.855, 0.748),
                0.21,
                0.103,
                0.133,
                [0.149, 0.4, 0.067],
            )
        }
    }
}
pub(super) fn stall(m: &mut Mesh, p: V, id: Id) {
    let stripe = [
        BRICK,
        [0.071, 0.27, 0.45],
        [0.63, 0.19, 0.06],
        [0.042, 0.36, 0.218],
    ][(hash(id.into()) % 4) as usize];
    for x in [-0.69, 0.69] {
        for z in [-0.43, 0.43] {
            block(m, p + V::new(x, 0., z), 0.057, 0.85, 0.057, WOOD)
        }
    }
    block(m, p + V::Z * 0.42, 1.48, 0.32, 0.41, WOOD);
    for i in 0..9 {
        let q = p + V::X * ((i as f32 - 4.) * 0.185);
        let c = if i % 2 == 0 { stripe } else { PLASTER };
        for s in [-1., 1.] {
            face(
                m,
                q + V::new(0., 0.982, s * 0.323),
                V::X * 0.093,
                V::new(0., -0.147, s * 0.323),
                c,
            )
        }
        face(
            m,
            q + V::new(0., 0.767, 0.646),
            V::X * 0.093,
            V::Y * 0.07,
            c,
        );
        m.ring(
            (q + V::new(0., 0.32, 0.4)).to_array(),
            0.09,
            0.055,
            0.149,
            5,
            [BRICK, GLOW, [0.23, 0.51, 0.055]][i / 3],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn junctions_remove_curbs_on_connected_edges_only() {
        let mut c = City::new(46, [10; 5]);
        let i = tile(3, 3).unwrap();
        c.edit(i, i, Stone);
        let road = |city: &City| {
            let mut m = Mesh::default();
            way(&mut m, V::ZERO, i, Stone, city);
            m.0.len()
        };
        let full = road(&c);
        c.edit(i + 1, i + 1, Road);
        let joined = road(&c);
        assert!(full > joined);
        for j in adjacent(i) {
            c.edit(j, j, Stone);
        }
        assert_eq!(road(&c), 6);
    }
    #[test]
    fn homes_use_seeded_silhouettes_and_tagged_tile() {
        let mut variants = std::collections::BTreeSet::new();
        for i in 0..24 {
            let mut m = Mesh::default();
            cottage(&mut m, V::ZERO, Homes, i);
            assert!(m.0.iter().all(|v| v[0].abs() < 1. && v[2].abs() < 1.));
            assert!(m.0.len() < 1500);
            let tile = m.0.iter().find(|v| v[3] == 18.).unwrap();
            variants.insert(tile[5] as u8);
        }
        assert!(variants.len() >= 3);
    }
}
