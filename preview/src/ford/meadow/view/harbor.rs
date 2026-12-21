//! Compact harbor kit for the three-cell channel between ferry landings.
//! Fit only real free rows. Occupied banks displace scenery, never the route.
use super::*;
use crate::actors::rod;
use std::f32::consts::{PI, TAU};

const GOLD: Color = [0.956, 0.483, 0.073];
const INK: Color = [0.071, 0.041, 0.023];
const ROPE: Color = [0.559, 0.344, 0.132];
const OAK: Color = [0.384, 0.132, 0.039];
const BLUE: Color = [0.018, 0.117, 0.444];
const SUN: Color = [1., 0.52, 0.088];

fn spar(m: &mut Mesh, a: V, b: V, r: f32, c: Color) {
    rod(m, a, b, r, r, c);
}
fn line(m: &mut Mesh, a: V, b: V, t: f32, col: Color) {
    let u = (b - a).normalize_or_zero();
    let right = u.cross(V::Y).normalize_or(V::X) * t;
    let up = u.cross(right);
    quad(m, [a - right, b - right, b + right, a + right], col);
    quad(m, [a - up, b - up, b + up, a + up], col);
}

fn crate_box(m: &mut Mesh, p: V, r: f32) {
    block(m, p, 2. * r, 1.77 * r, 2. * r, [0.664, 0.316, 0.084]);
    for s in [-1., 1.] {
        let q = p + V::X * s * r * 0.687;
        block(m, q, r * 0.183, r * 1.84, 2.048 * r, WOOD);
        let face = p + V::Z * s * r * 1.032;
        line(
            m,
            face - V::X * r * 0.7,
            face + V::new(0.7, 1.77, 0.) * r,
            r * 0.084,
            WOOD,
        );
    }
}
fn cask(m: &mut Mesh, p: V) {
    for (y, w, v, h, c) in [
        (0., 0.13, 0.161, 0.195, OAK),
        (0.195, 0.161, 0.134, 0.195, WOOD),
        (0.06, 0.151, 0.155, 0.035, INK),
        (0.27, 0.157, 0.154, 0.036, INK),
        (0.39, 0.14, 0., 0.012, ROPE),
    ] {
        m.ring((p + V::Y * y).to_array(), w, v, h, 9, c);
    }
}

fn quay(m: &mut Mesh, p: V, sign: f32, lo: i32, hi: i32) {
    for row in lo..=hi {
        let q = p + V::Z * row as f32 * 2.;
        block(m, q, 0.854, 0.081, 2., INK);
        for j in 0..8 {
            let t = noise((row + 4) as u32 * 8 + j);
            let c = ROPE.map(|v| v * (0.71 + 0.156 * t));
            block(
                m,
                q + V::new(0., 0.081, j as f32 * 0.25 - 0.876),
                0.924 + 0.037 * t,
                0.063,
                0.238,
                c,
            );
        }
        let pile = q + V::X * (-sign * 0.35);
        for z in [-0.783, 0.327] {
            let a = pile + V::Z * z;
            m.ring(a.to_array(), 0.094, 0.083, 0.403, 7, WOOD);
            m.ring((a + V::Y * 0.359).to_array(), 0.102, 0.102, 0.05, 7, INK);
            m.ring((a + V::Y * 0.406).to_array(), 0.089, 0., 0.019, 7, ROPE);
        }
        if row != 0 {
            let a = q + V::new(sign * 0.179, 0.146, 0.627);
            cask(m, a);
            if sign > 0. {
                // Folded sailcloth, lashed cargo and the customs pennant.
                let base = q + V::new(0.097, 0.146, -0.54);
                crate_box(m, base, 0.201);
                crate_box(m, base + V::Y * 0.36, 0.147);
                for j in 0..3 {
                    let bale = base + V::new(-0.049, 0.06 + 0.111 * j as f32, 0.311);
                    spar(m, bale - V::X * 0.131, bale + V::X * 0.131, 0.059, PLASTER);
                }
                if row == hi || row == lo {
                    let top = q + V::new(0.363, 1.85, -0.72);
                    spar(m, top - V::Y * 1.71, top, 0.024, WOOD);
                    m.ring(top.to_array(), 0.069, 0., 0.149, 7, GOLD);
                    let fly = top - V::Y * 0.055;
                    let a = fly + V::Z * 0.296 + V::X * 0.047;
                    let b = fly + V::Z * 0.658 - V::Y * 0.069;
                    for (x, y) in [(fly, a), (a, b)] {
                        quad(m, [x, y, y - V::Y * 0.337, x - V::Y * 0.337], BLUE);
                        quad(
                            m,
                            [x, y, y - V::Y * 0.034, x - V::Y * 0.034].map(|v| v - V::X * 0.003),
                            GOLD,
                        );
                    }
                    let c = a - V::Y * 0.156 - V::X * 0.023;
                    let u = V::Z * 0.123;
                    let v = V::Y * 0.127;
                    quad(m, [c - u, c + v, c + u, c - v], GOLD);
                }
            }
            crate_box(m, a - V::Z * 0.367, 0.144);
        }
    }
    let q = p + V::new(sign * 0.204, 0.146, -0.51);
    crate_box(m, q, 0.175);
    cask(m, q + V::Z * 1.021);
}

fn davit(m: &mut Mesh, p: V) {
    block(m, p, 0.658, 0.316, 0.59, ROCK);
    for z in [-0.159, 0.159] {
        let a = p + V::Z * z;
        spar(m, a + V::Y * 0.21, a + V::Y * 1.798, 0.091, WOOD);
        spar(m, a + V::new(-0.186, 0.28, 0.), a + V::Y * 1.45, 0.058, OAK);
        spar(
            m,
            a + V::Y * 1.016,
            a + V::new(0.862, 1.962, 0.),
            0.057,
            OAK,
        );
    }
    for y in [0.62, 1.33, 1.605] {
        block(m, p + V::Y * y, 0.255, 0.083, 0.54, INK);
    }
    let nose = p + V::new(1.515, 2.247, 0.);
    spar(m, p + V::new(-0.364, 1.538, 0.), nose, 0.106, OAK);
    let pivot = p + V::Y * 1.711;
    for a in [nose, pivot] {
        spar(m, a - V::Z * 0.137, a + V::Z * 0.137, 0.115, INK);
        spar(m, a - V::Z * 0.167, a + V::Z * 0.167, 0.064, GOLD);
    }
    let hook = nose - V::Y * 0.829;
    spar(m, nose, hook, 0.018, INK);
    let q = hook - V::Y * 0.681;
    for sign in [-1., 1.] {
        let a = q + V::X * (0.245 * sign);
        crate_box(m, a, 0.232);
        for z in [-0.184, 0.184] {
            line(m, hook, a + V::new(0.188 * sign, 0., z), 0.014, INK);
        }
    }
    block(m, q - V::Y * 0.072, 1.018, 0.072, 0.537, WOOD);
}

fn hull(m: &mut Mesh, p: V) {
    let edge = |i: usize, sign: f32| {
        let u = i as f32 * 0.25 - 1.;
        p + V::new(
            0.924 * u,
            0.344 + 0.16 * u.powi(4),
            sign * (0.473 - 0.454 * u * u),
        )
    };
    for i in 0..8 {
        let mut deck = [V::ZERO; 4];
        for (j, s) in [-1., 1.].into_iter().enumerate() {
            let a = edge(i, s);
            let b = edge(i + 1, s);
            let water = |v: V| p + (v - p) * V::new(0.851, 0., 0.76);
            let seam = |v: V, t: f32| v.lerp(water(v), t);
            for (top, base, ink) in [
                (0., 0.098, GOLD),
                (0.098, 0.241, WOOD),
                (0.241, 0.351, BLUE),
                (0.351, 0.4, GOLD),
                (0.4, 0.68, OAK),
                (0.68, 1., WOOD),
            ] {
                quad(
                    m,
                    [seam(a, top), seam(b, top), seam(b, base), seam(a, base)],
                    ink,
                );
            }
            deck[j * 3] = a;
            deck[1 + j] = b;
            if i.is_multiple_of(2) {
                line(m, a, a + V::Y * 0.135, 0.024, INK);
            }
            line(m, a + V::Y * 0.119, b + V::Y * 0.119, 0.021, WOOD);
        }
        quad(m, deck, ROPE);
    }
}

// Broken bow waves follow the actual waterline. At either landing the
// hull slows to rest and the foam disappears even on a running service.
fn froth(m: &mut Mesh, p: V, phase: f32) {
    let speed = (1. - phase * phase).max(0.).sqrt();
    if speed < 0.04 {
        return;
    }
    for side in [-1., 1.] {
        for row in 0..3 {
            let curve = |i: u32| {
                let x = i as f32 / 20. - 1.;
                let spread = 0.41 * (1. - x * x).max(0.).sqrt();
                let crest = 0.048 * row as f32 + 0.032 * (phase * 9. + x * 12. + row as f32).sin();
                p + V::new(
                    x * 0.862,
                    0.013 + row as f32 * 0.002,
                    side * (spread + crest + 0.054),
                )
            };
            for i in 0..40 {
                let k = noise(83 * row + i);
                if k < 0.14 + 0.21 * row as f32 {
                    continue;
                }
                let a = curve(i);
                let b = curve(i + 1);
                let w = V::Z * side * speed * (0.009 + 0.032 * k);
                quad(
                    m,
                    [a, b, b + w, a + w * 0.48],
                    [0.46 + 0.41 * k, 0.84, 0.77],
                );
            }
        }
    }
}

#[test]
fn landing_water_settles() {
    let mut m = Mesh::default();
    for t in [-1., 1.] {
        froth(&mut m, V::ZERO, t);
    }
    assert!(m.0.is_empty());
    froth(&mut m, V::ZERO, 0.);
    assert!(!m.0.is_empty() && m.0.iter().all(|v| v[2].abs() < 0.68 && v[0].abs() < 0.9));
}

fn ship(m: &mut Mesh, p: V, sailing: bool, phase: f32) {
    hull(m, p);
    if sailing {
        froth(m, p, phase);
    }
    let mast = p + V::new(-0.098, 0., 0.);
    let top = mast + V::Y * 2.344;
    rod(m, mast + V::Y * 0.32, top, 0.063, 0.034, WOOD);
    for side in [-1., 1.] {
        let end = p + V::new(side * 0.876, 0.46, 0.);
        line(m, end, top - V::Y * 0.21, 0.012, INK);
        line(
            m,
            top - V::Y * 0.388,
            p + V::new(-0.169, 0.37, side * 0.454),
            0.011,
            ROPE,
        );
        let banner = p + V::new(0., 0.449, side * 0.489);
        quad(
            m,
            [
                banner - V::X * 0.154,
                banner + V::X * 0.154,
                banner + V::new(0.144, -0.218, 0.),
                banner + V::new(-0.144, -0.218, 0.),
            ],
            BLUE,
        );
        let crest = banner + V::new(0., -0.1, 0.005 * side);
        let dx = V::X * 0.071;
        let dy = V::Y * 0.082;
        quad(m, [crest - dx, crest + dy, crest + dx, crest - dy], GOLD);
    }
    crate_box(m, p + V::new(-0.486, 0.376, 0.), 0.185);
    cask(m, p + V::new(0.376, 0.374, 0.141));
    cask(m, p + V::new(0.376, 0.374, -0.141));
    let a = mast + V::Y * 1.96;
    let span = V::new(0.738, 0., 0.247);
    spar(m, a - span, a + span, 0.041, OAK);
    if sailing {
        let at = |i: usize, j: usize| {
            let t = i as f32 / 8.;
            let s = j as f32 / 6.;
            let billow = (s * PI).sin() * (0.229 + 0.039 * phase);
            a + span * ((2. * t - 1.) * (0.969 - 0.161 * s))
                + V::new(0., -1.027 * s + 0.076 * (PI * t).sin() * s, 0.026 + billow)
        };
        for i in 0..8 {
            for j in 0..6 {
                let c = if i == 0 || i == 7 || j == 5 {
                    GOLD
                } else if i % 2 == 0 {
                    PLASTER
                } else {
                    [1., 0.932, 0.745]
                };
                quad(
                    m,
                    [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                    c,
                );
            }
        }
        for i in [0, 8] {
            line(
                m,
                at(i, 6),
                p + V::new(if i == 0 { -0.774 } else { 0.774 }, 0.438, 0.),
                0.013,
                INK,
            );
        }
    } else {
        spar(
            m,
            a - span * 0.946 - V::Y * 0.051,
            a + span * 0.946 - V::Y * 0.051,
            0.085,
            PLASTER,
        );
    }
    let cloth = top - V::Y * 0.052;
    m.tri(
        cloth.to_array(),
        (cloth - V::Y * 0.248).to_array(),
        (cloth + V::new(0.522, -0.095, phase * 0.106)).to_array(),
        BRICK,
    );
    m.ring(top.to_array(), 0.051, 0., 0.086, 7, GOLD);
}

fn beacon(m: &mut Mesh, p: V) {
    for (y, r, t, h, col) in [
        (0., 0.742, 0.614, 0.54, ROCK),
        (0.529, 0.541, 0.323, 1.813, PLASTER),
        (1.374, 0.465, 0.451, 0.104, BRICK),
        (2.33, 0.415, 0.544, 0.221, WOOD),
        (2.55, 0.536, 0.536, 0.089, GOLD),
        (2.635, 0.296, 0.296, 0.461, SUN),
        (3.095, 0.442, 0.031, 0.312, BRICK),
        (3.401, 0.055, 0., 0.11, GOLD),
    ] {
        m.ring((p + V::Y * y).to_array(), r, t, h, 12, col);
    }
    for i in 0..8 {
        let (s, c) = (TAU * i as f32 / 8.).sin_cos();
        let a = p + V::new(s * 0.319, 2.632, c * 0.319);
        spar(m, a, a + V::Y * 0.473, 0.022, WOOD);
    }
    block(m, p + V::new(0., 1.73, 0.361), 0.122, 0.276, 0.134, INK);
}

pub(super) fn fleet(m: &mut Mesh, center: V, phase: f32, sailing: bool, lo: i32, hi: i32) {
    let phase = if sailing { phase.clamp(-1., 1.) } else { -1. };
    let left = center - V::X * 2.48;
    let right = center + V::X * 2.48;
    quay(m, left, -1., lo, hi);
    quay(m, right, 1., lo, hi);
    if lo < 0 || hi > 0 {
        let sign = if lo < 0 { -1. } else { 1. };
        davit(m, left + V::new(0., 0.146, sign * 2.));
        if lo <= -2 || hi >= 2 {
            let back = if lo <= -2 { -4. } else { 4. };
            let berth = center + V::new(-0.983, 0., back);
            hull(m, berth);
            for x in [-0.451, 0., 0.451] {
                block(m, berth + V::new(x, 0.373, 0.), 0.141, 0.044, 0.698, WOOD);
            }
            line(
                m,
                berth - V::X * 0.843 + V::Y * 0.461,
                left + V::new(0.348, 0.354, back + 0.327),
                0.016,
                ROPE,
            );
        }
        if hi - lo >= 3 {
            let back = if lo <= -2 {
                -4.
            } else if hi >= 2 {
                4.
            } else {
                -2.
            };
            beacon(m, center + V::new(1.19, 0., back));
        }
    }
    ship(m, center + V::X * phase * 1.043, sailing, phase);
}

#[test]
fn ferry_stays_inside_each_available_channel() {
    for lo in -2..=0 {
        for hi in 0..=3 {
            for (phase, sailing) in [(-1., false), (-1., true), (0., true), (1., true)] {
                let mut m = Mesh::default();
                fleet(&mut m, V::ZERO, phase, sailing, lo, hi);
                let low = 2. * lo as f32 - 1.;
                let high = 2. * hi as f32 + 1.;
                assert!(m
                    .0
                    .iter()
                    .all(|p| p[0].abs() <= 3. && (low..=high).contains(&p[2])));
            }
        }
    }
}

// The channel is always longitudinal. Each berth occupies one row and
// less than half the narrowest reach, leaving room for the opposite bank.
fn landing(city: &City, id: Id) -> Option<(V, f32)> {
    let p = point(id);
    let (center, width) = landscape::reach(p.z);
    let sign = (center - p.x).signum();
    let bank = center - sign * width;
    let distance = (bank - p.x) * sign;
    if !(1.0..=3.01).contains(&distance) || landscape::drop_at(p.z.abs() + 1.) < 1.84 {
        return None;
    }
    let first = id.checked_add_signed(sign as i16)?;
    if !observer_sim::meadow::river_tile(first) {
        return None;
    }
    for i in 1..=2 {
        let wet = id.checked_add_signed(sign as i16 * i)?;
        if city.world.lots.contains_key(&wet)
            || city.service_at(wet).is_some()
            || city.castle_reserved(wet)
            || city.world.strata.trees.contains(&wet)
        {
            return None;
        }
    }
    Some((V::new(bank, 0.526 - landscape::drop_at(p.z), p.z), sign))
}

// The river mesh samples its banks every world unit, twice per plot row.
// Match those vertices so even a sharp bend has no gap at the waterline.
fn retaining_wall(m: &mut Mesh, z: f32, inward: f32) {
    let edge = |z: f32| {
        let (center, radius) = landscape::reach(z);
        V::new(center - inward * radius, 0., z)
    };
    let out = V::X * inward;
    let water = 0.526 - landscape::drop_at(z);
    let lip = out * 0.046;
    let back = -out * 1.21;
    for i in [-1., 0.] {
        let a = edge(z + i);
        let b = edge(z + i + 1.);
        // A darker submerged course, bridge ashlar and a recessed joint.
        for (bottom, top, color) in [
            (water - 0.08, water + 0.21, [0.32, 0.30, 0.29]),
            (water + 0.21, 0.39, ROCK),
            (0.39, 0.519, [0.17, 0.14, 0.12]),
        ] {
            let u = a + lip;
            let v = b + lip;
            quad(
                m,
                [
                    u + V::Y * bottom,
                    v + V::Y * bottom,
                    v + V::Y * top,
                    u + V::Y * top,
                ],
                color,
            );
        }
        let paving = V::Y * 0.519;
        quad(
            m,
            [
                a + back + paving,
                b + back + paving,
                b + lip + paving,
                a + lip + paving,
            ],
            [17., 0.88, 1.],
        );
        // Slightly proud coping stones, kept below the pier planks and brush.
        for j in 0..2 {
            let u = a.lerp(b, j as f32 * 0.5 + 0.006);
            let v = a.lerp(b, j as f32 * 0.5 + 0.494);
            let front = out * 0.09;
            let rear = -out * 0.24;
            let top = V::Y * 0.545;
            let base = V::Y * 0.415;
            let stone = [0.61, 0.51, 0.38];
            quad(
                m,
                [
                    u + front + base,
                    v + front + base,
                    v + front + top,
                    u + front + top,
                ],
                stone,
            );
            quad(
                m,
                [
                    u + front + top,
                    v + front + top,
                    v + rear + top,
                    u + rear + top,
                ],
                stone,
            );
            quad(
                m,
                [
                    u + rear + top,
                    v + rear + top,
                    v + rear + paving,
                    u + rear + paving,
                ],
                ROCK,
            );
            for p in [u, v] {
                quad(
                    m,
                    [
                        p + front + top,
                        p + rear + top,
                        p + rear + base,
                        p + front + base,
                    ],
                    ROCK,
                );
            }
        }
        // Return the masonry into the earth at each end of the row.
        let p = if i < 0. { a } else { b };
        quad(
            m,
            [
                p + lip + V::Y * (water - 0.08),
                p + back + V::Y * (water - 0.08),
                p + back + paving,
                p + lip + paving,
            ],
            ROCK,
        );
    }
}

pub(super) fn finish_bank(city: &City, id: Id, m: &mut Mesh) -> bool {
    let (center, _) = landscape::reach(point(id).z);
    let outward = (point(id).x - center).signum() as i16;
    for n in 1..=2 {
        let Some(site) = id.checked_add_signed(n * outward) else {
            continue;
        };
        if site / SIDE != id / SIDE
            || !city
                .world
                .lots
                .get(&site)
                .is_some_and(|l| matches!(l.kind, Homes | Commerce))
        {
            continue;
        }
        if let Some((water, sign)) = landing(city, site) {
            // Both wet cells lose foliage, but only the first owns the wall.
            if n == 1 {
                retaining_wall(m, water.z, sign);
            }
            return true;
        }
    }
    false
}

#[test]
fn walls_follow_developed_banks_and_leave_the_channel_open() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut m = Mesh::default();
    for (x, step, kind) in [(23, 1, Homes), (29, -1, Commerce)] {
        let site = tile(x, 50).unwrap();
        let wet = tile(x + step, 50).unwrap();
        assert!(!finish_bank(&city, wet, &mut m));
        city.edit(
            tile(x.min(x - step), 49).unwrap(),
            tile(x.max(x - step), 50).unwrap(),
            kind,
        );
        assert!(finish_bank(&city, wet, &mut m));
        assert!(!m.0.is_empty());
        let count = m.0.len();
        let next = tile(x + step * 2, 50).unwrap();
        assert!(finish_bank(&city, next, &mut m));
        assert_eq!(m.0.len(), count);
        city.edit(site, site, Erase);
        assert!(!finish_bank(&city, wet, &mut m));
        m.0.clear();
    }
    for z in (-113..=113).step_by(2) {
        let z = z as f32;
        for sign in [-1., 1.] {
            retaining_wall(&mut m, z, sign);
            for &[x, y, t, ..] in &m.0 {
                let (cx, w) = landscape::reach(t);
                assert!((t - z).abs() <= 1. && y < 0.55 && (x - cx) * sign + w <= 0.11);
            }
            m.0.clear();
        }
    }
}

pub(super) fn moorings(g: &Meadow, m: &mut Mesh) {
    if g.layer != 0 {
        return;
    }
    let ferry = channel(g);
    for (&id, plot) in &g.city.world.plots {
        if id >= PLANE
            || !g
                .city
                .world
                .lots
                .get(&id)
                .is_some_and(|l| l.built() && matches!(l.kind, Homes | Commerce))
        {
            continue;
        }
        let center = point(id);
        if (center.x - landscape::reach(center.z).0).abs() > 18. {
            continue;
        }
        for cell in plot.cells(id) {
            let Some((water, sign)) = landing(&g.city, cell) else {
                continue;
            };
            if ferry.is_some_and(|(at, lo, hi)| {
                (at.x - water.x).abs() < 6.
                    && (lo as f32 * 2. - 1. ..=hi as f32 * 2. + 1.).contains(&(water.z - at.z))
            }) {
                continue;
            }
            pier(
                m,
                water,
                point(cell),
                sign,
                g.city.world.lots[&id].kind == Commerce,
            );
            break;
        }
    }
}

fn pier(m: &mut Mesh, water: V, home: V, sign: f32, shop: bool) {
    let x = V::X * sign;
    let dye = if shop { BRICK } else { BLUE };
    let start = home + x * 0.97;
    let end = water + x * 0.91;
    let length = (end - start).dot(x);
    let top = start + V::Y * 0.085;
    let count = (length / 0.218).ceil() as u32;
    let step = length / count as f32;
    for j in 0..count {
        let shade = 0.76 + noise(j + 17) * 0.24;
        block(
            m,
            start + x * (step * (j as f32 + 0.5)),
            step * 0.946,
            0.085,
            1.18,
            ROPE.map(|c| c * shade),
        );
    }
    let edge = top + x * length;
    for side in [-1., 1.] {
        let rail = V::Z * side * 0.49;
        block(
            m,
            start + rail + x * length * 0.5 - V::Y * 0.135,
            length,
            0.136,
            0.107,
            WOOD,
        );
        for t in [0.18, length - 0.085] {
            let cap = top + rail + x * t + V::Y * 0.26;
            spar(m, cap, cap - V::Y * (cap.y - water.y + 0.15), 0.063, WOOD);
            m.ring(cap.to_array(), 0.071, 0.071, 0.049, 7, ROPE);
        }
        line(
            m,
            top + rail + x * 0.18 + V::Y * 0.21,
            edge + rail - x * 0.085 + V::Y * 0.21,
            0.022,
            ROPE,
        );
        let base = edge - x * 0.12 + rail;
        spar(
            m,
            base - x * 0.56 - V::Y * 0.19,
            base - V::Y * 0.83,
            0.042,
            OAK,
        );
    }
    // Ladder recessed between the fenders.
    for dz in [-0.18, 0.18] {
        let a = end + V::Z * dz;
        spar(m, a, a + V::Y * (edge.y - water.y + 0.11), 0.024, WOOD);
    }
    for j in 1..=7 {
        let a = end + V::Y * (0.25 * j as f32);
        spar(m, a - V::Z * 0.2, a + V::Z * 0.2, 0.021, ROPE);
    }
    let post = edge - x * 0.086 - V::Z * 0.49;
    spar(m, post, post + V::Y * 0.86, 0.038, WOOD);
    block(m, post + V::Y * 0.73, 0.155, 0.21, 0.155, SUN);
    m.ring((post + V::Y * 0.94).to_array(), 0.172, 0., 0.139, 4, SLATE);
    if shop {
        crate_box(m, edge - x * 0.32 + V::Z * 0.25, 0.154);
    } else {
        cask(m, edge - x * 0.34 + V::Z * 0.25);
    }
    let berth = water + x * 1.49;
    skiff(m, berth, dye, shop);
    line(
        m,
        berth + V::Z * 0.68 + V::Y * 0.28,
        end - x * 0.087 + V::Z * 0.49 + V::Y * 0.49,
        0.014,
        ROPE,
    );
}

fn skiff(m: &mut Mesh, p: V, dye: Color, shop: bool) {
    let section = |i: usize, side: f32| {
        let z = i as f32 * 0.2 - 0.8;
        let w = 0.339 - 0.451 * z * z;
        let high = p + V::new(side * w, 0.21 + 0.17 * z * z, z);
        let low = p + V::new(side * w * 0.71, -0.059, z);
        [
            low,
            low.lerp(high, 0.57),
            low.lerp(high, 0.84),
            high,
            high - V::Y * 0.114,
        ]
    };
    for i in 0..8 {
        for side in [-1., 1.] {
            let a = section(i, side);
            let b = section(i + 1, side);
            for (j, color) in [OAK, dye, PLASTER, WOOD].into_iter().enumerate() {
                quad(m, [a[j], a[j + 1], b[j + 1], b[j]], color);
            }
        }
        quad(
            m,
            [
                section(i, -1.)[4],
                section(i, 1.)[4],
                section(i + 1, 1.)[4],
                section(i + 1, -1.)[4],
            ],
            INK,
        );
    }
    for j in [0, 8] {
        let a = section(j, -1.);
        let b = section(j, 1.);
        quad(m, [a[0], a[3], b[3], b[0]], WOOD);
    }
    for z in [-0.34, 0., 0.34] {
        block(m, p + V::new(0., 0.162, z), 0.63 - z * z, 0.038, 0.12, ROPE);
    }
    if shop {
        let mast = p + V::new(0., 0.17, -0.34);
        spar(m, mast, mast + V::Y * 1.21, 0.024, WOOD);
        let peak = mast + V::Y * 1.1;
        let tack = mast + V::Y * 0.21;
        let clew = tack + V::Z * 0.88;
        for (a, b, c) in [
            (peak, tack, PLASTER),
            (tack, clew, PLASTER),
            (clew, peak, BRICK),
        ] {
            m.tri(
                a.to_array(),
                b.to_array(),
                (tack + V::new(0.14, 0.28, 0.27)).to_array(),
                c,
            );
        }
    } else {
        for s in [-1., 1.] {
            let a = p + V::new(-0.11 * s, 0.25, -0.45);
            let b = p + V::new(0.11 * s, 0.245, 0.49);
            spar(m, a, b, 0.016, PLASTER);
            block(m, b, 0.081, 0.032, 0.186, OAK);
        }
    }
}

#[test]
fn private_berths_stay_in_their_half_channel_and_row() {
    for z in -120..120 {
        let (center, width) = landscape::reach(z as f32);
        for sign in [-1., 1.] {
            let water = V::new(center - sign * width, -1.324, z as f32);
            for distance in [1., 2., 3.] {
                let mut m = Mesh::default();
                pier(
                    &mut m,
                    water,
                    V::new(water.x - sign * distance, 0.55, water.z),
                    sign,
                    z % 2 == 0,
                );
                assert!(
                    !m.0.is_empty()
                        && m.0.iter().all(|v| {
                            (v[2] - water.z).abs() < 1.
                                && (center - v[0]) * sign > 0.
                                && v[1].is_finite()
                        })
                );
            }
        }
    }
}
