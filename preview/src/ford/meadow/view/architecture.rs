//! Road-oriented structures. The parcel transform rotates the entire local kit.
use super::*;
const JADE: Color = [0.025, 0.328, 0.234];
const GLASS: Color = [0.035, 0.12, 0.145];
const GLOW: Color = [19., 1., 0.];
const OAK: Color = [0.122, 0.048, 0.024];

// Split at the same tile edges and diagonals used by Relief::rise.
// Interpolating heights across a ridge would bury part of a lane.
fn road_triangle(m: &mut Mesh, vertices: [[f32; 6]; 3]) {
    for axis in 0..3 {
        let d = vertices.map(|v| match axis {
            0 => v[0] + SIDE as f32,
            1 => v[2] + SIDE as f32,
            _ => v[0] - v[2],
        });
        let lo = d.into_iter().fold(f32::INFINITY, f32::min);
        let cut = ((lo + 0.0001) * 0.5).floor() * 2. + 2.;
        if !d.iter().any(|&x| x > cut + 0.0001) {
            continue;
        }
        for i in 0..3 {
            let j = (i + 1) % 3;
            if d[i].min(d[j]) >= cut - 0.0001 || d[i].max(d[j]) <= cut + 0.0001 {
                continue;
            }
            let [a, b, c] = [vertices[i], vertices[j], vertices[(j + 1) % 3]];
            let t = (cut - d[i]) / (d[j] - d[i]);
            let p = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
            road_triangle(m, [a, p, c]);
            road_triangle(m, [p, b, c]);
            return;
        }
    }
    m.0.extend(vertices);
}

// Two half-segments sharing a quadratic tangent at each tile boundary.
// The transverse coordinate rides in the dirt material for tire tracks and grass.
fn curved_way(m: &mut Mesh, city: &City, id: Id, stone: bool) {
    let start = m.0.len();
    let fit_to_ground = |m: &mut Mesh| {
        let triangles = m.0.split_off(start);
        for tri in triangles.as_chunks::<3>().0 {
            road_triangle(m, *tri);
        }
    };
    let mid = roads::center(city, id);
    let ink = [17., 1., if stone { 1. } else { -0.02 }];
    let radius = if stone { 0.82 } else { 0.9 };
    let spoke = |i: Id| {
        let dest = roads::center(city, i);
        if city.world.bends.contains_key(&i) {
            mid.lerp(dest, 0.5)
        } else {
            dest
        }
    };
    let mut legs = adjacent(id).filter(|i| city.world.lots.get(i).is_some_and(|l| l.kind.road()));
    let (one, two, three) = (legs.next(), legs.next(), legs.next());
    let strip = |m: &mut Mesh, a: V, b: V, na: V, nb: V| {
        for s in [-1., 1.] {
            let start = m.0.len();
            quad(m, [a, a + na * s, b + nb * s, b], ink);
            if !stone {
                for i in [1, 2, 4] {
                    m.0[start + i][5] = -1.02;
                }
            }
        }
    };
    let normal = |v: V| V::new(-v.z, 0., v.x).normalize_or_zero() * radius;
    if let (Some(first), Some(last), None) = (one, two, three) {
        let (a, b) = (spoke(first), spoke(last));
        let mut prev = (a, normal(mid - a));
        for j in 1..=8 {
            let t = j as f32 / 8.;
            let (l, r) = (a.lerp(mid, t), mid.lerp(b, t));
            let next = (l.lerp(r, t), normal(r - l));
            strip(m, prev.0, next.0, prev.1, next.1);
            prev = next;
        }
        fit_to_ground(m);
        return;
    }
    let ends: Vec<_> = [one, two, three]
        .into_iter()
        .flatten()
        .chain(legs)
        .map(spoke)
        .collect();
    for &b in &ends {
        let n = normal(b - mid);
        strip(m, mid, b, n, n);
    }
    let edge = |i: usize| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 24.).sin_cos();
        mid + V::new(c, 0., s) * radius
    };
    for j in 0..24 {
        m.tri(
            mid.to_array(),
            edge(j + 1).to_array(),
            edge(j).to_array(),
            ink,
        );
    }
    fit_to_ground(m);
    // A shoulder shared with another branch is part of the roadway.
    if !stone {
        for v in &mut m.0[start..] {
            let p = V::new(v[0], v[1], v[2]) - mid;
            v[5] = -0.02 - p.length().min(radius) / radius;
            for &end in &ends {
                let leg = end - mid;
                let t = (p.dot(leg) / leg.length_squared()).clamp(0., 1.);
                v[5] = v[5].max(-0.02 - (p - leg * t).length() / radius);
            }
        }
    }
}

// These additions use the same street-facing frame as the cottage and its doors.
pub(super) fn adorn(m: &mut Mesh, p: V, w: f32, style: u8) {
    if style == 1 {
        for s in [-1., 1.] {
            let tower = p + V::new(0.67 * s, 0., 0.63);
            for i in 0..5 {
                let level = tower + V::Y * (0.177 * i as f32);
                let d = if i % 2 == 0 { 0.29 } else { 0.246 };
                block(m, level, d, 0.175, d, ROCK);
            }
            block(m, tower + V::Y * 0.889, 0.32, 0.09, 0.31, SLATE);
            m.ring(
                (tower + V::Y * 0.98).to_array(),
                0.16,
                0.055,
                0.15,
                4,
                [0.88, 0.42, 0.04],
            );
        }
    } else if style == 2 {
        for s in [-1., 1.] {
            let foot = p + V::new(0.7 * s, 0., 0.65);
            let tip = p + V::new(0.18 * s, 1.44, 0.78);
            let elbow = foot + V::new(-0.16 * s, 0.92, 0.04);
            crate::actors::rod(m, foot, elbow, 0.083, 0.062, WOOD);
            crate::actors::rod(m, elbow, tip, 0.062, 0.018, WOOD);
            for j in 0..4 {
                let a = elbow.lerp(tip, j as f32 / 4.);
                m.ring(a.to_array(), 0.144, 0.018, 0.208, 6, [0.036, 0.39, 0.153]);
                m.ring(
                    (a - V::Y * 0.164).to_array(),
                    0.044,
                    0.092,
                    0.16,
                    6,
                    [0.56, 0.22, 0.69],
                );
            }
            let b = p + V::new((w - 0.16) * s, 0., 0.51);
            m.ring(b.to_array(), 0.147, 0.066, 0.58, 6, ROCK);
            m.ring(
                (b + V::Y * 0.58).to_array(),
                0.105,
                0.,
                0.218,
                6,
                [0.044, 0.84, 0.72],
            );
        }
    }
}

pub(super) fn pennant(m: &mut Mesh, p: V, w: f32, r: ZoneRule) {
    if r.mode == 0 {
        return;
    }
    let base = p + V::new(-w + 0.08, 0., 0.887);
    block(m, base, 0.05, 1.28, 0.05, WOOD);
    m.ring(
        (base + V::Y * 1.28).to_array(),
        0.066,
        0.,
        0.129,
        5,
        [0.91, 0.53, 0.051],
    );
    let mut edge = base + V::Y * 1.24;
    for (j, &tint) in zoning::HERALDRY.iter().enumerate() {
        if r.mask & (1 << j) == 0 {
            continue;
        }
        let next = edge + V::new(0.49, -0.043, 0.04) / r.mask.count_ones() as f32;
        quad(
            m,
            [edge, next, next - V::Y * 0.28, edge - V::Y * 0.28],
            tint,
        );
        edge = next;
    }
    let emblem = base + V::new(0.239, 1.066, 0.026);
    if r.mode == 2 {
        block(m, emblem, 0.081, 0.072, 0.033, PLASTER);
    } else {
        m.ring(emblem.to_array(), 0.072, 0., 0.096, 4, PLASTER);
    }
}

fn way(m: &mut Mesh, p: V, id: Id, k: Use, city: &City) {
    // Dressed frontage is cosmetic. Keep the player's transport class,
    // routing graph and bridge permissions intact.
    let improved = k == Road
        && floor(id) == 0
        && !city.world.bends.contains_key(&id)
        && city.world.finance.housing.as_ref().is_some_and(|m| {
            adjacent(id).any(|n| {
                let h = city.root(n);
                m.grade(h) > 0
                    && m.rating(h) >= 50
                    && m.wear(h) < 2
                    && city.world.plots.get(&h).is_some_and(|p| p.front == id)
            })
        });
    let stone = k == Stone || improved;
    if city.world.bends.contains_key(&id) {
        curved_way(m, city, id, stone);
        return;
    }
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
    // Encode the open ends of a dirt lane for continuous ruts through
    // bends. Ordinary paths use zero and retain their packed-earth finish.
    let mask = [(1, 0), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .enumerate()
        .fold(0u32, |bits, (i, (x, z))| {
            bits | (u32::from(connected(x, z)) << i)
        });
    let material = if stone { 1. } else { (mask + 1) as f32 / 40. };
    let ink = |value| [17. + side as f32 * 0.1, value, material];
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
            if stone {
                strip(m, 0.91, 0.004, 0.18, ink(0.72));
                for i in 0..5 {
                    let q = p + outward * 0.91 + along * (i as f32 * 0.4 - 0.8) + V::Y * 0.017;
                    let c = [0.52, 0.436, 0.355].map(|v| v * (0.90 + 0.26 * noise(id as u32 + i)));
                    if x_edge {
                        rect(m, q, 0.15, 0.383, c)
                    } else {
                        rect(m, q, 0.383, 0.15, c)
                    }
                }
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
    let state = if k == Homes {
        Facade {
            craft: city.house_craft(id),
            ..Facade::at(city, id)
        }
    } else {
        Facade::default()
    };
    if l.built() || state.vacancy.is_some() {
        let input = parcels::Input {
            p,
            kind: k,
            dims: (w, d),
            repaired: k == Homes && roof_date(city, id).is_some(),
            state,
        };
        parcels::draw(m, id, input);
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
    let stage = l.progress;
    block(m, p, 1.47, 0.12, 1.28, ROCK);
    if stage == 1 {
        for i in 0..3 {
            block(
                m,
                p + V::new(0., 0.12 + i as f32 * 0.105, -0.36),
                1.29,
                0.095,
                0.17,
                WOOD,
            );
        }
        return;
    }
    for x in [-0.70, 0.70] {
        for z in [-0.58, 0.58] {
            block(m, p + V::new(x, 0., z), 0.09, 1.42, 0.09, WOOD);
        }
        block(m, p + V::new(x, 1.35, 0.), 0.09, 0.1, 1.25, WOOD);
    }
    for z in [-0.58, 0.58] {
        block(m, p + V::new(0., 1.35, z), 1.49, 0.1, 0.1, WOOD);
    }
    if stage >= 3 {
        let h = if stage == 3 { 0.59 } else { 1.25 };
        block(m, p + V::Y * 0.12, 1.34, h, 1.12, PLASTER);
        block(m, p + V::new(0., 0.12, 0.57), 0.41, h.min(1.06), 0.06, WOOD);
    }
    if stage >= 5 {
        roof(m, p + V::Y * 1.45, 1.65, 1.44, 0.66, BRICK);
    }
}

// Thin decorative panels avoid four hidden faces for every trim and window.
fn face(m: &mut Mesh, q: V, u: V, v: V, c: Color) {
    quad(m, [q - u - v, q + u - v, q + u + v, q - u + v], c);
}
fn roof_line(p: V, h: f32, s: f32) -> [V; 4] {
    [(0.926, 0.), (0.642, 0.185), (0.29, 0.535), (0., 1.)]
        .map(|(x, y)| p + V::new(s * x, y * h, 0.))
}

fn steep(m: &mut Mesh, p: V, h: f32, clay: Color, wall: Color, repaired: bool) {
    let apex = p + V::Y * h;
    for s in [-1., 1.] {
        let end = p + V::Z * 0.66 * s;
        // Build the infill along the same swept profile as the rafters.
        for dir in [-1., 1.] {
            let corners = roof_line(end, h, dir);
            for pair in corners.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let base = |v: V| V::new(v.x, end.y, v.z);
                if a.y == end.y {
                    m.tri(base(a).to_array(), b.to_array(), base(b).to_array(), wall);
                } else {
                    quad(m, [base(a), base(b), b, a], wall);
                }
            }
        }
        // A split truss and bright infill at the face of the gable.
        let fascia = end + V::Z * (0.016 * s);
        for a in [-1., 1.] {
            let foot = fascia + V::X * (0.58 * a);
            let shoulder = fascia + V::new(a * 0.044, 0.434 * h, 0.);
            let width = V::Y * 0.035;
            quad(
                m,
                [
                    foot - width,
                    foot + width,
                    shoulder + width,
                    shoulder - width,
                ],
                OAK,
            );
        }
        face(
            m,
            fascia + V::Y * (h * 0.445),
            V::X * 0.348,
            V::Y * 0.027,
            OAK,
        );
        face(
            m,
            fascia + V::Y * (h * 0.616) + V::Z * 0.009 * s,
            V::X * 0.094,
            V::Y * h * 0.116,
            GLASS,
        );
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
        let line = roof_line(p, h, s);
        if repaired {
            // The new tiles straddle the same rafters on either side of
            // the ridge. Break the seam at the next course down.
            let lift = V::Y * 0.008;
            let replacement = [18., 1.34, if clay[2] == 0. { 4. } else { 0. }];
            for (a, b, start) in [
                (line[1].lerp(line[2], 0.26), line[2], 0.43),
                (line[2], line[2].lerp(line[3], 0.63), 0.33),
            ] {
                let edge = V::Z * 0.727;
                let seam = V::Z * start;
                quad(
                    m,
                    [
                        a + seam + lift,
                        a + edge + lift,
                        b + edge + lift,
                        b + seam + lift,
                    ],
                    replacement,
                );
            }
        }
        let run = V::Z * 0.776;
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            quad(m, [a - run, a + run, b + run, b - run], clay);
            for z in [-1., 1.] {
                let f = a + run * z;
                let g = b + run * z;
                quad(m, [f, g, g - V::Y * 0.085, f - V::Y * 0.085], OAK);
                if z < 0. {
                    continue;
                }
                let detail = V::Z * z * 0.004 - V::Y * 0.019;
                quad(
                    m,
                    [
                        f + detail,
                        g + detail,
                        g + detail - V::Y * 0.021,
                        f + detail - V::Y * 0.021,
                    ],
                    WOOD,
                );
                quad(
                    m,
                    [
                        f - V::Y * 0.085,
                        g - V::Y * 0.085,
                        g - V::Y * 0.085 - V::Z * z * 0.116,
                        f - V::Y * 0.085 - V::Z * z * 0.116,
                    ],
                    OAK,
                );
            }
        }
        face(m, line[0] - V::Y * 0.042, run, V::Y * 0.043, OAK);
    }
    // A half-round ridge with flared caps projects past both gable ends.
    // Use the same clay family as the slopes, even on the rotated houses.
    let profile = |i: usize| {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        V::new(cos * 0.091, sin * 0.109, 0.)
    };
    let ridge = apex - V::Y * 0.051;
    let span = V::Z * 0.728;
    for i in 0..4 {
        let a = profile(i);
        let b = profile(i + 1);
        quad(
            m,
            [
                ridge + a - span,
                ridge + b - span,
                ridge + b + span,
                ridge + a + span,
            ],
            clay,
        );
        for sign in [-1., 1.] {
            let start = ridge + span * sign;
            let cap = ridge + V::Z * (0.851 * sign) + V::Y * 0.013;
            let u = cap + a * 1.21;
            let v = cap + b * 1.21;
            quad(m, [start + a, start + b, v, u], clay);
            m.tri(cap.to_array(), u.to_array(), v.to_array(), WOOD);
        }
    }
}

// Curved fanlights over a rectangular pane. The frame and glass share a spring line.
fn arched(m: &mut Mesh, p: V, along: V, out: V, w: f32, h: f32) {
    for (r, height, offset, paint) in [(w, h, 0., WOOD), (w * 0.76, h - 0.036, 0.008, GLASS)] {
        let base = p + out * offset;
        let rise = r * 0.69;
        let top = base + V::Y * (height - rise);
        face(
            m,
            base - V::Y * rise * 0.5,
            along * r,
            V::Y * (height - rise * 0.5),
            paint,
        );
        let arc = |i: usize| {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            top + along * (r * c) + V::Y * (rise * s)
        };
        for i in 0..4 {
            m.tri(
                top.to_array(),
                arc(i).to_array(),
                arc(i + 1).to_array(),
                paint,
            );
        }
    }
    face(m, p + out * 0.014, along * 0.012, V::Y * (h - 0.028), WOOD);
    face(
        m,
        p + out * 0.014 + V::Y * (h * 0.26),
        along * (w * 0.77),
        V::Y * 0.012,
        WOOD,
    );
}

// Projecting attic with its own pitched roof, flashing and mullion.
// Local X points down the slope and local Z follows the main ridge.
fn dormer(m: &mut Mesh, p: V, pitch: f32, side: f32, clay: Color, wall: Color) {
    let x = V::X * side;
    let sill = p + x * 0.67 + V::Y * (0.147 * pitch);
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
    face(m, q, V::Z * 0.184, V::Y * pitch * 0.236, wall);
    arched(m, q + x * 0.006, V::Z, x, 0.146, pitch * 0.225);
}

// A projecting bay and its own small, steep ridge break up the street wall.
fn oriel(m: &mut Mesh, p: V, h: f32, clay: Color, wall: Color) {
    let up = V::Y * (0.5 * h);
    face(m, p + up + V::Z * 0.806, V::X * 0.258, up, wall);
    face(
        m,
        p + V::new(0., 0.073, 0.816),
        V::X * 0.276,
        V::Y * 0.073,
        ROCK,
    );
    if h > 1.4 {
        face(
            m,
            p + V::new(0., 0.944, 0.818),
            V::X * 0.268,
            V::Y * 0.036,
            OAK,
        );
    }
    let f = p + V::new(0., h, 0.81);
    let peak = f + V::Y * 0.416;
    for s in [-1., 1.] {
        face(
            m,
            p + up + V::new(s * 0.258, 0., 0.704),
            V::Z * 0.102,
            up,
            OAK,
        );
        face(
            m,
            p + up + V::new(s * 0.239, 0., 0.82),
            V::X * 0.022,
            up,
            OAK,
        );
        let a = f + V::X * s * 0.313;
        m.tri(f.to_array(), a.to_array(), peak.to_array(), wall);
        let b = a + V::Z * 0.131;
        let c = peak + V::Z * 0.131;
        quad(m, [b, c, c - V::Z * 0.566, b - V::Z * 0.566], clay);
        quad(m, [b, c, c - V::Y * 0.061, b - V::Y * 0.061], OAK);
        face(
            m,
            b - V::Y * 0.03 - V::Z * 0.283,
            V::Y * 0.03,
            V::Z * 0.283,
            WOOD,
        );
    }
    face(m, f + V::Z * 0.011, V::X * 0.289, V::Y * 0.034, OAK);
    face(
        m,
        f + V::new(0., 0.161, 0.013),
        V::X * 0.021,
        V::Y * 0.18,
        OAK,
    );
    face(
        m,
        peak + V::Z * 0.132 - V::Y * 0.026,
        V::X * 0.036,
        V::Y * 0.034,
        WOOD,
    );
}

fn portal(m: &mut Mesh, p: V) {
    let q = p + V::Y * 0.485;
    let iron = [0.043, 0.031, 0.025];
    face(m, q - V::Y * 0.206, V::X * 0.158, V::Y * 0.206, WOOD);
    for s in [-1., 1.] {
        face(
            m,
            p + V::new(s * 0.185, 0.28, 0.036),
            V::X * 0.032,
            V::Y * 0.206,
            OAK,
        );
        face(
            m,
            p + V::new(s * 0.053, 0.28, 0.005),
            V::X * 0.005,
            V::Y * 0.205,
            OAK,
        );
        face(
            m,
            p + V::new(-0.076, 0.292 + s * 0.137, 0.009),
            V::X * 0.078,
            V::Y * 0.015,
            iron,
        );
    }
    face(
        m,
        p + V::new(0.1, 0.287, 0.022),
        V::X * 0.019,
        V::Y * 0.019,
        [0.93, 0.48, 0.076],
    );
    let spoke = |i| {
        let (sin, cos) = (std::f32::consts::PI * i as f32 / 6.).sin_cos();
        V::new(cos, sin, 0.)
    };
    for i in 0..6 {
        let a = spoke(i);
        let b = spoke(i + 1);
        m.tri(
            q.to_array(),
            (q + a * 0.159).to_array(),
            (q + b * 0.159).to_array(),
            GLASS,
        );
        let edge = q + V::Z * 0.036;
        quad(
            m,
            [
                edge + a * 0.154,
                edge + b * 0.154,
                edge + b * 0.217,
                edge + a * 0.217,
            ],
            OAK,
        );
        quad(
            m,
            [
                q + a * 0.154,
                q + b * 0.154,
                edge + b * 0.154,
                edge + a * 0.154,
            ],
            WOOD,
        );
        if i % 2 == 1 {
            m.tri(
                (q + V::Z * 0.004).to_array(),
                (q + a * 0.157 + V::Z * 0.004).to_array(),
                (q + a * 0.133 + b * 0.024 + V::Z * 0.004).to_array(),
                WOOD,
            );
        }
    }
    face(m, q + V::Z * 0.007, V::X * 0.159, V::Y * 0.015, OAK);
}

fn flowers(m: &mut Mesh, q: V, out: V, along: V, key: u32) {
    let d = out * 0.061;
    let w = along * 0.213;
    let y = V::Y * 0.044;
    face(m, q + d, w, y, WOOD);
    face(m, q + y, w, d, OAK);
    for s in [-1., 1.] {
        face(m, q + w * s, d, y, OAK);
    }
    let petal = [[0.91, 0.032, 0.075], [1., 0.598, 0.06], [0.94, 0.197, 0.41]];
    for i in 0..4 {
        let seed = key.wrapping_add(i);
        let r = noise(seed);
        let v = q + along * ((i as f32 - 1.5) * 0.109) + V::Y * (0.034 + r * 0.049) + d;
        face(
            m,
            v,
            along * 0.061 + V::Y * (0.033 - r * 0.062),
            out * 0.038 - V::Y * 0.064,
            [0.052 + r * 0.072, 0.208 + r * 0.192, 0.023],
        );
        face(
            m,
            v + out * 0.037 + V::Y * 0.014,
            along * 0.027 + V::Y * 0.016,
            V::Y * 0.027 - along * 0.016 - out * 0.012,
            petal[(seed % 3) as usize],
        );
    }
}

mod parcels;
#[derive(Default, Clone, Copy, PartialEq)]
pub(super) struct Facade {
    craft: u8,
    pub grade: u8,
    pub storeys: usize,
    pub features: u8,
    pub house: u32,
    pub culture: u8,
    pub wear: u8,
    pub vacancy: Option<bool>,
}
impl Facade {
    pub fn at(city: &City, id: Id) -> Self {
        let mut facade = city
            .world
            .finance
            .housing
            .as_ref()
            .map_or_else(Self::default, |m| Self {
                grade: m.grade(id),
                storeys: city.home_storeys(id),
                features: m.features(id),
                house: city.heraldry(id),
                culture: if city.elves(id) {
                    2
                } else {
                    u8::from(city.family(id).1)
                },
                wear: m.wear(id),
                vacancy: m.vacancy(id, city.world.ticks).filter(|_| m.wear(id) > 0),
                craft: 0,
            });
        if floor(id) == 0 {
            facade.storeys = facade.storeys.max(1);
            facade.craft = city.home_design(id);
        }
        facade
    }
}
pub(super) fn cottage(m: &mut Mesh, p: V, k: Use, id: Id, repaired: bool) {
    residence(m, p, k, id, repaired, Facade::default());
}
// Work in attic coordinates so ornaments follow both ridge orientations.
fn ridge_craft(m: &mut Mesh, peak: V, craft: u8) {
    let brass = [0.94, 0.46, 0.09];
    match craft {
        1 => {
            // Stepped slate shoulders with copper bands and a capped smoke vent.
            for sign in [-1., 1.] {
                let end = peak + V::Z * (sign * 0.70);
                for i in -2i32..=2 {
                    let h = i.abs() as f32;
                    block(
                        m,
                        end + V::new(i as f32 * 0.16, -0.12 - h * 0.20, 0.),
                        0.17,
                        0.32,
                        0.15,
                        SLATE,
                    );
                    block(
                        m,
                        end + V::new(i as f32 * 0.16, 0.20 - h * 0.20, 0.),
                        0.18,
                        0.04,
                        0.16,
                        brass,
                    );
                }
            }
        }
        2 => {
            // Curved leaf finials bracketing a golden spine.
            block(m, peak - V::Y * 0.05, 0.09, 0.13, 1.48, brass);
            for sign in [-1., 1.] {
                let foot = peak + V::Z * (sign * 0.59);
                for side in [-1., 1.] {
                    let axis = V::Z * sign;
                    let mid = foot + V::Y * 0.23 + axis * 0.13;
                    let tip = foot + V::Y * 0.53 + axis * 0.10;
                    let edge = mid + V::X * (side * 0.14);
                    for [a, b, c] in [[foot, mid, edge], [mid, tip, edge]] {
                        let dye = if side > 0. {
                            [0.07, 0.54, 0.34]
                        } else {
                            [0.35, 0.72, 0.26]
                        };
                        m.tri(a.to_array(), b.to_array(), c.to_array(), dye);
                        m.tri(c.to_array(), b.to_array(), a.to_array(), dye);
                    }
                }
            }
        }
        3 => {
            // Copper lantern cupola with clerestory lights.
            block(m, peak - V::Y * 0.17, 0.38, 0.24, 0.44, OAK);
            block(m, peak + V::Y * 0.07, 0.25, 0.19, 0.31, GLOW);
            for s in [-1., 1.] {
                for t in [-1., 1.] {
                    block(
                        m,
                        peak + V::new(0.13 * s, 0.05, 0.16 * t),
                        0.045,
                        0.24,
                        0.045,
                        brass,
                    );
                }
            }
            block(m, peak + V::Y * 0.26, 0.4, 0.06, 0.46, JADE);
            block(m, peak + V::Y * 0.32, 0.23, 0.075, 0.29, brass);
        }
        4 => {
            // Low planted ridge with clay pots and flowering herbs.
            block(m, peak - V::Y * 0.095, 0.24, 0.13, 1.37, WOOD);
            for i in -3..=3 {
                let pot = peak + V::new(0., 0.035, i as f32 * 0.193);
                block(m, pot, 0.168, 0.075, 0.142, BRICK);
                block(
                    m,
                    pot + V::Y * 0.075,
                    0.19,
                    0.086,
                    0.16,
                    [0.41, 0.59, 0.123],
                );
                block(m, pot + V::Y * 0.161, 0.069, 0.051, 0.074, brass);
            }
        }
        5 => {
            // Paired scales with a sweep of flame-shaped copper spines.
            block(m, peak - V::Y * 0.09, 0.134, 0.135, 1.41, BRICK);
            for i in -3i32..=3 {
                let base = peak + V::Z * (i as f32 * 0.188);
                let tip = base + V::new(0., 0.21 + 0.081 * i.abs() as f32, 0.14);
                for side in [-1., 1.] {
                    let edge = base + V::new(side * 0.141, -0.17, -0.072);
                    let back = base - V::Z * 0.11;
                    m.tri(edge.to_array(), back.to_array(), tip.to_array(), brass);
                    m.tri(edge.to_array(), tip.to_array(), back.to_array(), brass);
                }
            }
        }
        6 => {
            // Twin heavy timber lintels rising beyond the gable.
            for sign in [-1., 1.] {
                let end = peak + V::Z * (0.62 * sign);
                for i in -2i32..=2 {
                    block(
                        m,
                        end + V::new(0.145 * i as f32, -0.13, 0.),
                        0.148,
                        0.22 + 0.098 * i.abs() as f32,
                        0.172,
                        OAK,
                    );
                }
                block(m, end + V::Y * 0.025, 0.82, 0.052, 0.205, brass);
            }
        }
        7 => {
            // Offset copper flues and a narrow service duct.
            block(m, peak - V::Y * 0.08, 0.14, 0.142, 1.351, SLATE);
            for i in 0..3 {
                let at = peak + V::Z * (0.264 * i as f32 - 0.4);
                let h = 0.18 + 0.091 * i as f32;
                block(m, at, 0.127, h, 0.127, brass);
                block(m, at + V::Y * h, 0.195, 0.057, 0.195, JADE);
                block(m, at + V::Y * (h + 0.057), 0.108, 0.016, 0.108, OAK);
            }
        }
        _ => {}
    }
}
#[test]
fn ridge_craft_fits_both_ends() {
    let mut counts = Vec::new();
    for craft in 0..8 {
        let mut m = Mesh::default();
        ridge_craft(&mut m, V::ZERO, craft);
        assert!(m.0.iter().all(|v| v[0].abs() < 0.5 && v[2].abs() < 0.8));
        counts.push(m.0.len());
    }
    assert!(counts[0] == 0 && counts[1] > counts[2] && counts[1..].iter().all(|&n| n > 0));
}
pub(super) fn residence(m: &mut Mesh, p: V, k: Use, id: Id, repaired: bool, state: Facade) {
    let grade = state.grade.min(2);
    let worn = state.wear >= 2;
    let vacant = state.vacancy.is_some();
    let key = hash(u32::from(id) + 172);
    let civic = matches!(k, Clinic | School);
    // Align occupied floors with the 0.15 plinth and the gallery stair rise.
    // Only roof pitch, ridge direction and detailing vary between neighbours.
    let home = k == Homes;
    let levels = if home {
        state.storeys.clamp(1, 4)
    } else {
        1 + usize::from(civic || k == Industry || key % 7 < 3)
    };
    let tall = levels > 1;
    let floor_at = |level: usize| 0.15 + 0.836 * level as f32;
    let y = if home {
        floor_at(levels.min(2))
    } else {
        (if tall { 1.51 } else { 0.95 }) + noise(key) * 0.24
    };
    let upper = if home { floor_at(1) } else { 0.855 };
    let pitch = 0.73 + noise(key ^ 519) * 0.54;
    let eaves = if home { floor_at(levels) } else { y };
    let style = match k {
        School => 3.,
        Clinic => 2.,
        Industry => 1.,
        _ if floor(id) == 1 => 1.,
        _ if floor(id) == 2 => 2.,
        _ => [0., 0., 1., 0., 4., 0., 4.][(key % 7) as usize],
    };
    let clay = [
        18.,
        if worn {
            0.42
        } else {
            0.64 + noise(key ^ 75) * 0.54
        },
        if grade == 2 { 2. } else { style },
    ];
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
    let wall = if worn {
        [0.39, 0.315, 0.225]
    } else if home && state.craft >= 3 {
        match state.craft {
            3 => [0.93, 0.72, 0.44],
            4 => [0.92, 0.83, 0.57],
            5 => [0.66, 0.48, 0.33],
            6 => [0.70, 0.72, 0.48],
            _ => [0.59, 0.51, 0.63],
        }
    } else if grade > 0 {
        match state.craft {
            1 => [0.78, 0.683, 0.541],
            2 => [0.922, 0.856, 0.596],
            _ => [
                [0.98, 0.81, 0.51],
                [0.903, 0.667, 0.421],
                [0.953, 0.838, 0.701],
            ][(key % 3) as usize],
        }
    } else {
        wall
    };
    for level in 2..levels {
        let sill = p + V::Y * floor_at(level);
        let plaster = if level == 2 {
            wall
        } else {
            wall.map(|v| v * 0.92)
        };
        block(m, sill, 1.54, 0.836, 1.32, plaster);
        block(m, sill, 1.65, 0.072, 1.42, OAK);
        for s in [-1., 1.] {
            let front = sill + V::new(0., 0.43, 0.672 * s);
            for x in [-0.72, -0.24, 0.24, 0.72] {
                face(m, front + V::X * x, V::X * 0.028, V::Y * 0.403, OAK);
            }
            for x in [-0.48, 0., 0.48] {
                arched(m, front + V::X * x, V::X, V::Z * s, 0.145, 0.212);
            }
            let side = sill + V::new(0.78 * s, 0.43, 0.);
            for z in [-0.32, 0.32] {
                arched(m, side + V::Z * z, V::Z, V::X * s, 0.14, 0.19);
            }
        }
        // Only the highest floor has the household's viewing balcony.
        if level + 1 != levels {
            continue;
        }
        let balcony = sill + V::Z * 0.795;
        block(m, balcony, 1.58, 0.068, 0.32, OAK);
        for i in -5..=5 {
            block(
                m,
                balcony + V::new(i as f32 * 0.145, 0.064, 0.133),
                0.038,
                0.22,
                0.04,
                WOOD,
            );
        }
        block(
            m,
            balcony + V::new(0., 0.28, 0.133),
            1.56,
            0.046,
            0.07,
            [0.84, 0.46, 0.12],
        );
    }
    block(m, p, 1.55, 0.15, 1.34, ROCK);
    block(
        m,
        p + V::Y * 0.15,
        1.46,
        (if tall { upper } else { y }) - 0.15,
        1.25,
        wall,
    );
    if tall {
        block(m, p + V::Y * (upper - 0.085), 1.59, 0.085, 1.37, OAK);
        block(m, p + V::Y * upper, 1.55, y - upper, 1.32, wall);
    }
    // Turn some ridge lines across the street, fitting the long half-timbered
    // attic to the shorter front wall without reversing triangle winding.
    let cross = k == Homes && (key >> 6).is_multiple_of(3);
    let attic = m.0.len();
    steep(m, p + V::Y * eaves, pitch, clay, wall, repaired);
    if k == Homes && !vacant {
        ridge_craft(m, p + V::Y * (eaves + pitch), state.craft);
    }
    if !civic && pitch > 0.74 {
        let side = if cross || key % 2 == 1 { -1. } else { 1. };
        let z = if cross && key % 2 == 1 { -0.29 } else { 0.29 };
        dormer(m, p + V::Y * eaves + V::Z * z, pitch, side, clay, wall);
        if k == Homes && tall && !cross {
            dormer(m, p + V::Y * eaves + V::Z * z, pitch, -side, clay, wall);
        }
    }
    if cross {
        for v in &mut m.0[attic..] {
            let dx = v[0] - p.x;
            v[0] = p.x + (v[2] - p.z) * 1.144;
            v[2] = p.z - dx * 0.876;
        }
    }
    let bay = if k == Homes && levels <= 2 && !(key >> 9).is_multiple_of(3) {
        let sign = if key & 16 == 0 { 1. } else { -1. };
        oriel(m, p + V::X * (sign * 0.463), y, clay, wall);
        sign
    } else {
        0.
    };
    let shutters = [
        [0.03, 0.183, 0.162],
        [0.282, 0.075, 0.032],
        [0.04, 0.129, 0.236],
    ][(key % 3) as usize];
    for s in [-1., 1.] {
        for level in 0..=usize::from(tall) {
            let bottom = if level == 0 { 0.14 } else { upper - 0.005 };
            let top = if level == 0 && tall { upper - 0.085 } else { y };
            let z = if level == 0 { 0.63 } else { 0.667 };
            let f = p + V::new(0., (top + bottom) * 0.5, z * s);
            let up = V::Y * ((top - bottom) * 0.5);
            for x in [-0.706, -0.234, 0.234, 0.706] {
                face(m, f + V::X * x, V::X * 0.034, up, OAK)
            }
            face(m, f + up + V::Z * 0.008 * s, V::X * 0.78, V::Y * 0.041, OAK);
            for x in [-0.463, 0.463] {
                let raised = bay * x > 0. && s > 0.;
                let q = if raised {
                    p + V::new(x, f.y - p.y, 0.815)
                } else {
                    f + V::new(x, 0., s * 0.007)
                };
                if s > 0. {
                    if vacant || (worn && x < 0. && level == 0) {
                        for j in -1..=1 {
                            block(
                                m,
                                q + V::new(0., j as f32 * 0.14 - 0.06, 0.02),
                                0.37,
                                0.119,
                                0.032,
                                if j == 0 { WOOD } else { OAK },
                            );
                        }
                    } else {
                        arched(m, q, V::X, V::Z, 0.159, 0.212);
                    }
                    for side in [-1., 1.] {
                        let hinge = q + V::new(side * 0.184, 0., 0.025);
                        face(m, hinge, V::X * 0.036, V::Y * 0.175, shutters);
                    }
                    continue;
                }
                face(m, q, V::X * 0.159, V::Y * 0.202, WOOD);
                face(m, q + V::Z * 0.007 * s, V::X * 0.115, V::Y * 0.157, GLASS);
                face(m, q + V::Z * 0.014 * s, V::X * 0.013, V::Y * 0.16, WOOD);
                face(m, q + V::Z * 0.014 * s, V::X * 0.121, V::Y * 0.014, WOOD);
            }
            let side = p + V::new((z + 0.114) * s, (top + bottom) * 0.5, 0.);
            if level == 1 {
                for a in [-1., 1.] {
                    face(
                        m,
                        f + V::Z * (s * 0.012),
                        V::new(0.203, a * up.y, 0.),
                        V::X * 0.026,
                        OAK,
                    );
                }
            }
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
                if !worn && k == Homes && level == usize::from(tall) && at * s > 0. {
                    flowers(m, q - V::Y * 0.254 + V::X * 0.062 * s, V::X * s, V::Z, key);
                } else if level == 0 {
                    face(
                        m,
                        q - V::Y * 0.197 + V::X * (s * 0.02),
                        V::Z * 0.22,
                        V::Y * 0.022,
                        ROCK,
                    );
                    face(
                        m,
                        q - V::Y * 0.175 + V::X * (s * 0.02),
                        V::Z * 0.22,
                        V::X * 0.031,
                        ROCK,
                    );
                }
            }
        }
    }
    block(m, p + V::Z * 0.78, 0.50, 0.089, 0.235, ROCK);
    if k == Homes {
        portal(m, p + V::Z * 0.669);
        if vacant {
            for h in [0.22, 0.48] {
                block(m, p + V::new(0., h, 0.74), 0.54, 0.104, 0.05, WOOD);
            }
        }
    } else {
        block(m, p + V::Z * 0.64, 0.374, 0.679, 0.07, OAK);
        block(m, p + V::new(0.11, 0.328, 0.69), 0.049, 0.044, 0.03, GLOW);
    }
    if !civic && bay == 0. {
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
    let chimney = p + V::new(if key % 2 == 1 { 0.49 } else { -0.49 }, eaves, -0.23);
    let height = if k == Industry {
        1.52
    } else {
        pitch + 0.06 + noise(key ^ 217) * 0.265
    };
    block(m, chimney, 0.239, height, 0.235, [0.61, 0.52, 0.42]);
    block(m, chimney + V::Y * height, 0.308, 0.092, 0.305, ROCK);
    let cap = chimney + V::Y * (height + 0.088);
    if k == Homes {
        let pots = if !tall && (key >> 11).is_multiple_of(2) {
            2
        } else {
            1
        };
        for i in 0..pots {
            let base = cap + V::X * (i as f32 * 0.133 - 0.066 * (pots - 1) as f32);
            let rise = 0.05 + 0.04 * i as f32;
            m.ring(base.to_array(), 0.055, 0.069, rise + 0.034, 4, BRICK);
        }
    }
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
    }
    if k == Homes && !worn {
        let sill = if tall { upper + 0.129 } else { 0.234 };
        for side in [-1., 1.] {
            let front = if bay == side { 0.855 } else { 0.71 };
            let q = p + V::new(0.463 * side, sill, front);
            flowers(m, q, V::Z, V::X, key);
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
    let crest = 1.24 + 0.16 * noise(id.into());
    for x in [-0.71, 0.71] {
        for z in [-0.43, 0.54] {
            block(m, p + V::new(x, 0., z), 0.053, crest - 0.25, 0.053, OAK);
        }
    }
    // Sag between the ridge pole and the front beam. Scallops remain
    // aligned to each stripe even when the stall turns toward another road.
    for i in 0..9 {
        let q = p + V::X * ((i as f32 - 4.) * 0.189);
        let c = if i % 2 == 0 {
            stripe
        } else {
            [0.97, 0.82, 0.55]
        };
        let hem = q + V::new(0., crest - 0.32, 0.706);
        let peak = q + V::Y * crest;
        let edge = q + V::new(0., crest - 0.315, -0.59);
        let valley = q + V::new(0., crest - 0.25, 0.35);
        let x = V::X * 0.0945;
        for (a, b) in [(edge, peak), (peak, valley), (valley, hem)] {
            quad(m, [a - x, b - x, b + x, a + x], c);
        }
        let a = hem - V::Y * 0.094;
        let b = a - V::Y * 0.048 + V::Z * 0.012;
        let u = x * 0.57;
        quad(m, [hem - x, a - x, a + x, hem + x], c);
        quad(m, [a - x, b - u, b + u, a + x], c);
        face(
            m,
            b + V::Y * 0.012 + V::Z * 0.002,
            u,
            V::Y * 0.009,
            [0.94, 0.55, 0.084],
        );
    }
    block(m, p + V::Z * 0.437, 1.48, 0.349, 0.41, WOOD);
    for h in [0.048, 0.298] {
        face(m, p + V::new(0., h, 0.65), V::X * 0.738, V::Y * 0.022, OAK);
    }
    for i in 0..4 {
        let a = p + V::new((i as f32 - 1.5) * 0.355, 0.36, 0.476);
        let color = [
            [0.72, 0.031, 0.013],
            [0.415, 0.61, 0.032],
            [0.96, 0.39, 0.008],
            [0.287, 0.045, 0.149],
            [0.874, 0.58, 0.112],
        ][(i + id as usize) % 5];
        // Willow baskets, a ring of fruit with a smaller layer on top.
        m.ring(a.to_array(), 0.124, 0.175, 0.113, 8, [0.39, 0.168, 0.042]);
        for j in 0..10 {
            let angle = j as f32 * 2.39996;
            let r = 0.036 * (j as f32).sqrt();
            let (sn, cs) = angle.sin_cos();
            let pos = a + V::new(r * cs, 0.191 - r * 0.65, r * sn);
            let tint = color.map(|v| v * (0.71 + 0.42 * noise(j + u32::from(id))));
            // Smooth each fruit separately so the basket keeps distinct highlights.
            let first = m.0.len();
            let x = V::X * 0.053;
            let z = V::Z * 0.053;
            for (u, v) in [(x, z), (z, -x), (-x, -z), (-z, x)] {
                m.tri(
                    (pos + u).to_array(),
                    (pos + V::Y * 0.052).to_array(),
                    (pos + v).to_array(),
                    tint,
                );
            }
            smooth::round(m, first, pos - V::Y * 0.012, V::splat(0.054));
        }
    }
    // Folded banner behind the counter and two hanging strings of herbs.
    face(
        m,
        p + V::new(0., 0.69, -0.431),
        V::X * 0.684,
        V::Y * 0.257,
        stripe.map(|v| v * 0.54),
    );
    for s in [-1., 1.] {
        let q = p + V::new(s * 0.603, crest - 0.58, 0.32);
        face(m, q + V::Y * 0.206, V::X * 0.009, V::Y * 0.145, WOOD);
        m.ring(q.to_array(), 0.076, 0.013, 0.182, 5, [0.12, 0.27, 0.03]);
        m.ring(
            (q + V::Y * 0.156).to_array(),
            0.03,
            0.029,
            0.025,
            5,
            PLASTER,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offset_junction_follows_ground_and_keeps_branch_mouths_clear() {
        let mut city = City::new(46, [10; 5]);
        let id = tile(3, 3).unwrap();
        for cell in [id, id - 1, id + SIDE, id - SIDE] {
            city.edit(cell, cell, Road);
        }
        city.world.bends.insert(id, [62, -38]);
        city.world.bends.insert(id + SIDE, [65, -55]);
        city.world.bends.insert(id - SIDE, [-58, 47]);
        let mid = roads::center(&city, id);
        let west = point(id - 1);
        let mut mesh = Mesh::default();
        way(&mut mesh, point(id), id, Road, &city);
        assert!(mesh.0.iter().any(|v| v[0] == west.x && v[2] == west.z));
        assert!(mesh.0.iter().any(|v| v[5] < -0.95));
        for tri in mesh.0.as_chunks::<3>().0 {
            for v in tri {
                let p = V::new(v[0], v[1], v[2]);
                let leg = west - mid;
                let t = ((p - mid).dot(leg) / leg.length_squared()).clamp(0., 1.);
                if p.distance(mid + t * leg) < 0.4 {
                    assert!(v[5] > -0.48, "grass across branch at {p:?}");
                }
            }
            // Every triangle lies on one terrain face, even across the long west arm.
            let center = |axis: usize| tri.iter().map(|v| v[axis]).sum::<f32>() / 3.;
            let x = (center(0) + SIDE as f32) * 0.5;
            let z = (center(2) + SIDE as f32) * 0.5;
            for v in tri {
                let a = (v[0] + SIDE as f32) * 0.5 - x.floor();
                let b = (v[2] + SIDE as f32) * 0.5 - z.floor();
                assert!((-0.0001..=1.0001).contains(&a));
                assert!((-0.0001..=1.0001).contains(&b));
                assert!((a - b) * (x.fract() - z.fract()) >= -0.0001);
            }
        }
    }

    #[test]
    fn lane_tracks_follow_all_sixteen_connection_masks() {
        let i = tile(3, 3).unwrap();
        for mask in 0..16 {
            let mut c = City::new(46, [10; 5]);
            c.edit(i, i, Road);
            for (bit, cell) in [i + 1, i + SIDE, i - 1, i - SIDE].into_iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    c.edit(cell, cell, Road);
                }
            }
            let mut m = Mesh::default();
            way(&mut m, V::ZERO, i, Road, &c);
            assert_eq!(m.0.len(), 6);
            assert!(m.0.iter().all(|v| (v[5] * 40.).round() as i32 == mask + 1));
        }
    }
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
    fn stalls_retain_counter_clearance() {
        for id in 0..12 {
            let mut m = Mesh::default();
            stall(&mut m, V::ZERO, id);
            assert!(m.0.len() < 1500, "{} vertices", m.0.len());
            assert!(m
                .0
                .iter()
                .all(|v| v[0].abs() < 0.90 && v[2].abs() < 0.80 && v[1] >= 0.));
        }
    }
    #[test]
    fn inherited_tiles_leave_the_original_model_intact() {
        let mut base = Mesh::default();
        let mut aged = Mesh::default();
        cottage(&mut base, V::ZERO, Homes, 4737, false);
        cottage(&mut aged, V::ZERO, Homes, 4737, true);
        assert_eq!(aged.0.len(), base.0.len() + 24);
        aged.0.retain(|v| v[3..] != [18., 1.34, 4.]);
        assert_eq!(aged.0, base.0);
    }
    #[test]
    fn estate_gallery() {
        let mut gallery = start_gallery("OBSERVER_ESTATE_GALLERY");
        for (grade, size) in [1., 1., 1., 2., 3., 4., 5., 5., 3., 5., 3., 5.]
            .into_iter()
            .enumerate()
        {
            let mut mesh = Mesh::default();
            let depth = if grade == 2 { 2. } else { size };
            if grade >= 8 {
                let state = Facade {
                    house: grade as u32,
                    grade: if grade % 2 == 0 { 4 } else { 7 },
                    ..Default::default()
                };
                grounds::hall_standards(&mut mesh, V::ZERO, size, state);
                if grade < 10 {
                    delve::home(&mut mesh, V::ZERO, 4737, size, size);
                    delve::arcades(&mut mesh, V::ZERO, size, size, state.house);
                } else {
                    bough::complex(&mut mesh, V::ZERO, 4737, size, size);
                }
                assert!(mesh.0.iter().flatten().all(|v| v.is_finite()));
            } else {
                grounds::draw(
                    &mut mesh,
                    V::ZERO,
                    Homes,
                    4737,
                    (size, depth),
                    false,
                    Facade {
                        grade: grade as u8,
                        storeys: [1, 1, 1, 2, 2, 3, 4, 4][grade],
                        house: grade as u32,
                        features: if grade >= 4 { 7 } else { 0 },
                        ..Default::default()
                    },
                );
                assert!(
                    mesh.0.iter().all(|v| v.iter().all(|n| n.is_finite())
                        && v[0].abs() <= size + 0.01
                        && v[2] <= 1.01
                        && v[2] >= 0.99 - 2. * depth),
                    "tier {grade}"
                );
            }
            render_plot(&mut gallery, &mesh, grade, size, depth);
        }
        if let Some((dir, _, canvas)) = gallery {
            canvas
                .save(std::path::Path::new(&dir).join("estates.jpg"))
                .unwrap();
        }
    }
    type Gallery = Option<(std::ffi::OsString, crate::gpu::Gpu, image::RgbImage)>;
    fn start_gallery(variable: &str) -> Gallery {
        std::env::var_os(variable).map(|dir| {
            let terrain = observer_content::read_terrain(
                &include_bytes!(
                    "../../../../../../fantasysim-items/fixtures/observer/v1/terrain.json"
                )[..],
            )
            .unwrap();
            let gpu = pollster::block_on(crate::gpu::Gpu::new(
                &wgpu::Instance::default(),
                None,
                terrain,
            ))
            .unwrap();
            (dir, gpu, image::RgbImage::new(1440, 1080))
        })
    }
    fn render_plot(gallery: &mut Gallery, mesh: &Mesh, grade: usize, size: f32, depth: f32) {
        if let Some((_, gpu, canvas)) = gallery {
            let camera = crate::scene::Camera {
                target: V::new(0., if size <= 2. { 1.58 } else { 0.8 }, 1. - depth),
                radius: (size.max(depth) * 4.15).max(7.75),
                pitch: if size <= 2. { 0.48 } else { 0.72 },
                yaw: 0.46,
            };
            let color = gpu.texture(360, 360, false);
            let z = gpu.texture(360, 360, true);
            gpu.board(mesh);
            gpu.vale = true;
            gpu.draw(&color, &z, &camera, 11., 0.);
            let shot = crate::report::read_gallery(gpu, &color).unwrap();
            let photo = image::load_from_memory(&shot.jpeg).unwrap().to_rgb8();
            image::imageops::replace(
                canvas,
                &photo,
                (grade % 4) as i64 * 360,
                (grade / 4) as i64 * 360,
            );
        }
    }

    #[test]
    fn business_gallery() {
        let mut gallery = start_gallery("OBSERVER_BUSINESS_GALLERY");
        for (row, kind) in [Commerce, Industry, Farms].into_iter().enumerate() {
            for (col, grade) in [0u8, 2, 4, 6].into_iter().enumerate() {
                let mut mesh = Mesh::default();
                let (w, d) = match kind {
                    Farms => [(2., 3.), (3., 4.), (5., 5.), (8., 8.)][col],
                    Industry => [(1., 1.), (2., 2.), (3., 3.), (5., 5.)][col],
                    _ => [(1., 1.), (1., 2.), (3., 3.), (5., 5.)][col],
                };
                if kind == Farms || grade == 0 {
                    grounds::draw(
                        &mut mesh,
                        V::ZERO,
                        kind,
                        4737,
                        (w, d),
                        false,
                        Default::default(),
                    );
                } else {
                    premises::draw(
                        &mut mesh,
                        V::ZERO,
                        kind,
                        (w, d),
                        enterprises::Premises {
                            grade: (grade / 2).min(2),
                            ..Default::default()
                        },
                    );
                }
                if grade > 0 {
                    premises::extension(
                        &mut mesh,
                        V::ZERO,
                        kind,
                        (w, d),
                        0,
                        (grade, col == 1, false),
                        false,
                    );
                }
                assert!(!mesh.0.is_empty() && mesh.0.iter().flatten().all(|n| n.is_finite()));
                render_plot(&mut gallery, &mesh, row * 4 + col, w, d);
            }
        }
        if let Some((dir, _, canvas)) = gallery {
            canvas
                .save(std::path::Path::new(&dir).join("businesses.jpg"))
                .unwrap();
        }
    }
    #[test]
    fn house_walk_window_rows_follow_the_completed_floors() -> Result<(), String> {
        let city = City::house_walk([36, 12, 16, 30, 24])?;
        for (x, count) in [
            (33, 1),
            (34, 2),
            (36, 2),
            (39, 3),
            (43, 4),
            (48, 2),
            (50, 3),
            (52, 4),
        ] {
            let id = tile(x, 45).unwrap();
            let state = Facade::at(&city, id);
            assert_eq!(state.storeys, count);
            let mut m = Mesh::default();
            residence(&mut m, V::ZERO, Homes, id, false, state);
            for level in 0..count {
                let y = 0.15 + 0.836 * level as f32;
                assert!(
                    m.0.iter().any(|v| v[3..] == GLASS
                        && v[0].abs() > 0.73
                        && (y + 0.12..y + 0.68).contains(&v[1])),
                    "House {x}, floor {level}"
                );
            }
            assert!(m
                .0
                .iter()
                .any(|v| v[3] == 18. && (v[1] - 0.15 - 0.836 * count as f32).abs() < 0.001));
        }
        Ok(())
    }
    #[test]
    fn neighborhood_silhouettes() {
        let model = |grade, wear, vacancy| {
            let mut mesh = Mesh::default();
            grounds::draw(
                &mut mesh,
                V::ZERO,
                Homes,
                4737,
                (1., 2.),
                false,
                Facade {
                    craft: 0,
                    storeys: 1,
                    culture: 0,
                    features: 0,
                    house: 0,
                    grade,
                    wear,
                    vacancy,
                },
            );
            assert!(mesh.0.iter().all(|v| v.iter().all(|n| n.is_finite())
                && v[0].abs() <= 1.
                && v[2] <= 1.
                && v[2] >= -3.));
            mesh.0
        };
        let estate = |culture| {
            let mut mesh = Mesh::default();
            grounds::draw(
                &mut mesh,
                V::ZERO,
                Homes,
                4737,
                (5., 5.),
                false,
                Facade {
                    grade: 7,
                    storeys: 4,
                    features: 7,
                    culture,
                    ..Default::default()
                },
            );
            assert!(mesh.0.iter().all(|v| v.iter().all(|f| f.is_finite())
                && v[0].abs() <= 5.
                && (-9.01..=1.01).contains(&v[2])));
            mesh.0
        };
        assert_ne!(estate(1).len(), estate(2).len());
        assert!(estate(0) != estate(1));
        let original = model(0, 0, None);
        let manor = model(2, 0, None);
        assert!(model(3, 0, None).len() > manor.len());
        assert!(model(1, 0, None) != original);
        let peak = |vertices: &[[f32; 6]]| vertices.iter().map(|v| v[1]).fold(0f32, f32::max);
        assert!(peak(&estate(0)) > peak(&original) + 2.);
        let vacant = model(0, 6, Some(false));
        assert!(model(0, 6, Some(true)).len() > vacant.len());
        assert!(vacant != original && manor == model(2, 0, None));
    }
    #[test]
    fn homes_use_seeded_silhouettes_and_tagged_tile() {
        let mut variants = std::collections::BTreeSet::new();
        for i in 0..96 {
            let mut m = Mesh::default();
            cottage(&mut m, V::ZERO, Homes, i, false);
            assert!(m.0.iter().all(|v| v[0].abs() < 1. && v[2].abs() < 1.));
            assert!(m.0.len() < 2300, "{} vertices", m.0.len());
            let tile = m.0.iter().find(|v| v[3] == 18.).unwrap();
            variants.insert(tile[5] as u8);
        }
        assert!(variants.len() >= 3);
    }
    #[test]
    fn cottage_eaves_and_bays_stay_within_narrow_lots() {
        for id in 0..96 {
            for depth in [1., 2., 3.] {
                let mut m = Mesh::default();
                grounds::draw(
                    &mut m,
                    V::ZERO,
                    Homes,
                    id,
                    (1., depth),
                    false,
                    Facade {
                        grade: (id % 4) as u8,
                        ..Default::default()
                    },
                );
                for v in &m.0 {
                    assert!(
                        v[0].abs() <= 1. && (1. - 2. * depth..=1.).contains(&v[2]),
                        "{id} depth {depth} {v:?}"
                    );
                }
            }
        }
    }
}
