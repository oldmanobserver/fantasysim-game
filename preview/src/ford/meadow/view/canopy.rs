//! Living bridges, suspended flower clusters and the forest below.
//! Only the active canopy owns these meshes. The simulation and terrain ids
//! keep the same picking plane used by surface roads.
use super::*;
use std::f32::consts::TAU;

const BARK: Color = [0.247, 0.097, 0.042];
const GOLD: Color = [0.93, 0.526, 0.121];
const IVORY: Color = [0.94, 0.752, 0.455];
const FLOOR: f32 = -11.18;

fn radial(angle: f32) -> V {
    let (x, z) = angle.sin_cos();
    V::new(x, 0., z)
}

// Branch sections keep the same angular frame through the bend. This
// avoids cracks where a heavy trunk divides into smaller limbs.
pub(super) fn limb(m: &mut Mesh, path: &[(V, f32)], n: usize, seed: u32) {
    for segment in path.windows(2) {
        let (a, r) = segment[0];
        let (b, s) = segment[1];
        let offset = |i: usize| {
            let j = (i % n) as u32;
            let angle = TAU * j as f32 / n as f32;
            radial(angle) * (0.82 + noise(seed + j) * 0.34)
        };
        for k in 0..n {
            let u = offset(k);
            let v = offset(k + 1);
            let c = BARK.map(|f| f * (0.66 + 0.58 * noise(seed + k as u32 + 52)));
            quad(m, [a + u * r, a + v * r, b + v * s, b + u * s], c);
        }
    }
}

pub(super) fn leaves(m: &mut Mesh, p: V, r: f32, seed: u32, hue: f32) {
    let top = (p + V::Y * r * 0.76).to_array();
    let bottom = (p - V::Y * r * 0.69).to_array();
    let pair = |j: u32| {
        let t = TAU * (j % 5) as f32 / 5. + noise(seed) * 4.;
        let b = 0.69 + 0.47 * noise(seed + j % 5);
        (
            (p + (radial(t) * b - V::Y * 0.16) * r).to_array(),
            (p + (radial(t + 0.55) * 0.75 + V::Y * (0.48 * b)) * r).to_array(),
        )
    };
    for j in 0..5u32 {
        let (a, b) = pair(j);
        let (c, d) = pair(j + 1);
        m.tri(a, bottom, c, [15., 0.58, hue]);
        m.tri(a, c, b, [15., 0.84, hue]);
        m.tri(b, c, d, [15., 1.03, hue]);
        m.tri(b, d, top, [15., 1.19, hue]);
    }
}

pub(super) fn flowers(m: &mut Mesh, p: V, seed: u32) {
    let q = p + V::Y * (0.115 + noise(seed) * 0.087);
    foliage::spray(m, q, 0.219, 2., 1.19, seed);
    let tint = [
        [0.45, 0.123, 0.67],
        [1., 0.36, 0.53],
        [0.86, 0.617, 1.],
        [0.93, 0.65, 0.128],
    ][(hash(seed) % 4) as usize];
    for i in 0..5 {
        let dir = radial(i as f32 * 2.4 + noise(seed));
        let center = q + V::Y * (0.083 + 0.129 * noise(seed + 47 + i)) + dir * 0.126;
        let petal = |k: f32| center + radial(k * TAU / 5.) * 0.071 + V::Y * 0.033;
        for k in 0..5 {
            let a = petal(k as f32);
            let b = petal(k as f32 + 1.);
            let tip = (a + b) * 0.5;
            let tip = tip + (tip - center) * 0.37;
            let c = tint.map(|v| v * (0.71 + noise(seed + k) * 0.55));
            quad(m, [center, a, tip, b], c);
        }
    }
}

#[test]
fn blossom_beds_fit_between_paths() {
    for seed in 0..48 {
        let mut m = Mesh::default();
        flowers(&mut m, V::ZERO, seed);
        assert!(
            m.0.len() < 240
                && m.0
                    .iter()
                    .all(|v| v[0].abs() < 0.35 && v[2].abs() < 0.35 && v[1] < 0.5)
        );
    }
}

fn wisteria(m: &mut Mesh, p: V, tangent: V, seed: u32) {
    for k in 0..4 {
        let q = p + tangent * ((k as f32 - 1.5) * 0.126);
        leaves(m, q, 0.176 + noise(seed + k) * 0.093, seed + k, 2.);
        let length = 0.48 + noise(seed + 94 + k) * 0.72;
        for j in 0..4 {
            let t = j as f32 * 0.25;
            let a = q - V::Y * t * length + tangent * 0.036 * (j as f32 * 3.).cos();
            let tint = [
                [0.293, 0.076, 0.425],
                [0.464, 0.14, 0.642],
                [0.729, 0.33, 0.882],
                [0.935, 0.621, 0.912],
            ][j];
            m.ring(
                (a - V::Y * (length * 0.31)).to_array(),
                0.023 * (1. - t),
                0.104 - 0.083 * t,
                length * 0.32,
                5,
                tint,
            );
        }
    }
}

fn railing(m: &mut Mesh, p: V, out: V, seed: u32, detail: bool) {
    let tangent = out.cross(V::Y);
    let edge = p + out * 0.941;
    let band = |m: &mut Mesh, y: f32, h: f32, half: f32, c: Color| {
        block(
            m,
            edge + V::Y * y,
            if out.x == 0. { 2. } else { half * 2. },
            h,
            if out.z == 0. { 2. } else { half * 2. },
            c,
        )
    };
    band(m, -0.254, 0.251, 0.081, BARK);
    band(m, 0., 0.054, 0.083, IVORY);
    band(m, 0.405, 0.058, 0.052, GOLD);
    if !detail {
        block(m, edge, 0.1, 0.423, 0.1, IVORY);
        return;
    }
    for t in [-0.94, 0., 0.94] {
        let post = edge + tangent * t;
        m.ring(post.to_array(), 0.093, 0.056, 0.49, 6, IVORY);
        m.ring((post + V::Y * 0.49).to_array(), 0.093, 0., 0.182, 6, GOLD);
    }
    for side in [-1., 1.] {
        let root = edge + side * 0.47 * tangent;
        let at = |i: u32| {
            let (s, c) = (i as f32 * std::f32::consts::PI / 8.).sin_cos();
            root + tangent * (c * 0.46) + V::Y * (0.042 + s * 0.374)
        };
        for i in 0..8 {
            let (a, b) = (at(i), at(i + 1));
            let normal = (b - a).cross(out).normalize() * 0.025;
            quad(m, [a - normal, b - normal, b + normal, a + normal], GOLD);
            quad(
                m,
                [
                    a - out * 0.026,
                    b - out * 0.026,
                    b + out * 0.026,
                    a + out * 0.026,
                ],
                IVORY,
            );
        }
    }
    if seed % 5 < 2 {
        wisteria(m, edge + out * 0.167 - V::Y * 0.017, tangent, seed);
    }
}

fn support(m: &mut Mesh, p: V, seed: u32, detail: bool) {
    let root = V::new(p.x, FLOOR, p.z);
    let dir = radial(noise(seed) * TAU);
    let split = p - V::Y * 3.88 - dir * 0.57;
    limb(
        m,
        &[
            (root, 1.35),
            (root + V::Y * 3.6 + dir * 0.54, 0.874),
            (split, 0.61),
            (p - V::Y * 0.044, 0.46),
        ],
        if detail { 9 } else { 5 },
        seed,
    );
    if !detail {
        return;
    }
    for i in 0..3 {
        let axis = radial(i as f32 * TAU / 3. + noise(seed) * TAU);
        let cap = p + axis * 1.42 - V::Y * 0.116;
        limb(
            m,
            &[
                (split, 0.44),
                (split + axis * 1.42 + V::Y * 1.79, 0.32),
                (cap, 0.195),
            ],
            5,
            seed + 13 * i,
        );
        leaves(m, cap - V::Y * 0.69, 0.83, seed + i, 1.);
    }
}

// A branching shade tree in a deep rear garden. Keep the point of
// attachment and outermost flowers within the parcel, even on narrow sites.
pub(super) fn garden_tree(m: &mut Mesh, p: V, seed: u32) {
    let h = 2.57 + noise(seed) * 1.78;
    let fork = p + V::new(0.105, h * 0.54, 0.);
    let top = p + V::new(-0.095, h, 0.);
    limb(m, &[(p, 0.29), (fork, 0.173), (top, 0.065)], 6, seed);
    for i in 0..4 {
        let axis = radial(i as f32 * 1.571 + noise(seed) * 5.);
        let tip = p + axis * 0.49 + V::Y * h * (0.73 + noise(seed + i) * 0.26);
        limb(m, &[(fork, 0.082), (tip, 0.041)], 4, seed + i);
        leaves(m, tip, 0.415, seed + i, 1.);
    }
    leaves(m, top, 0.697, seed + 9, 2.);
}

// Ring balconies on the surrounding old growth are scenery. Deck supports
// and playable landing access remain entirely owned by the city.
fn lookout(m: &mut Mesh, p: V, seed: u32) {
    m.ring(p.to_array(), 1.19, 2.37, 0.58, 14, BARK);
    let lip = p + V::Y * 0.574;
    m.ring(lip.to_array(), 2.39, 2.407, 0.097, 14, GOLD);
    for i in 0..14 {
        let a = radial(TAU * i as f32 / 14.);
        let b = radial(TAU * (i + 1) as f32 / 14.);
        let q = lip + V::Y * 0.096;
        m.tri(
            q.to_array(),
            (q + a * 2.402).to_array(),
            (q + b * 2.402).to_array(),
            IVORY,
        );
        m.ring((q + a * 2.32).to_array(), 0.053, 0.032, 0.424, 4, GOLD);
        let x = q + V::Y * 0.403 + a * 2.32;
        let y = q + V::Y * 0.403 + b * 2.32;
        quad(m, [x, y, y + V::Y * 0.056, x + V::Y * 0.056], GOLD);
        if i % 5 == 0 {
            wisteria(m, lip + a * 2.385, V::Y.cross(a), seed + i);
        }
    }
}

fn giant(m: &mut Mesh, p: V, h: f32, seed: u32) {
    let lean = radial(noise(seed + 3) * TAU);
    let knee = p + lean * (h * 0.093) + V::Y * h * 0.32;
    let fork = p - lean * (h * 0.045) + V::Y * h * 0.59;
    let tip = p + lean * (h * 0.092) + V::Y * h;
    limb(
        m,
        &[
            (p, h * 0.208),
            (knee, h * 0.113),
            (fork, h * 0.074),
            (tip, h * 0.029),
        ],
        9,
        seed,
    );
    if h > 12. && seed.is_multiple_of(3) {
        lookout(m, fork + V::Y * 0.37, seed);
    }
    let hue = if seed % 3 == 1 { 1. } else { 2. };
    for j in 0u32..5 {
        let axis = radial(j as f32 * 2.4 + noise(seed + 29) * TAU);
        let start = if j.is_multiple_of(2) { knee } else { fork };
        let bend = start + (axis * 0.19 + V::Y * 0.142) * h;
        let end = bend + (axis * 0.074 + V::Y * (0.14 + noise(seed + j) * 0.12)) * h;
        limb(
            m,
            &[(start, h * 0.066), (bend, h * 0.042), (end, h * 0.018)],
            5,
            seed + j,
        );
        leaves(
            m,
            end,
            h * (0.13 + noise(seed + j + 31) * 0.065),
            seed + j,
            hue,
        );
        leaves(m, end + axis * h * 0.12, h * 0.097, seed + j + 2, 1.);
        leaves(m, bend - V::Y * h * 0.021, h * 0.132, seed + j + 3, 2.);
    }
    leaves(m, tip, h * 0.187, seed + 11, hue);
}

pub(super) fn draw(g: &Meadow, m: &mut Mesh) {
    let st = &g.city.world.strata;
    let deck = 2 * PLANE..3 * PLANE;
    let count = st.terrain.range(deck.clone()).count();
    let detailed = count < 640;
    for &id in st.terrain.range(deck) {
        let p = point(id) - V::Y * 0.033;
        if dedicated(g, id) {
            if g.city.root(id) == id {
                let cells = g.city.property(id);
                let center = (point(cells[0]) + point(*cells.last().unwrap())) * 0.5;
                support(m, center, id.into(), count < 1600);
            }
            continue;
        }
        let occupied = g.city.world.lots.get(&id);
        let home = occupied.is_some_and(|l| l.kind == Homes && l.built());
        if st.supports.contains(&id) || home {
            support(m, p, id.into(), count < 1600)
        }
        if home || occupied.is_some_and(|l| l.kind.road()) {
            continue;
        }
        for out in [V::X, -V::X, V::Z, -V::Z] {
            let x = i32::from(id % SIDE) + out.x as i32;
            let z = i32::from((id % PLANE) / SIDE) + out.z as i32;
            if tile(x, z).is_some_and(|i| st.terrain.contains(&(2 * PLANE + i))) {
                continue;
            }
            let seed = hash(id as u32 + if out.x == 0. { 312 } else { 213 }) % 100000;
            railing(m, p, out, seed, detailed);
        }
    }
    // Use a sparse, seeded grid. A generous clear ring around any landing
    // or deck lowers the crowns underneath the playable plane.
    for row in 0..23 {
        for col in 0..23 {
            let seed = hash(g.city.world.seed.wrapping_add(row * 23 + col)) % 100000;
            let x = col * 6 + seed % 3;
            let z = row * 6 + seed / 7 % 3;
            let px = x as i32 - 4;
            let pz = z as i32 - 4;
            let center = V::new(px as f32 * 2. - 123., FLOOR, pz as f32 * 2. - 123.);
            let mut clear = true;
            for dz in -6..=6 {
                if (-6..=6).any(|dx| {
                    tile(px + dx, pz + dz).is_some_and(|i| st.terrain.contains(&(i + 2 * PLANE)))
                }) {
                    clear = false;
                    break;
                }
            }
            let h = if clear {
                14.5 + noise(seed + 3) * 9.5
            } else {
                7.4 + noise(seed + 6) * 2.32
            };
            if !tile(px, pz)
                .is_some_and(|id| g.city.world.lots.contains_key(&id) || st.trees.contains(&id))
            {
                giant(m, center, h, seed);
            }
            for j in 0..6 {
                let axis = radial(j as f32 * 2.4 + noise(seed) * TAU);
                let q = center
                    + axis * (3. + noise(seed + j + 60) * 3.)
                    + V::Y * (2.4 + noise(seed + j + 9) * 2.);
                m.ring([q.x, FLOOR, q.z], 0.54, 0.26, q.y - FLOOR, 5, BARK);
                leaves(
                    m,
                    q,
                    1.58 + noise(seed + j) * 1.61,
                    seed + j,
                    if j == 0 { 1. } else { 2. },
                );
            }
        }
    }
}

#[test]
fn canopy_rail_and_support_bounds() {
    let mut m = Mesh::default();
    railing(&mut m, V::ZERO, V::X, 10, true);
    assert!(m
        .0
        .iter()
        .all(|v| v[0] > 0.79 && v[0] < 1.5 && v[2].abs() <= 1.1 && v[1] < 0.71));
    let mut tree = Mesh::default();
    support(&mut tree, V::ZERO, 456, true);
    assert!(tree.0.iter().all(|v| v[1] < 0.01 && v[1] >= FLOOR));
    assert!(m.0.len() + tree.0.len() < 2200);
}
