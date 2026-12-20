//! The chamber follows real excavations, leaving survey markers and paths clear.
use super::*;
use crate::actors::rod;
use std::f32::consts::{PI, TAU};
const GILT: Color = [0.97, 0.493, 0.094];
const COPPER: Color = [0.55, 0.148, 0.033];
const BRONZE: Color = [0.25, 0.077, 0.024];
const IRON: Color = [0.104, 0.083, 0.133];
const ASH: Color = [0.263, 0.223, 0.316];
const LAMP: Color = [1., 0.52, 0.088];
const AETHER: Color = [0.011, 0.99, 0.982];

fn geode(m: &mut Mesh, p: V, k: u32, scale: f32) {
    for i in 0..5 {
        let (s, c) = (2.4 * i as f32 + noise(k) * PI).sin_cos();
        let axis = V::new(s, 0., c);
        let r = scale * (0.074 + noise(k + i) * 0.078);
        let a = p + axis * scale * if i == 0 { 0. } else { 0.184 };
        let b = a
            + axis * scale * if i == 0 { 0. } else { 0.168 }
            + V::Y
                * scale
                * if i == 0 {
                    0.762
                } else {
                    0.25 + 0.29 * noise(k + i)
                };
        let tip = b + (b - a) * 0.27;
        let facet = |j: usize| {
            let (s, c) = (TAU * j as f32 / 5.).sin_cos();
            V::new(s, 0., c) * r
        };
        for j in 0..5 {
            let l = facet(j);
            let h = facet(j + 1);
            let c = match j {
                0 => AETHER,
                1 | 4 => [0.018, 0.69, 0.745],
                _ => [0.042, 0.241, 0.43],
            };
            quad(m, [a + l, a + h, b + h, b + l], c);
            m.tri(
                (b + l).to_array(),
                (b + h).to_array(),
                tip.to_array(),
                if j % 2 == 0 {
                    AETHER
                } else {
                    [0.388, 0.939, 1.]
                },
            );
        }
    }
}

fn lift(m: &mut Mesh, p: V, open: bool) {
    let lamp = if open { LAMP } else { BRICK };
    // Compass-oriented wheel, with upright clearance for the two independent gates.
    for s in [-1., 1.] {
        let pier = p + V::new(s * 0.763, 0., -0.637);
        block(m, pier, 0.34, 0.39, 0.46, ASH);
        block(m, pier + V::Y * 0.39, 0.237, 2.94, 0.312, IRON);
        for h in [0.34, 0.59, 1.37, 2.73, 3.18] {
            block(m, pier + V::Y * h, 0.33, 0.087, 0.424, GILT);
            block(m, pier + V::Y * (h + 0.082), 0.31, 0.094, 0.408, BRONZE);
        }
        block(m, pier + V::new(0., 0.76, 0.17), 0.112, 0.36, 0.085, lamp);
        let chain = p + V::new(s * 0.463, 0.299, -0.56);
        rod(m, chain, chain + V::Y * 3.04, 0.032, 0.031, GILT);
        rod(
            m,
            pier + V::Y * 1.46,
            p + V::new(0., 2.571, -0.633),
            0.091,
            0.091,
            COPPER,
        );
        roof(m, pier + V::Y * 3.32, 0.374, 0.405, 0.244, COPPER);
    }
    for y in [1.441, 3.072] {
        block(m, p + V::new(0., y, -0.642), 1.74, 0.184, 0.236, BRONZE);
        block(
            m,
            p + V::new(0., y + 0.149, -0.64),
            1.807,
            0.052,
            0.301,
            GILT,
        );
    }
    let hub = p + V::new(0., 2.46, -0.09);
    let rim = |i: usize, r: f32| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        hub + V::new(s * r, c * r, 0.)
    };
    for i in 0..24 {
        let a = rim(i, 0.82);
        let b = rim(i + 1, 0.82);
        let edge = if i % 3 == 0 { GILT } else { COPPER };
        rod(m, a, b, 0.112, 0.112, edge);
        rod(m, a + V::Z * 0.106, b + V::Z * 0.106, 0.023, 0.023, GILT);
        if i % 3 == 0 {
            rod(m, hub, a, 0.102, 0.067, BRONZE);
            rod(
                m,
                hub + V::Z * 0.093,
                a + V::Z * 0.095,
                0.028,
                0.014,
                COPPER,
            );
            rod(m, a + V::Z * 0.105, a + V::Z * 0.171, 0.049, 0.046, GILT);
        }
        if i % 2 == 0 {
            rod(m, rim(i, 0.88), rim(i, 0.945), 0.065, 0.057, IRON);
        }
    }
    for (z, r, c) in [
        (-0.61, 0.16, IRON),
        (0., 0.287, GILT),
        (0.111, 0.227, BRONZE),
        (0.194, 0.151, GILT),
        (0.247, 0.084, lamp),
    ] {
        rod(
            m,
            hub + V::Z * z,
            hub + V::Z * if z < 0. { 0. } else { z + 0.096 },
            r,
            r * 0.94,
            c,
        );
    }
}

// The arcade is recessed in the northern cut, with one arch per cell.
fn arch(m: &mut Mesh, p: V, seed: u32) {
    let center = p + V::new(0., 1.015, 0.765);
    block(
        m,
        p + V::Z * 0.495,
        1.99,
        2.352,
        0.381,
        [0.025, 0.023, 0.054],
    );
    for sign in [-1., 1.] {
        let col = p + V::new(sign * 0.836, 0., 0.763);
        block(m, col, 0.313, 1.208, 0.414, ASH);
        for y in [0.064, 0.819, 1.01] {
            block(
                m,
                col + V::Y * y,
                0.332,
                0.085,
                0.437,
                if y > 0.9 { GILT } else { IRON },
            )
        }
    }
    let at = |i: usize, r: f32| {
        let (s, c) = (PI * i as f32 / 12.).sin_cos();
        center + V::new(c * r, s * r * 1.182, 0.)
    };
    for i in 0..12 {
        let a = at(i, 0.67);
        let b = at(i + 1, 0.67);
        let v = V::Z * 0.171;
        quad(m, [a - v, b - v, b + v, a + v], IRON);
        quad(
            m,
            [a + v, at(i, 0.974) + v, at(i + 1, 0.974) + v, b + v],
            if i % 2 == 0 {
                ASH
            } else {
                [0.194, 0.153, 0.215]
            },
        );
        let lip = v + V::Z * 0.008;
        quad(
            m,
            [a + lip, at(i, 0.71) + lip, at(i + 1, 0.71) + lip, b + lip],
            COPPER,
        );
    }
    let cap = p + V::new(0., 2.123, 0.659);
    block(m, cap, 1.99, 0.257, 0.658, ASH);
    block(m, cap + V::Y * 0.156, 1.996, 0.064, 0.674, GILT);
    if seed.is_multiple_of(4) {
        geode(m, p + V::Z * 0.776, seed, 0.573);
    } else {
        block(m, center - V::Y * 0.319, 0.097, 0.486, 0.094, LAMP);
    }
}
// The north wall steps back above the existing arcade. Reserve the front
// of the cut for a lit foundry walk. Never claim a playable cell.
fn gallery(m: &mut Mesh, p: V, id: Id) {
    let base = p + V::new(0., 2.37, 0.42);
    let seed = u32::from(id) * 73;
    let level = i32::from(id % SIDE) % 6;
    let h = 1.12 + noise(seed) * 0.47;
    block(m, base, 2., 0.14, 1.12, ROCK);
    block(m, base + V::new(0., 0.08, 0.56), 2., 0.04, 0.03, GILT);
    if level == 0 || level == 3 {
        geode(m, base + V::new(-0.48, 0.14, 0.21), seed, 0.78);
        // Twin buttresses carry the elevated line of lanterns.
        for s in [-1., 1.] {
            let post = base + V::new(0.81 * s, 0.14, 0.24);
            block(m, post, 0.18, 1.91, 0.21, ROCK);
            for y in [0.26, 1.74] {
                block(m, post + V::Y * y, 0.24, 0.085, 0.27, GILT);
            }
            block(m, post + V::Y * 1.91, 0.13, 0.29, 0.14, LAMP);
        }
    } else {
        let q = base - V::Z * 0.34;
        block(m, q, 1.68, h, 0.81, ROCK);
        for i in -2..=2 {
            let a = q + V::new(i as f32 * 0.309, 0.42, 0.412);
            block(m, a, 0.214, 0.49, 0.057, IRON);
            block(m, a + V::new(0., 0.052, 0.032), 0.151, 0.383, 0.031, LAMP);
            block(m, a + V::Z * 0.051, 0.024, 0.49, 0.016, BRONZE);
        }
        let roof = q + V::Y * h;
        block(m, roof, 1.85, 0.103, 1.02, GILT);
        for sign in [-1., 1.] {
            let a = roof + V::new(0.925 * sign, 0.09, 0.51);
            let b = roof + V::new(0., 0.73, 0.51);
            quad(m, [a, b, b - V::Z, a - V::Z], [18., 0.85, 0.]);
            m.tri(
                a.to_array(),
                b.to_array(),
                (roof + V::new(0., 0.09, 0.51)).to_array(),
                BRONZE,
            );
        }
        let stack = roof + V::new(-0.49, 0.21, 0.12);
        m.ring(stack.to_array(), 0.158, 0.119, 1.09, 8, COPPER);
        m.ring(
            (stack + V::Y * 1.27).to_array(),
            0.174,
            0.174,
            0.116,
            8,
            GILT,
        );
    }
    for x in [-0.84, 0., 0.84] {
        block(m, base + V::new(x, 0.14, 0.49), 0.09, 0.31, 0.09, BRONZE);
    }
    block(m, base + V::new(0., 0.43, 0.49), 2., 0.057, 0.074, GILT);
}

#[test]
fn foundry_walk_stays_above_its_arch() {
    for id in PLANE..PLANE + 6 {
        let mut m = Mesh::default();
        gallery(&mut m, V::ZERO, id);
        assert!(m
            .0
            .iter()
            .all(|v| v[0].abs() <= 1. && v[2].abs() <= 1. && v[1] >= 2.37));
    }
}

fn rock(m: &mut Mesh, p: V, h: f32, seed: u32) {
    let axis = |i: usize| {
        let (s, c) = (TAU * i as f32 / 8. + 0.397).sin_cos();
        V::new(s, 0., c) * (0.963 + noise(seed + (i % 8) as u32) * 0.114)
    };
    let edge = |i: usize| {
        p + axis(i) * 0.83 + V::Y * h * (0.68 + 0.204 * noise(seed + 19 + (i % 8) as u32))
    };
    let top = p + V::new(
        noise(seed) * 0.54 - 0.27,
        h,
        noise(seed + 78) * 0.498 - 0.25,
    );
    for i in 0..8 {
        let a = p + axis(i);
        let b = p + axis(i + 1);
        let c = edge(i + 1);
        let d = edge(i);
        let tint = 0.46 + 0.652 * noise(seed + i as u32);
        let shade = [0.122 * tint, 0.101 * tint, 0.202 * tint];
        quad(m, [a, b, c, d], shade);
        m.tri(
            d.to_array(),
            c.to_array(),
            top.to_array(),
            shade.map(|f| f * 1.36),
        );
    }
}

pub(super) fn draw(g: &Meadow, m: &mut Mesh) {
    if g.layer != 1 {
        return;
    }
    let st = &g.city.world.strata;
    let undug = |i: Id| !st.terrain.contains(&i);
    for &id in st.lifts.range(PLANE..2 * PLANE) {
        lift(m, point(id), !st.closed_lifts.contains(&id));
    }
    // Grade the north cut in three steps. The south lip stays low so the
    // normal approach can see the floor all the way to the survey boundary.
    let mut shelves = std::collections::BTreeMap::new();
    for &id in st.terrain.range(PLANE..2 * PLANE) {
        for n in adjacent(id).filter(|&n| undug(n)) {
            let diff = point(n) - point(id);
            let rank = if diff.z < 0. {
                3
            } else if diff.z == 0. {
                2
            } else {
                1
            };
            shelves
                .entry(n)
                .and_modify(|v: &mut u8| *v = (*v).max(rank))
                .or_insert(rank);
        }
    }
    for (&id, &rank) in &shelves {
        let seed = id as u32 * 333;
        let p = point(id) - V::Y * 0.061;
        if rank == 3 {
            arch(m, p, seed);
            rock(m, p - V::Z * 0.24, 2.31, seed);
            gallery(m, p, id);
            for step in 1..=3 {
                let Some(b) = id.checked_sub(step * SIDE).filter(|&n| n >= PLANE) else {
                    break;
                };
                if !undug(b) || shelves.contains_key(&b) {
                    break;
                }
                let k = b as u32 * 423;
                let q = point(b) - V::Y * 0.09;
                let h = 3.7 + f32::from(step) * (1.04 + noise(k) * 2.45);
                rock(m, q, h, k);
                if step == 1 && b.is_multiple_of(4) {
                    let col = q + V::Y * 2.732;
                    m.ring(col.to_array(), 0.946, 0.725, 6.5, 8, ASH);
                    for y in [0.31, 0.57, 3.7, 5.944, 6.19] {
                        m.ring((col + V::Y * y).to_array(), 0.994, 0.992, 0.147, 8, GILT);
                    }
                }
            }
        } else {
            rock(
                m,
                p,
                if rank == 2 {
                    0.811 + noise(seed) * 1.361
                } else {
                    0.144 + noise(seed) * 0.231
                },
                seed,
            );
        }
        let q = if rank == 3 {
            V::new(-0.459, 2.372, 0.66)
        } else if rank == 2 {
            V::new(0., 0.513, 0.66)
        } else {
            V::new(0., 0.163, 0.)
        };
        if !id.is_multiple_of(3) {
            geode(m, p + q, seed, if rank == 1 { 0.518 } else { 0.913 });
        }
    }
}

#[test]
fn flywheel_keeps_adjoining_tiles_clear() {
    for open in [true, false] {
        let mut m = Mesh::default();
        lift(&mut m, V::ZERO, open);
        assert!(m
            .0
            .iter()
            .all(|v| v[0].abs() <= 1. && v[1] >= 0. && v[2].abs() <= 1.));
    }
}
