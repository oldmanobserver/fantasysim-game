//! Camera-local horizontal slices. Addresses stay canonical at the wrapping edge.
use super::super::valley::{block, rect, roof};
use super::*;
use crate::actors::rod;
use observer_sim::heights::*;

type Dye = [f32; 3];
const OAK: Dye = [0.27, 0.116, 0.045];
const BEAM: Dye = [0.115, 0.045, 0.025];
const SUN: Dye = [1., 0.68, 0.069];
const CREAM: Dye = [0.99, 0.8, 0.47];
const MINT: Dye = [0.03, 0.83, 0.54];
const TEAL: Dye = [0.028, 0.26, 0.28];
const RUST: Dye = [0.72, 0.105, 0.031];
const IRON: Dye = [0.073, 0.082, 0.12];

fn local(id: Id, center: Id) -> V {
    let dx = (i32::from(id % SIDE) - i32::from(center % SIDE) + 62).rem_euclid(124) - 62;
    let mut p = point(id);
    p.x = point(center).x + 2. * dx as f32;
    p
}
fn ring(m: &mut Mesh, p: V, r: f32, t: f32, h: f32, c: Dye) {
    m.ring(p.to_array(), r, t, h, 8, c)
}
pub(super) fn planks(m: &mut Mesh, p: V) {
    block(m, p - V::Y * 0.19, 1.99, 0.14, 1.99, BEAM);
    for i in 0..6 {
        block(
            m,
            p + V::new(0., -0.05, (i as f32 - 2.5) / 3.),
            1.98,
            0.05,
            0.32,
            if i % 2 == 0 {
                [0.61, 0.33, 0.125]
            } else {
                [0.55, 0.253, 0.082]
            },
        )
    }
}
fn forge(m: &mut Mesh, p: V) {
    block(m, p - V::Z * 0.42, 1.74, 0.89, 0.86, CREAM);
    for s in [-1., 1.] {
        block(m, p + V::new(s * 0.77, 0., 0.32), 0.11, 0.89, 0.11, BEAM);
    }
    roof(m, p + V::new(0., 0.89, -0.22), 1.97, 1.4, 0.48, RUST);
    let kiln = p + V::new(-0.42, 0., 0.12);
    block(m, kiln, 0.61, 1.54, 0.57, IRON);
    block(m, kiln + V::Y * 1.5, 0.7, 0.1, 0.64, BEAM);
    block(m, kiln + V::new(0., 0.14, 0.29), 0.44, 0.35, 0.04, RUST);
    for i in -1..=1 {
        ring(
            m,
            kiln + V::new(i as f32 * 0.11, 0.14, 0.34),
            0.084,
            0.,
            if i == 0 { 0.32 } else { 0.21 },
            SUN,
        );
    }
    let anvil = p + V::new(0.37, 0., 0.26);
    block(m, anvil, 0.25, 0.2, 0.27, OAK);
    block(m, anvil + V::Y * 0.2, 0.51, 0.11, 0.26, IRON);
}
pub(super) fn loft(m: &mut Mesh, p: V, w: f32, d: f32, open: bool) {
    // The terrace spans every cell, but only one household sits on it.
    for i in 0..w as usize {
        for j in 0..d as usize {
            planks(m, p + V::new(1. - w + 2. * i as f32, 0., -2. * j as f32));
        }
    }
    let fp = view::interior::home::footprint(w, d);
    let (x, z) = (fp.half.x, fp.half.z);
    let p = p + V::Z * fp.center;
    block(m, p, 2. * x + 0.13, 0.082, 2. * z + 0.13, OAK);
    block(m, p + V::Z * (z + 0.12), 0.52, 0.04, 0.18, BEAM);
    if open {
        return;
    }
    let p = p + V::Y * 0.082;
    for side in [-x, x] {
        block(m, p + V::X * side, 0.09, 0.43, 2. * z, CREAM);
        for end in [-z, z] {
            block(
                m,
                p + V::new(side, 0., end),
                0.13,
                if end < 0. { 0.94 } else { 0.53 },
                0.13,
                BEAM,
            );
        }
    }
    block(m, p - V::Z * z, 2. * x, 0.81, 0.1, CREAM);
    block(m, p + V::new(0., 0.81, -z), 2. * x + 0.14, 0.1, 0.15, BEAM);
    for side in [-0.13, 0.13] {
        block(m, p + V::new(side, 0.35, 0.08 - z), 0.23, 0.36, 0.05, TEAL);
    }
    let bed = p + V::new(0.32 - x, 0., 0.51 - z);
    block(m, bed, 0.42, 0.16, 0.8, BEAM);
    block(m, bed + V::Y * 0.16, 0.4, 0.09, 0.77, RUST);
    block(m, bed + V::new(0., 0.25, -0.25), 0.36, 0.05, 0.19, CREAM);
    rect(m, p + V::new(0.1, 0.012, 0.), 0.68, 1.18, TEAL);
    let desk = p + V::new(x - 0.37, 0., 0.29 - z);
    block(m, desk, 0.52, 0.3, 0.36, OAK);
    ring(m, desk + V::Y * 0.3, 0.07, 0.04, 0.16, SUN);
}
pub(super) fn tree(m: &mut Mesh, p: V, protected: bool) {
    ring(m, p, 0.36, 0.16, 1.78, OAK);
    for i in 0..5 {
        let (s, c) = (i as f32 * 2.4).sin_cos();
        let q = p + V::new(s * 0.64, 1.25 + i as f32 * 0.18, c * 0.56);
        rod(m, p + V::Y * 0.58, q, 0.11, 0.062, BEAM);
        ring(
            m,
            q,
            0.82,
            0.,
            0.93,
            if i % 2 == 0 {
                [0.14, 0.51, 0.086]
            } else {
                [0.042, 0.31, 0.106]
            },
        );
    }
    if protected {
        ring(m, p + V::Y * 0.46, 0.34, 0.33, 0.13, SUN);
    }
}
fn mine(m: &mut Mesh, p: V, braced: bool) {
    rect(m, p - V::Y * 0.008, 2., 2., [0.345, 0.24, 0.158]);
    for i in -2..=2 {
        block(m, p + V::X * (i as f32 * 0.38), 0.14, 0.025, 0.74, BEAM);
    }
    for s in [-1., 1.] {
        block(m, p + V::Z * (s * 0.26), 2., 0.05, 0.052, [0.46, 0.4, 0.31]);
        if braced {
            let q = p + V::Z * (s * 0.86);
            block(m, q, 0.16, 1.1, 0.16, OAK);
            rod(
                m,
                q + V::Y * 0.66,
                q + V::new(0., 1., -s * 0.32),
                0.06,
                0.06,
                OAK,
            );
        }
    }
    if braced {
        block(m, p + V::Y * 1.06, 0.22, 0.15, 1.99, OAK);
        block(m, p + V::new(0., 0.81, -0.65), 0.14, 0.22, 0.14, SUN);
    }
}
pub(super) fn portal(m: &mut Mesh, p: V, lift: bool, open: bool) {
    let sign = if open { MINT } else { RUST };
    for x in [-0.48, 0.48] {
        block(m, p + V::X * x, 0.11, 1.28, 0.13, BEAM);
    }
    block(m, p + V::Y * 1.23, 1.22, 0.16, 0.21, sign);
    if lift {
        for x in [-0.32, 0.32] {
            block(m, p + V::X * x, 0.034, 1.24, 0.034, IRON);
        }
        block(m, p + V::Y * 0.09, 0.85, 0.12, 0.66, OAK);
    } else {
        for i in 0..6 {
            block(
                m,
                p + V::Z * (0.19 - i as f32 * 0.16),
                0.86,
                0.11 * (i + 1) as f32,
                0.158,
                OAK,
            );
        }
    }
    if !open {
        for s in [-1., 1.] {
            rod(
                m,
                p + V::new(0.49 * s, 0.19, 0.26),
                p + V::new(-0.49 * s, 1.1, 0.26),
                0.054,
                0.054,
                RUST,
            );
        }
    }
}
fn wagon(m: &mut Mesh, p: V, covered: bool, loaded: bool) {
    for x in [-0.25, 0.25] {
        for z in [-0.23, 0.23] {
            let a = p + V::new(x, 0.145, z);
            rod(m, a - V::Z * 0.04, a + V::Z * 0.04, 0.14, 0.14, IRON);
        }
    }
    block(m, p + V::Y * 0.18, 0.78, 0.16, 0.44, OAK);
    if covered {
        roof(m, p + V::Y * 0.52, 0.91, 0.63, 0.22, TEAL);
        block(m, p + V::Y * 0.34, 0.76, 0.18, 0.46, CREAM);
    } else if loaded {
        block(m, p + V::Y * 0.34, 0.59, 0.18, 0.31, SUN);
    }
}
fn citizen(m: &mut Mesh, p: V, dwarf: bool, id: u32) {
    let first = m.0.len();
    crate::actors::walker(m, 0., dwarf, id);
    for v in &mut m.0[first..] {
        v[0] = p.x + v[0] * 0.22;
        v[1] = p.y + v[1] * if dwarf { 0.177 } else { 0.22 };
        v[2] = p.z + v[2] * 0.22;
    }
}
fn edge(m: &mut Mesh, p: V) {
    for s in [-0.953, 0.953] {
        rect(m, p + V::X * s, 0.084, 1.99, SUN);
        rect(m, p + V::Z * s, 1.99, 0.084, SUN);
    }
}

fn supply_shed(m: &mut Mesh, p: V, canvas: bool) {
    let p = p - V::Z * 0.19;
    for x in [-0.64, 0.64] {
        for z in [-0.42, 0.42] {
            block(m, p + V::new(x, 0., z), 0.09, 0.94, 0.09, BEAM);
        }
    }
    roof(
        m,
        p + V::Y * 0.92,
        1.77,
        1.28,
        0.43,
        if canvas { RUST } else { TEAL },
    );
    block(m, p - V::Z * 0.41, 1.39, 0.9, 0.075, OAK);
    for j in -2i32..3 {
        let a = p + V::X * (j as f32 * 0.25);
        if canvas {
            block(
                m,
                a + V::new(0., 0.81, 0.61),
                0.248,
                0.16,
                0.055,
                if j % 2 == 0 { CREAM } else { RUST },
            );
            block(m, a + V::Z * 0.33, 0.243, 0.32, 0.36, OAK);
            ring(m, a + V::new(0., 0.32, 0.36), 0.12, 0., 0.16, SUN);
        } else {
            for k in 0..(3 - j.abs()) {
                let log = a + V::Y * (0.13 + 0.25 * k as f32);
                rod(m, log - V::Z * 0.3, log + V::Z * 0.64, 0.13, 0.12, OAK);
                rod(m, log + V::Z * 0.64, log + V::Z * 0.65, 0.09, 0.09, CREAM);
            }
        }
    }
}
fn street(m: &mut Mesh, q: V, id: Id, streamed: bool) {
    for side in [-1., 1.] {
        let verge = q + V::Z * side * 0.91;
        for j in 0..4 {
            block(
                m,
                verge + V::X * (j as f32 * 0.5 - 0.75),
                0.478,
                0.091,
                0.155,
                [0.53, 0.423, 0.298],
            );
        }
        rect(
            m,
            q + V::new(0., 0.031, side * 0.246),
            2.,
            0.093,
            [0.56, 0.332, 0.132],
        );
        if id.is_multiple_of(4) && side < 0. {
            let a = verge + V::X * 0.78;
            block(m, a, 0.083, 0.91, 0.083, BEAM);
            block(m, a + V::Y * 0.9, 0.19, 0.225, 0.19, SUN);
            ring(m, a + V::Y * 1.12, 0.185, 0., 0.15, TEAL);
        }
        if streamed && id.is_multiple_of(SIDE) {
            let post = verge - V::X * 0.92;
            block(m, post, 0.22, 1.86, 0.22, BEAM);
            block(m, post + V::Y * 0.75, 0.245, 0.17, 0.245, SUN);
            block(m, post + V::Y * 1.81, 0.37, 0.17, 0.37, OAK);
            ring(m, post + V::Y * 1.98, 0.29, 0., 0.48, TEAL);
        }
    }
    if streamed && id.is_multiple_of(SIDE) {
        let o = q - V::X * 0.92;
        block(m, o + V::Y * 1.63, 0.123, 0.15, 1.88, OAK);
        for j in -3..4 {
            let a = o + V::new(0., 1.63, j as f32 * 0.237);
            m.tri(
                (a - V::Z * 0.117).to_array(),
                (a - V::Y * 0.27).to_array(),
                (a + V::Z * 0.117).to_array(),
                if j % 2 == 0 { SUN } else { RUST },
            );
        }
    }
}
pub fn scene(t: &Heights, layer: Layer, selected: Id, center: Id) -> Mesh {
    let mut m = Mesh::default();
    let land = &t.land;
    let tr = &t.travel;
    let ground = match layer {
        Layer::Mine => IRON,
        Layer::Canopy => [0.051, 0.23, 0.13],
        _ => [0.21, 0.38, 0.092],
    };
    let drop = match layer {
        Layer::Mine | Layer::Surface => 0.06,
        Layer::Canopy => 3.2,
        Layer::Upstairs => 1.6,
    };
    let base = point(center);
    rect(&mut m, base - V::Y * (drop + 0.06), 380., 380., ground);
    let lower: std::collections::BTreeSet<_> = land
        .residents
        .iter()
        .filter(|r| r.layer == Layer::Surface)
        .map(|r| r.home)
        .collect();
    let homes: std::collections::BTreeSet<_> = land
        .residents
        .iter()
        .filter(|r| r.layer == layer)
        .map(|r| r.home)
        .collect();
    for dz in -24..=24 {
        for dx in -24..=24 {
            let Some(id) = tile(
                (i32::from(center % SIDE) + dx).rem_euclid(124),
                i32::from(center / SIDE) + dz,
            ) else {
                continue;
            };
            let p = local(id, center);
            let q = p - V::Y * drop;
            let seed = (u32::from(id) * 7309 % 109) as f32 / 109.;
            let near = dx.abs() <= 14 && dz.abs() <= 14;
            let tree_data = land.trees.get(&id);
            let mut offset = 0.04;
            match layer {
                Layer::Mine => {
                    if land.tunnels.contains(&id) {
                        mine(&mut m, p, land.supports.contains(&id));
                    } else {
                        let rock = [
                            0.105 + 0.061 * seed,
                            0.105 + 0.043 * seed,
                            0.16 + 0.097 * seed,
                        ];
                        offset = 0.31 + seed * 0.105;
                        if near {
                            block(&mut m, q, 1.993, offset, 1.993, rock);
                            if seed > 0.91 {
                                for x in [-0.21, 0., 0.24] {
                                    ring(
                                        &mut m,
                                        q + V::new(x, offset, 0.12),
                                        0.15,
                                        0.008,
                                        0.55 - x.abs(),
                                        if seed > 0.97 { MINT } else { [0.4, 0.33, 0.94] },
                                    );
                                }
                            }
                        } else {
                            rect(&mut m, q, 2., 2., rock);
                        }
                    }
                }
                Layer::Surface | Layer::Upstairs => {
                    let grass = [0.15 + 0.055 * seed, 0.36 + 0.08 * seed, 0.082];
                    rect(&mut m, q, 2., 2., grass);
                    if land.roads.contains(&id) {
                        rect(&mut m, q + V::Y * 0.025, 2., 2., [0.69, 0.44, 0.23]);

                        if near {
                            street(&mut m, q, id, tr.cells.contains(&id));
                        }
                    } else if let Some(&wear) = land.wear.get(&id) {
                        rect(
                            &mut m,
                            q + V::Y * 0.02,
                            2.,
                            (f32::from(wear) * 0.05).min(1.7),
                            [0.49, 0.28, 0.112],
                        );
                    }
                    if near
                        && tree_data.is_none()
                        && !homes.contains(&id)
                        && !land.roads.contains(&id)
                        && id / SIDE != 48
                        && id / SIDE != 49
                    {
                        let bush = q + V::new(seed - 0.5, 0., 0.52 - seed);
                        if seed < 0.12 {
                            ring(&mut m, bush, 0.37, 0.13, 0.36, [0.11, 0.29, 0.05]);
                            ring(
                                &mut m,
                                bush + V::X * 0.29,
                                0.26,
                                0.,
                                0.46,
                                [0.16, 0.44, 0.042],
                            );
                        } else if seed > 0.65 {
                            for x in [-0.15, 0., 0.14] {
                                ring(
                                    &mut m,
                                    bush + V::new(x, 0., x * x * 4.),
                                    0.048,
                                    0.,
                                    0.14 + seed * 0.07,
                                    [0.36, 0.53, 0.099],
                                );
                            }
                        }
                    }
                    if let Some(data) = tree_data {
                        tree(&mut m, q, data.protected);
                    } else if near
                        && seed > 0.94
                        && !land.roads.contains(&id)
                        && !homes.contains(&id)
                        && dz.abs() > 3
                    {
                        ring(&mut m, q, 0.41, 0., 0.84, [0.11, 0.27, 0.05]);
                    }
                    if near
                        && tree_data.is_none()
                        && !lower.contains(&id)
                        && !land.roads.contains(&id)
                        && !land.wear.contains_key(&id)
                    {
                        match (id % SIDE, id / SIDE) {
                            (47 | 49, 47) => supply_shed(&mut m, q, id % SIDE == 47),
                            (45, 47) | (51, 47) => supply_shed(&mut m, q, false),
                            (x, 50) if (45..52).contains(&x) && x != 50 => {
                                for z in [-0.53, 0.62] {
                                    block(
                                        &mut m,
                                        q + V::Z * z,
                                        1.94,
                                        0.19,
                                        0.16,
                                        [0.10, 0.32, 0.038],
                                    );
                                }
                                for j in -2i32..3 {
                                    let a = q + V::new(j as f32 * 0.36, 0., 0.1);
                                    ring(&mut m, a, 0.17, 0.04, 0.28, [0.17, 0.51, 0.065]);
                                    ring(
                                        &mut m,
                                        a + V::Y * 0.24,
                                        0.12,
                                        0.01,
                                        0.14,
                                        if j % 2 == 0 { SUN } else { RUST },
                                    );
                                }
                            }
                            (_, 46 | 51) if seed > 0.23 => tree(&mut m, q, false),
                            _ => {}
                        }
                    }
                    if layer == Layer::Upstairs && lower.contains(&id) {
                        block(&mut m, q, 1.43, 0.66, 0.97, CREAM);
                        roof(&mut m, q + V::Y * 0.66, 1.65, 1.14, 0.42, TEAL);
                    }
                    if id == STACK {
                        if layer == Layer::Surface {
                            forge(&mut m, p);
                        } else {
                            block(&mut m, q, 1.86, drop - 0.19, 1.86, OAK);
                            loft(&mut m, p, 1., 1., false);
                        }
                    }
                }
                Layer::Canopy => {
                    if near && seed > 0.26 {
                        let top = q + V::Y * (0.79 + seed * 0.81);
                        ring(&mut m, q, 0.21, 0.11, 1.39, OAK);
                        for n in 0..3 {
                            let (u, v) = (seed * 11. + n as f32 * 2.09).sin_cos();
                            let crown = top + V::new(u * 0.59, n as f32 * 0.18, v * 0.59);
                            let leaves = if n == 1 {
                                [0.14, 0.43, 0.074]
                            } else {
                                [0.045, 0.22 + seed * 0.12, 0.133]
                            };
                            ring(&mut m, crown - V::Y * 0.58, 0.25, 1.03, 0.58, leaves);
                            ring(&mut m, crown, 1.03, 0., 0.69, leaves);
                        }
                    }
                    if land.platforms.contains(&id) {
                        planks(&mut m, p);
                        for s in [-1., 1.] {
                            let a = p + V::Z * s * 0.83;
                            block(&mut m, a - V::Y * drop, 0.18, drop + 0.34, 0.18, BEAM);
                            rod(
                                &mut m,
                                a + V::Y * 0.27 - V::X,
                                a + V::Y * 0.27 + V::X,
                                0.032,
                                0.032,
                                OAK,
                            );
                        }
                    }
                    if let Some(data) = tree_data {
                        ring(&mut m, q, 0.49, 0.35, drop, OAK);
                        tree(&mut m, p, data.protected);
                    }
                }
            }
            if near && homes.contains(&id) && id != STACK {
                let hut = p + V::new(0., 0., -0.41);
                block(&mut m, hut, 1.32, 0.68, 0.81, CREAM);
                roof(
                    &mut m,
                    hut + V::Y * 0.68,
                    1.56,
                    1.02,
                    0.39,
                    if seed > 0.5 { TEAL } else { RUST },
                );
                block(&mut m, hut + V::Z * 0.42, 0.31, 0.52, 0.07, BEAM);
            }
            if id / SIDE == 48 {
                let gate = match (id % SIDE, layer) {
                    (44, Layer::Surface | Layer::Mine) => Some((false, tr.stairs)),
                    (46, Layer::Mine | Layer::Surface) => Some((true, tr.lift)),
                    (52, Layer::Surface | Layer::Canopy) => Some((false, tr.canopy)),
                    _ => None,
                };
                if let Some((lift, open)) = gate {
                    portal(&mut m, p - V::Z * 0.18, lift, open);
                }
            }
            if id == selected {
                edge(&mut m, p + V::Y * offset);
            }
        }
    }
    let mut slots = std::collections::BTreeMap::<Id, u32>::new();
    for r in land.residents.iter().filter(|r| r.layer == layer) {
        if r.id == 1 {
            continue;
        } // Mira is drawn at her current route position below.
        let p = local(r.at, center);
        if p.distance(base) > 19. {
            continue;
        }
        let n = slots.entry(r.at).or_default();
        if *n >= 4 {
            continue;
        }
        let pos = p + V::new(*n as f32 * 0.33 - 0.51, 0.022, 0.77);
        *n += 1;
        citizen(&mut m, pos, r.species == Species::Dwarf, r.id);
        if r.species == Species::Elf {
            ring(&mut m, pos + V::Y * 0.4, 0.11, 0., 0.21, MINT);
        }
    }
    m
}
pub fn position(a: &Traveler, b: &Traveler, center: Id, fraction: f32) -> V {
    let start = local(a.at, center);
    let end = local(b.at, center);
    if a.layer == b.layer && start.distance(end) <= 4.1 {
        start.lerp(end, fraction)
    } else {
        start
    }
}
pub fn travelers(tr: &Travel, next: &Travel, layer: Layer, center: Id, fraction: f32) -> Mesh {
    let mut m = Mesh::default();
    if tr.wagon.layer == layer {
        wagon(
            &mut m,
            position(&tr.wagon, &next.wagon, center, fraction),
            true,
            true,
        );
    }
    if tr.cart.layer == layer {
        wagon(
            &mut m,
            position(&tr.cart, &next.cart, center, fraction) + V::new(0., 0.06, 0.24),
            false,
            tr.cargo > 0,
        );
    }
    if tr.worker.layer == layer {
        let mut p =
            position(&tr.worker, &next.worker, center, fraction) + V::new(0.18, 0.053, 0.59);
        if tr.riding {
            for x in [-0.21, 0.21] {
                for z in [-0.076, 0.076] {
                    block(&mut m, p + V::new(x, 0., z), 0.06, 0.34, 0.06, BEAM);
                }
            }
            block(&mut m, p + V::Y * 0.26, 0.62, 0.18, 0.22, OAK);
            block(&mut m, p + V::new(0.26, 0.39, 0.), 0.19, 0.23, 0.19, OAK);
            block(&mut m, p + V::new(0.35, 0.55, 0.), 0.23, 0.13, 0.16, BEAM);
            p.y += 0.32;
        }
        citizen(&mut m, p, false, 7);
        ring(
            &mut m,
            p + V::Y * 0.63,
            0.,
            0.16,
            0.23,
            if tr.worker.blocked { RUST } else { SUN },
        );
    }
    m
}
