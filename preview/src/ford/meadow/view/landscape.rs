//! River and banks stay under the pick plane for road crossings.
use super::*;
use observer_sim::meadow::neighbors::{CAPITAL_X, JUNCTION_X, NORTH_Z};
pub(super) use observer_sim::meadow::river_reach as reach;
fn elevation(x: f32, z: f32) -> f32 {
    let edge = ((x.abs().max(z.abs()) - 124.) / 32.).clamp(0., 1.);
    let (c, w) = reach(z);
    let valley = (((x - c).abs() - w - 6.) / 26.).clamp(0., 1.);
    let folds = 12.
        + 5. * (x * 0.068 + z * 0.048).sin()
        + 4. * (z * 0.121 - x * 0.046).sin()
        + 2. * (x * 0.24 + z * 0.17).cos();
    let ridge = (x * 0.039 + z * 0.034).cos() * 0.5 + 0.5;
    let peaks = ((edge - 0.5) * 2.).max(0.)
        * (ridge * 0.76 + (x * 0.083 + z * 0.039).sin().abs().powi(3) * 0.49);
    let foothill = ((x.abs().max(z.abs()) - 124.) * 0.09).clamp(0., 1.)
        * (6. + 4. * (x * 0.12 + z * 0.09).sin())
        * valley;
    0.5 + foothill * 0.62 + edge * edge * valley * (folds * 0.38 + peaks * 6.)
}
fn backdrop(m: &mut Mesh, g: &Meadow) {
    let realms = g.city.reaches();
    let outer = |x: f32, z: f32| {
        let reach = realms[usize::from(x > 0.)];
        let dz = (z - f32::from(reach.latitude)).abs();
        let town = (x.abs() - CAPITAL_X).abs() - 21.;
        let street = if x.abs() <= CAPITAL_X { dz } else { 100. };
        let pass = if x.abs() <= JUNCTION_X + 4. {
            (z - NORTH_Z).abs()
        } else {
            100.
        };
        let turn = if z >= NORTH_Z - 4. && z <= f32::from(reach.latitude) + 4. {
            (x.abs() - JUNCTION_X).abs()
        } else {
            100.
        };
        let clearance = street.min(pass).min(turn).min(town.max(dz - 80.) + 5.);
        let relief = ((clearance - 5.) / 19.).clamp(0., 1.);
        0.5 + (elevation(x, z) - 0.5) * relief * (0.8 + reach.climate as f32 * 0.21)
    };
    for i in -68..68 {
        for j in -56..56 {
            if (-31..31).contains(&i) && (-31..31).contains(&j) {
                continue;
            }
            let p = |a: i32, b: i32| {
                let (x, z) = (a as f32 * 4., b as f32 * 4.);
                V::new(x, outer(x, z), z)
            };
            let a = p(i, j);
            let b = p(i, j + 1);
            let d = p(i + 1, j);
            let rock = (a.y - b.y).abs() + (a.y - d.y).abs();
            let parcel = noise(((i + 68) / 4 * 30 + (j + 56) / 3) as u32 + 971);
            let color = if (0.75..6.8).contains(&a.y) && rock < 2.6 && parcel > 0.41 {
                [16., 0.87, 1.5 + parcel]
            } else if a.y > 13. {
                [0.145, 0.128, 0.251]
            } else if rock > 3. {
                [0.22, 0.236, 0.29]
            } else if a.y > 7. {
                [0.068, 0.211, 0.136]
            } else {
                [16., 1. - a.y * 0.018, 0.22]
            };
            quad(m, [a, b, p(i + 1, j + 1), d], color);
        }
    }
    // Bands of cypress and field hedges follow the contours, with thinner
    // stands on the ridges and clumps where the tree line reaches the river.
    for i in 1..7200 {
        let x = (noise(i + 7800) - 0.5) * 514.;
        let z = (noise(i + 5678) - 0.5) * 407.;
        if x.abs().max(z.abs()) < 126. || (x - reach(z).0).abs() < 8. {
            continue;
        }
        let dz = (z - f32::from(realms[usize::from(x > 0.)].latitude)).abs();
        if (x.abs() - CAPITAL_X).abs() < 24. && dz < 81.
            || dz < 4. && x.abs() < CAPITAL_X
            || (x.abs() - JUNCTION_X).abs() < 5.
            || (z - NORTH_Z).abs() < 5.
        {
            continue;
        }
        let p = V::new(x, outer(x, z) - 0.7, z);
        if p.y > 12. || (x * 0.128).cos() + (z * 0.15).sin() < -0.61 {
            continue;
        }
        let h = 1.9 + noise(i) * 2.4;
        pine(m, p, h, 2);
    }
}
// The channel drops below the build plane and returns to the distant
// river at the playable boundary. Roads can cross on arches.
pub(super) fn drop_at(z: f32) -> f32 {
    ((124. - z.abs()) * 0.22).clamp(0., 1.85)
}
fn river(m: &mut Mesh) {
    let cross = |z: f32| {
        let (x, w) = reach(z);
        let y = 0.526 - drop_at(z);
        [V::new(x - w, y, z), V::new(x + w, y, z)]
    };
    for i in -220..220 {
        let z = i as f32;
        let [a, b] = cross(z);
        let [c, d] = cross(z + 1.);
        quad(m, [a, c, d, b], [-1., 0., 0.]);
        for (p, q, side) in [(a, c, -1.), (b, d, 1.)] {
            let k = V::X * side;
            let bank = |v: V| {
                v + k * (0.55 + 0.22 * (v.z * 2.73).cos()) + V::Y * (drop_at(v.z) * 0.53 - 0.024)
            };
            if (-124..124).contains(&i) {
                let lip = |v: V| V::new(v.x + side * 1.2, 0.5, v.z);
                let far = |v: V| V::new(124. * side, 0.5, v.z);
                quad(m, [bank(p), bank(q), lip(q), lip(p)], [16., 1.14, 0.29]);
                quad(m, [lip(p), lip(q), far(q), far(p)], [16., 1., 0.22]);
            }
            quad(m, [p, q, bank(q), bank(p)], [0.282, 0.235, 0.119]);
            let foam = |v: V| v - k * (0.039 + 0.025 * (v.z * 4.2).cos()) + V::Y * 0.004;
            quad(m, [p, q, foam(q), foam(p)], [0.57, 0.78, 0.61]);
        }
    }
}
fn highway(g: &Meadow, m: &mut Mesh) {
    let road = [0.53, 0.355, 0.185];
    let mid = reach(NORTH_Z).0;
    for side in [-1., 1.] {
        let edge = mid + side * 12.;
        let junction = side * JUNCTION_X;
        let span = (junction - edge).abs();
        rect(
            m,
            V::new((edge + junction) * 0.5, 0.542, NORTH_Z),
            span + 0.1,
            2.5,
            road,
        );
        let z = f32::from(g.city.reaches()[usize::from(side > 0.)].latitude);
        rect(
            m,
            V::new(junction, 0.544, (z + NORTH_Z) * 0.5),
            2.5,
            z - NORTH_Z + 2.5,
            road,
        );
        rect(
            m,
            V::new(side * (CAPITAL_X + 124.) * 0.5, 0.54, z),
            CAPITAL_X - 124.,
            2.5,
            road,
        );
        // Relay shelters and timber markers identify the two turnoffs.
        let shelter = V::new(junction + side * 4., 0.52, NORTH_Z + 4.);
        block(m, shelter, 3.3, 1.75, 2.5, PLASTER);
        roof(
            m,
            shelter + V::Y * 1.75,
            3.8,
            3.,
            1.05,
            if side < 0. { SLATE } else { BRICK },
        );
        block(m, shelter + V::new(0., 0., -1.26), 0.77, 1.3, 0.08, WOOD);
        for n in 0..=(span / 12.) as u32 {
            let at = V::new(edge + side * (n as f32 * 12.), 0.5, NORTH_Z - 1.67);
            block(m, at, 0.18, 0.59, 0.18, ROCK);
            block(m, at + V::Y * 0.59, 0.21, 0.14, 0.21, PLASTER);
        }
        for j in 0..7 {
            let at = V::new(junction - side * 1.77, 0.51, z - 6. - j as f32 * 16.);
            if at.z > NORTH_Z + 2. {
                block(m, at, 0.16, 0.84, 0.16, WOOD);
            }
        }
    }
}
fn bridge(m: &mut Mesh) {
    let p = V::new(reach(NORTH_Z).0, 0.49, NORTH_Z);
    rect(m, p + V::Y * 1.82, 12., 2.74, [0.54, 0.43, 0.32]);
    let stone = [0.48, 0.397, 0.312];
    for x in [-6., -2., 2., 6.] {
        m.ring((p + V::X * x).to_array(), 0.74, 0.51, 1.25, 7, ROCK);
        block(m, p + V::X * x, 0.7, 1.31, 3.26, ROCK);
    }
    for x in [-4., 0., 4.] {
        for i in 0..11 {
            let t = i as f32 - 5.;
            let h = 0.31 + 0.041 * t * t;
            block(
                m,
                p + V::new(x + t * 0.36, 1.8 - h, 0.),
                0.365,
                h,
                3.,
                stone,
            );
        }
    }
    for sign in [-1., 1.] {
        for i in 0..12 {
            block(
                m,
                p + V::new(sign * (6.25 + i as f32 * 0.5), 0., 0.),
                0.5,
                1.8 - i as f32 * 0.15,
                3.,
                stone,
            );
        }
        for x in -12..=12 {
            block(
                m,
                p + V::new(x as f32 * 0.5, 1.8, sign * 1.41),
                0.49,
                0.36,
                0.23,
                ROCK,
            );
        }
        for end in [-6., 6.] {
            let q = p + V::new(end, 1.8, sign * 1.41);
            block(m, q, 0.38, 1.21, 0.38, stone);
            block(m, q + V::Y * 1.21, 0.32, 0.52, 0.32, [1., 0.52, 0.088]);
            m.ring((q + V::Y * 1.73).to_array(), 0.38, 0., 0.44, 4, SLATE);
        }
    }
}
pub fn land(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    backdrop(&mut m, g);
    river(&mut m);
    g.relief.hills(&mut m);
    bridge(&mut m);
    if !g.city.region_independent() {
        highway(g, &mut m);
    }
    m
}
// Two offset rings give each boulder and branch a rounded shoulder.
// Projected silhouettes vary independently of their pigment.
fn cluster(m: &mut Mesh, p: V, scale: V, seed: u32, c: Color) {
    let leaf = c[0] == 15.;
    let shade = |factor: f32| {
        if leaf {
            [15., c[1] * factor, c[2]]
        } else {
            c.map(|v| v * factor)
        }
    };
    let spin = noise(seed) * std::f32::consts::TAU;
    let top = (p + V::new(0.13, 1., 0.08) * scale).to_array();
    let base = (p - V::Y * scale * 0.91).to_array();
    let mut ring = [([0.; 3], [0.; 3]); 6];
    for (k, (bottom, shoulder)) in ring.iter_mut().enumerate() {
        let angle = spin + k as f32 * std::f32::consts::FRAC_PI_3;
        let (a, b) = angle.sin_cos();
        let (x, z) = (angle + 0.44).sin_cos();
        let n = noise(seed.wrapping_add(k as u32));
        let f = 0.87 + n * 0.25;
        *bottom = (p + V::new(a * f, -0.31 + 0.27 * n, b * f) * scale).to_array();
        let w = if leaf {
            0.71 + 0.21 * n
        } else {
            0.82 - 0.18 * n
        };
        *shoulder = (p + V::new(x * w, 0.50 + 0.23 * n, z * w) * scale).to_array();
    }
    for k in 0..6 {
        let (lo, hi) = ring[k];
        let (l, h) = ring[(k + 1) % 6];
        m.tri(lo, base, l, shade(0.56));
        m.tri(lo, l, hi, shade(0.81));
        m.tri(hi, l, h, shade(0.94));
        m.tri(hi, h, top, shade(1.13));
    }
}
fn crown(m: &mut Mesh, p: V, r: f32, c: Color) {
    let seed = hash(p.x.to_bits() ^ p.z.to_bits().rotate_left(11));
    let n = noise(seed);
    let scale = V::new(1.1, 0.53 + 0.26 * n, 0.75 + n * 0.29) * r;
    cluster(m, p, scale, seed, c.map(|v| v * (0.89 + n * 0.21)));
}
pub(super) fn pine(m: &mut Mesh, p: V, h: f32, tiers: u32) {
    let seed = hash(p.x.to_bits() ^ p.z.to_bits().rotate_left(7)) % 50000;
    let breadth = 0.146 + 0.111 * noise(seed);
    let tilt = V::new(noise(seed + 5) - 0.5, 0., noise(seed + 7) - 0.5) * h * 0.138;
    let tiers = tiers + seed % 2;
    for j in 0..tiers {
        let t = j as f32 / tiers as f32;
        let ctr = p + V::Y * (0.16 + t * 0.63) * h + tilt * t;
        let top = (ctr
            + V::Y * h * (0.84 - t * 0.63).min(0.265 + 0.60 / tiers as f32)
            + tilt / tiers as f32)
            .to_array();
        let mut edge = [[0.; 3]; 12];
        for (k, q) in edge.iter_mut().enumerate() {
            let angle = k as f32 * std::f32::consts::FRAC_PI_6
                + t * std::f32::consts::PI
                + noise(seed + 9) * 2.;
            let (a, b) = angle.sin_cos();
            let n = noise(seed + 37 * j + k as u32);
            let f = if k.is_multiple_of(2) {
                0.83 + n * 0.32
            } else {
                0.63 + n * 0.16
            };
            *q = (ctr
                + V::new(a * f, 0.26 * n + 0.54 * (1. - f), b * f)
                    * (h * breadth * (1. - 0.72 * t)))
                .to_array();
        }
        for k in 0..12 {
            m.tri(
                edge[k],
                edge[(k + 1) % 12],
                top,
                [15., 0.65 + 0.43 * t + 0.39 * noise(seed + k as u32), 0.],
            );
        }
    }
}
fn bough(m: &mut Mesh, p: V, r: f32, light: f32, hue: f32, seed: u32) {
    let scale = V::new(
        1.,
        0.79 + noise(seed + 42) * 0.23,
        0.87 + 0.18 * noise(seed + 83),
    ) * r;
    cluster(m, p, scale, seed, [15., light, hue]);
    // Folded sprays catch light beyond the silhouette of each crown.
    if r > 0.55 && (p.x - reach(p.z).0).abs() < 11. {
        for i in 0..5 {
            let h = seed.wrapping_add(i * 31) % 100000;
            let (s, c) = (i as f32 * 2.4 + noise(seed) * 6.).sin_cos();
            let axis = V::new(s, 0., c);
            let height = noise(h + 7) * 1.1 - 0.24;
            let radial = (1. - height * height).sqrt();
            let root = p + scale * (axis * radial * 0.77 + V::Y * height * 0.85);
            let sprout = axis * (radial * 0.48) + V::Y * (height * 0.45 + 0.07);
            let width = V::new(c, 0., -s);
            for side in [-1., 1.] {
                let tip = root + (sprout + width * side * 0.22) * r;
                let mid = root.lerp(tip, 0.62);
                let a = mid + width * r * 0.125;
                let b = mid - width * r * 0.105;

                let hue_light = (0.95 + noise(h) * 0.38 + height * 0.17) * light;
                quad(
                    m,
                    [root, a, tip, b + V::Y * r * 0.119],
                    [15., hue_light, hue],
                );
            }
        }
    }
}
fn meadow(m: &mut Mesh, p: V, i: u32, wet: bool) {
    let color = match i % 5 {
        0 => [0.53, 0.167, 0.77],
        1 => [0.935, 0.109, 0.069],
        2 => [1., 0.934, 0.757],
        _ => [1., 0.631, 0.051],
    };
    for j in 0..6 {
        let r = i + 23 * j;
        let q = p + V::new(noise(r + 107) - 0.5, 0., noise(r + 18) - 0.5) * 0.79;
        let tip = q + V::new(
            0.07,
            (0.13 + noise(r) * 0.18) * if wet { 1.92 } else { 1. },
            0.055,
        );
        let width = if j % 2 == 0 { V::X } else { V::Z } * 0.086;
        m.tri(
            (q - width).to_array(),
            (q + width).to_array(),
            tip.to_array(),
            [0.216, 0.38, 0.04],
        );
        if j % 2 == 0 && noise(i + 11) > 0.42 {
            for sign in [1., -1.] {
                let wing = V::new(0.066, 0., 0.066 * sign);
                let stem = V::Y * 0.071;
                quad(m, [tip - stem, tip - wing, tip + stem, tip + wing], color);
            }
        }
    }
}
// Tessellate the vault between springers, then place each wedge on its
// own radial joint so sunlit facings stay legible at oblique street angles.
fn crossing(m: &mut Mesh, p: V, span: f32) {
    let radius = span * 0.5 - 0.23;
    let h = radius.min(1.14);
    let at = |j: f32, extra: f32| {
        let (s, c) = (j * std::f32::consts::PI / 17.).sin_cos();
        p + V::new((radius + extra) * c, -0.33 - h + (h + extra) * s, 0.)
    };
    for side in [-1., 1.] {
        let q = p + V::new((span * 0.5 - 0.115) * side, -2., 0.);
        block(m, q, 0.23, 1.97, 2., ROCK);
        for sign in [-1., 1.] {
            let z = V::Z * sign;
            let start = q + z * 0.85;
            m.ring(start.to_array(), 0.115, 0.10, 0.47, 8, ROCK);
            block(m, start + V::Y * 0.46, 0.23, 1.36, 0.29, ROCK);
        }
    }
    for j in 0..17 {
        let a = at(j as f32, 0.);
        let b = at(j as f32 + 1., 0.);
        let q = V::Z * 0.958;
        quad(m, [a - q, b - q, b + q, a + q], [0.158, 0.12, 0.118]);
        for z in [-1., 1.] {
            let face = V::Z * z;
            let roof = |v: V| V::new(v.x, p.y - 0.025, v.z);
            quad(
                m,
                [a + q * z, b + q * z, roof(b) + q * z, roof(a) + q * z],
                ROCK,
            );
            let width = if j == 8 { 0.274 } else { 0.218 };
            let stone = [0.526, 0.43, 0.313].map(|v| v * (0.89 + noise(j + 73) * 0.21));
            let x = j as f32 + 0.024;
            quad(
                m,
                [
                    at(x, 0.) + face,
                    at(x + 0.952, 0.) + face,
                    at(x + 0.952, width) + face,
                    at(x, width) + face,
                ],
                stone,
            );
        }
    }
}
// A pair of watch towers flanks the east landing of a stone bridge.
// Free land remains reclaimable by any player tool.
fn gate_site(g: &Meadow, row: Id) -> Option<Id> {
    let (cx, r) = reach(point(row * SIDE).z);
    let east = ((cx + r + 123.) * 0.5).floor() as Id + 1;
    let west = ((cx - r + 123.) * 0.5).ceil() as Id;
    let mut landing = row * SIDE + east;
    while river_tile(landing) || river_tile(landing + SIDE) || river_tile(landing - SIDE) {
        landing += 1;
    }
    let free = |a: Id| {
        !g.city.world.lots.contains_key(&a)
            && g.city.service_at(a).is_none()
            && !g.city.castle_reserved(a)
            && !g.city.world.strata.trees.contains(&a)
    };
    (east >= west + 3
        && east + 1 < SIDE
        && free(landing - SIDE)
        && free(landing + SIDE)
        && (row * SIDE + west..=landing + 1)
            .all(|a| g.city.world.lots.get(&a).is_some_and(|l| l.kind == Stone)))
    .then_some(landing)
}
fn watergate(m: &mut Mesh, p: V) {
    let wall = [0.57, 0.51, 0.40];
    let trim = [0.814, 0.654, 0.414];
    let azure = [0.029, 0.069, 0.235];
    let gold = [1., 0.61, 0.065];
    for s in [-1., 1.] {
        let foot = p + V::Z * s * 1.77;
        block(m, foot - V::Y * 2., 1.42, 5.25, 1.43, wall);
        for y in [0.06, 0.32, 2.76, 3.2] {
            block(m, foot + V::Y * y, 1.55, 0.123, 1.55, trim);
        }
        block(m, foot + V::Y * 3.32, 1.58, 0.87, 1.61, PLASTER);
        for x in [-1., 1.] {
            for z in [-0.725, 0., 0.725] {
                block(
                    m,
                    foot + V::new(x * 0.777, 3.31, z),
                    0.083,
                    0.89,
                    0.088,
                    WOOD,
                );
            }
            for z in [-0.36, 0.36] {
                let glass = foot + V::new(x * 0.8, 3.45, z);
                block(m, glass, 0.045, 0.46, 0.29, [0.035, 0.12, 0.145]);
                block(m, glass + V::Y * 0.44, 0.096, 0.077, 0.38, WOOD);
                block(m, glass - V::Y * 0.03, 0.123, 0.063, 0.42, WOOD);
            }
            let box_at = foot + V::new(x * 0.866, 3.35, 0.);
            block(m, box_at, 0.21, 0.114, 1.31, WOOD);
            for n in 0..10 {
                let at = box_at + V::new(x * 0.04, 0.124, 0.124 * n as f32 - 0.565);
                crown(m, at, 0.124, [0.15, 0.31, 0.024]);
                bloom(m, at + V::new(x * 0.078, 0.061, 0.), 0.096, n);
            }
            let banner = foot + V::new(x * 0.814, 1.04, 0.);
            block(m, banner, 0.048, 1.58, 0.62, azure);
            for k in [-1., 1.] {
                block(m, banner + V::Z * 0.305 * k, 0.062, 1.58, 0.033, gold);
            }
            block(m, banner + V::Y * 1.52, 0.085, 0.08, 0.91, gold);
            let sun = banner + V::Y * 0.91 + V::X * x * 0.032;
            for j in 0..16 {
                let a = j as f32 * std::f32::consts::FRAC_PI_8;
                let ray = |t: f32| V::new(0., t.sin(), t.cos());
                m.tri(
                    sun.to_array(),
                    (sun + ray(a) * 0.228).to_array(),
                    (sun + ray(a + 0.58) * 0.125).to_array(),
                    gold,
                );
            }
        }
        block(m, foot + V::Y * 4.12, 1.75, 0.135, 1.76, WOOD);
        for y in 0..5 {
            let t = y as f32;
            let b = foot + V::Y * (4.235 + t * 0.183);
            for j in 0..4 {
                let corner =
                    |i: usize| [V::X + V::Z, V::Z - V::X, -V::X - V::Z, V::X - V::Z][i % 4];
                let a = 0.975 - 0.18 * t;
                let r = a - 0.206;
                quad(
                    m,
                    [
                        b + corner(j) * a,
                        b + corner(j + 1) * a,
                        b + corner(j + 1) * r + V::Y * 0.206,
                        b + corner(j) * r + V::Y * 0.206,
                    ],
                    [18., 0.86, 0.],
                );
            }
        }
        m.ring((foot + V::Y * 5.14).to_array(), 0.107, 0., 0.439, 8, gold);
    }
    for i in 0..17 {
        let at = |k: f32, r: f32| {
            let (s, c) = (k * std::f32::consts::PI / 17.).sin_cos();
            p + V::new(0., 1.71 + r * s, r * c)
        };
        let a = at(i as f32, 1.062);
        let b = at(i as f32 + 1., 1.062);
        let edge = V::X * 0.55;
        quad(m, [a - edge, b - edge, b + edge, a + edge], ROCK);
        for s in [-1., 1.] {
            let q = edge * s;
            let top = |v: V| V::new(v.x, p.y + 3.35, v.z);
            quad(m, [a + q, b + q, top(b) + q, top(a) + q], wall);
            let q = q + V::X * s * 0.016;
            quad(
                m,
                [
                    a + q,
                    b + q,
                    at(i as f32 + 0.963, 1.32) + q,
                    at(i as f32, 1.32) + q,
                ],
                trim.map(|v| v * (0.77 + noise(i) * 0.34)),
            );
        }
    }
    block(m, p + V::Y * 3.29, 1.17, 0.15, 2.32, trim);
    for i in -2..=2 {
        block(
            m,
            p + V::new(0., 3.43, i as f32 * 0.437),
            1.12,
            0.26,
            0.249,
            wall,
        );
    }
}
pub(super) fn bloom(m: &mut Mesh, at: V, r: f32, i: u32) {
    let pink = if i.is_multiple_of(4) {
        [1., 0.65, 0.76]
    } else {
        [0.935, 0.046 + noise(i) * 0.194, 0.275]
    };
    let center = at + V::Y * r * 0.32;
    for n in 0..5 {
        let (s, c) = (n as f32 * std::f32::consts::TAU * 0.2 + noise(i) * 6.).sin_cos();
        let tip = at + V::new(s, 0.46 + 0.25 * c, c) * r;
        let mid = at.lerp(tip, 0.661);
        let wing = V::new(-c, 0., s) * r * 0.417;
        quad(m, [at, mid - wing, tip, mid + wing], pink);
    }
    m.ring(
        center.to_array(),
        r * 0.31,
        0.,
        r * 0.42,
        5,
        [1., 0.66, 0.057],
    );
}
fn parapet(m: &mut Mesh, p: V, light: bool) {
    block(m, p, 2., 0.34, 0.14, ROCK);
    for j in -2..=2 {
        block(
            m,
            p + V::new(j as f32 * 0.4, 0.34, 0.),
            0.394,
            0.085,
            0.192,
            [0.61, 0.51, 0.38],
        );
    }
    if light {
        block(m, p, 0.351, 0.54, 0.328, ROCK);
        block(m, p + V::Y * 0.54, 0.396, 0.065, 0.377, [0.63, 0.56, 0.41]);
        let q = p + V::Y * 0.605;
        m.ring(q.to_array(), 0.15, 0.085, 0.27, 7, WOOD);
        m.ring(
            (q + V::Y * 0.27).to_array(),
            0.085,
            0.156,
            0.21,
            6,
            [1., 0.60, 0.14],
        );
        m.ring(
            (q + V::Y * 0.48).to_array(),
            0.196,
            0.,
            0.26,
            6,
            [0.057, 0.112, 0.25],
        );
        let n = V::Z * ((p.z / 2.).round() * 2. - p.z).signum();
        let panel = p + n * 0.176 + V::Y * 0.515;
        let a = V::X * 0.141;
        quad(
            m,
            [
                panel - a,
                panel + a,
                panel + a - V::Y * 0.76,
                panel - a - V::Y * 0.76,
            ],
            [0.019, 0.063, 0.36],
        );
        let gold = [0.96, 0.53, 0.06];
        let center = panel - V::Y * 0.28 + n * 0.006;
        let b = V::Y * 0.14;
        quad(
            m,
            [center - a * 0.68, center + b, center + a * 0.68, center - b],
            gold,
        );
        for side in [-1., 1.] {
            let v = panel + a * side + n * 0.005;
            quad(
                m,
                [
                    v,
                    v + a * 0.13 * side,
                    v + a * 0.13 * side - V::Y * 0.76,
                    v - V::Y * 0.76,
                ],
                gold,
            );
        }
    } else {
        let side = if p.z.rem_euclid(2.) > 1. { 1. } else { -1. };
        for j in 0..7 {
            let pos = p + V::new(0.11 * j as f32 - 0.33, 0.44, side * 0.04);
            crown(m, pos, 0.114, [0.156, 0.31, 0.026]);
            bloom(m, pos + V::Y * 0.073, 0.094, j as u32);
        }
    }
}
pub fn groves(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    infrastructure(g, &mut m);
    if g.layer != 0 {
        return m;
    }
    let mut towers = std::collections::BTreeSet::new();
    if let Some((center, lo, hi)) = channel(g) {
        for z in lo..=hi {
            for x in -1..=1 {
                if let Some(id) = tile(
                    ((center.x + 123.) * 0.5) as i32 + x,
                    ((center.z + 123.) * 0.5) as i32 + z,
                ) {
                    towers.insert(id);
                }
            }
        }
    }
    // Keep natural growth clear of entrances and recovered masonry.
    for site in &g.city.world.wilds.ruins {
        let radius = site.former.map_or(1, |k| k.size() as i32 / 2);
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if let Some(i) = tile(
                    i32::from(site.at % SIDE) + dx,
                    i32::from(site.at / SIDE) + dz,
                ) {
                    if g.city.ruins_clear(i) {
                        towers.insert(i);
                    }
                }
            }
        }
    }
    for row in 1..SIDE - 1 {
        if let Some(landing) = gate_site(g, row) {
            watergate(&mut m, point(landing));
            towers.extend([landing - SIDE, landing + SIDE]);
        }
    }
    for id in 0..PLANE {
        if towers.contains(&id) {
            continue;
        }
        let base = point(id);
        let (center, w) = reach(base.z);
        let dist = (base.x - center).abs() - w;
        let lot = g.city.world.lots.get(&id);
        let reserved = g.city.surface_owner(id).is_some()
            || g.city.service_at(id).is_some()
            || g.city.castle_reserved(id)
            || g.city.world.strata.trees.contains(&id);
        if dist < 3. && (reserved || lot.is_some()) {
            if lot.is_some_and(|l| l.kind.road()) && dist < 0. {
                let wet_road = |x: i32| {
                    tile(x, i32::from(id / SIDE)).is_some_and(|tile| {
                        (point(tile).x - center).abs() < w
                            && g.city.world.lots.get(&tile).is_some_and(|l| l.kind.road())
                    })
                };
                let x = i32::from(id % SIDE);
                if !wet_road(x - 1) {
                    let n = (x..i32::from(SIDE)).take_while(|&t| wet_road(t)).count();
                    // Narrow the springers to the clear channel at both faces.
                    let left = base.x - 1.;
                    let right = left + n as f32 * 2.;
                    let mut from = left;
                    let mut to = right;
                    for z in [base.z - 1., base.z, base.z + 1.] {
                        let (cx, r) = reach(z);
                        from = from.max(cx - r);
                        to = to.min(cx + r);
                    }
                    if to - from < n as f32 {
                        from = left;
                        to = right;
                    }
                    for (a, b) in [(left, from), (to, right)] {
                        if b - a > 0.001 {
                            block(
                                &mut m,
                                V::new((a + b) * 0.5, base.y - 2., base.z),
                                b - a,
                                1.96,
                                2.,
                                ROCK,
                            );
                        }
                    }
                    let unit = (to - from) / n as f32;
                    let mut start = 0;
                    while start < n {
                        let length = if n - start == 4 {
                            2
                        } else {
                            (n - start).min(3)
                        };
                        crossing(
                            &mut m,
                            V::new(
                                from + unit * (start * 2 + length) as f32 * 0.5,
                                base.y,
                                base.z,
                            ),
                            unit * length as f32,
                        );
                        start += length
                    }
                }
            } else {
                block(&mut m, base - V::Y * 2.0, 2., 1.96, 2., ROCK);
            }
        }
        if reserved {
            continue;
        }
        let i = id as u32 + g.city.world.seed % 100_000;
        if let Some(lot) = lot {
            if lot.kind.road() && dist < 0. {
                for s in [-1., 1.] {
                    let next =
                        id.checked_add_signed(if s < 0. { -(SIDE as i16) } else { SIDE as i16 });
                    if next.is_some_and(|n| g.city.world.lots.contains_key(&n)) {
                        continue;
                    }
                    let post = base + V::new(0., 0., s * 0.92);
                    parapet(&mut m, post, id.is_multiple_of(2));
                }
            }
            continue;
        }
        if dist < 3. && harbor::finish_bank(&g.city, id, &mut m) {
            continue;
        }
        let mut p = base + V::new(noise(i + 33) - 0.5, -0.047, noise(i + 21) - 0.5);
        p.y += g.relief.rise(p);
        let (c, r) = reach(p.z);
        let dist = (p.x - c).abs() - r;
        let mid = 0.55 + 0.22 * (p.z * 2.73).cos();
        p.y -= drop_at(p.z)
            * (if dist < mid {
                1. - 0.53 * (dist / mid).max(0.)
            } else {
                0.47 * ((1.2 - dist) / (1.2 - mid)).max(0.)
            });
        if (1.18..5.2).contains(&dist) {
            // A ribbon of seed heads, star flowers and trailing grasses
            // follows the high-water mark on otherwise unclaimed parcels.
            for k in 0..[1, 4, 8, 12][g.visual_detail[3] as usize] {
                let seed = i + 47 * k;
                let pos = p + V::new(noise(seed + 24) - 0.5, 0., noise(seed + 84) - 0.5) * 1.47;
                let palette = [
                    [0.654, 0.339, 0.765],
                    [1., 0.73, 0.253],
                    [1., 0.824, 0.658],
                    [0.848, 0.148, 0.282],
                ];
                let pigment = palette[(i as usize / 3) % 4];
                for n in 0..6 {
                    let phase = seed + n * 19;
                    let (a, b) = (noise(phase) * std::f32::consts::TAU).sin_cos();
                    let offset = V::new(a, 0., b);
                    let q = pos + offset * noise(phase + 31) * 0.31;
                    let tip = q + offset * 0.09 + V::Y * (0.14 + 0.19 * noise(phase + 15));
                    let width = offset.cross(V::Y) * 0.038;
                    m.tri(
                        (q - width).to_array(),
                        (q + width).to_array(),
                        tip.to_array(),
                        [0.18, 0.39, 0.051],
                    );
                    if n < 3 && seed.is_multiple_of(3) {
                        let petal = V::X * 0.062;
                        let axis = V::new(0., 0.039, 0.038);
                        quad(
                            &mut m,
                            [tip - petal, tip + axis, tip + petal, tip - axis],
                            pigment,
                        );
                    }
                }
            }
        }
        if (1.42..4.1).contains(&dist) && noise(i + 187) > 0.60 {
            let q = p + V::Y * 0.14;
            for j in 0..4 {
                let v = q + V::new(
                    noise(i + 50 * j) - 0.5,
                    0.16 * noise(i + j),
                    noise(i + 9 * j) - 0.5,
                );
                bough(&mut m, v, 0.31 + 0.36 * noise(65 * i + j), 0.89, 2., i + j);
            }
            meadow(&mut m, q, i, false);
            continue;
        }
        if (-1.2..1.22).contains(&dist) {
            let mut q = p;
            let bank = (p.x - c).signum();
            q.x = c + bank * (r + 0.11);
            q.y = 0.525 - drop_at(p.z);
            for j in 0..8 {
                let z = p.z + (noise(i + 9 * j) - 0.5) * 2.;
                let (cx, rw) = reach(z);
                let height = noise(i + 27 * j);
                let v = V::new(
                    cx + bank * (rw + height * 1.15 - 0.08),
                    0.5 - (1. - height) * drop_at(z),
                    z,
                );
                let radius = 0.35 + noise(i + 14 * j) * 0.39;
                if j % 3 == 0 {
                    crown(&mut m, v, radius, [0.4, 0.333, 0.244]);
                } else {
                    bough(
                        &mut m,
                        v,
                        radius * 0.9,
                        0.77 + height * 0.24,
                        if j % 4 == 0 { 1. } else { 2. },
                        i + j,
                    );
                    if j % 2 == 0 {
                        meadow(&mut m, v + V::Y * radius * 0.31, i + j, false);
                    }
                }
            }
            for j in 0..3 {
                let a = noise(i + j * 3);
                let tip = q + V::Z * (a - 0.5) * 1.28 + V::X * (a - 0.81) * 0.63;
                crown(
                    &mut m,
                    tip,
                    0.23 + noise(i + j) * 0.41,
                    [0.35, 0.283, 0.192],
                );
            }
            meadow(&mut m, q, i, true);
            if dist < 0. {
                for j in 1..6 {
                    let pt = q + V::Z * (noise(i + 5 * j) - 0.5) * 0.85
                        - V::X * bank * (0.65 + noise(i + 7 * j) * 0.68)
                        + V::Y * (0.007 + 0.002 * j as f32);
                    m.ring(
                        pt.to_array(),
                        0.08 + 0.075 * noise(i + j),
                        0.,
                        0.021,
                        8,
                        [0.17, 0.338, 0.028],
                    );
                    if j == 3 {
                        m.ring(
                            (pt + V::Y * 0.02).to_array(),
                            0.076,
                            0.,
                            0.076,
                            6,
                            [0.98, 0.61, 0.58],
                        );
                    }
                }
            }
        }
        if dist < 0.25 {
            continue;
        }
        if g.city.wild_tree(id) {
            foliage::wild_tree(&mut m, p, i, g.visual_detail[2]);
            if noise(i + 323) > [1., 0.78, 0.54, 0.24][g.visual_detail[2] as usize] {
                crown(&mut m, p + V::Y * 0.17, 0.39, [0.143, 0.29, 0.032]);
                meadow(&mut m, p + V::X * 0.36, i, false);
            }
        } else if dist < 1.45 && noise(i) > 0.5 {
            crown(
                &mut m,
                p,
                0.25 + 0.27 * noise(i + 91),
                [0.356, 0.315, 0.218],
            );
        } else if noise(i + 630) > [0.99, 0.94, 0.85, 0.75][g.visual_detail[3] as usize]
            || dist < 1.6
        {
            meadow(&mut m, p, i, dist < 1.6)
        }
    }
    m
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arch_clears_water_and_sits_beneath_road() {
        let mut m = Mesh::default();
        crossing(&mut m, V::Y * 0.55, 2.);
        assert!(m
            .0
            .iter()
            .all(|v| v[1] < 0.55 && v[0].abs() <= 1. && v[2].abs() <= 1.));
        assert!(m
            .0
            .iter()
            .filter(|v| v[0].abs() < 0.2)
            .all(|v| v[1] > 0.526 - drop_at(0.)));
    }
    #[test]
    fn gate_yields_to_building_marks() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        g.city
            .edit(tile(20, 48).unwrap(), tile(45, 48).unwrap(), Stone);
        let id = gate_site(&g, 48).unwrap();
        g.city.edit(id + SIDE, id + SIDE, Homes);
        assert!(gate_site(&g, 48).is_none());
    }
    #[test]
    fn foliage_budget() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let g = Meadow::new(&t);
        let mesh = groves(&g);
        assert!(mesh.0.len() < 1_250_000, "{} vertices", mesh.0.len());
        assert!(mesh.0.iter().flatten().all(|v| v.is_finite()));
    }
    #[test]
    fn no_river_or_slope_above_the_pick_plane() {
        let mut m = Mesh::default();
        river(&mut m);
        assert!(m.0.iter().all(|v| v[1] < point(0).y));
        for i in 0..PLANE {
            let p = point(i);
            assert_eq!(elevation(p.x, p.z), 0.5);
        }
    }
}
