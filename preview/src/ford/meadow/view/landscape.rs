//! River and banks stay under the pick plane for automatic reclamation.
use super::*;
fn reach(z: f32) -> (f32, f32) {
    (
        -21. + 6. * (z * 0.071).sin() + 2.7 * (z * 0.153).cos(),
        3.7 + 0.73 * (z * 0.19).sin() + 0.62 * (z * 0.069).cos(),
    )
}
fn elevation(x: f32, z: f32) -> f32 {
    let edge = ((x.abs().max(z.abs()) - 96.) / 32.).clamp(0., 1.);
    let (c, w) = reach(z);
    let valley = (((x - c).abs() - w - 6.) / 26.).clamp(0., 1.);
    let folds = 12.
        + 5. * (x * 0.068 + z * 0.048).sin()
        + 4. * (z * 0.121 - x * 0.046).sin()
        + 2. * (x * 0.24 + z * 0.17).cos();
    let ridge = (x * 0.039 + z * 0.034).cos() * 0.5 + 0.5;
    let peaks = ((edge - 0.5) * 2.).max(0.)
        * (ridge * 0.76 + (x * 0.083 + z * 0.039).sin().abs().powi(3) * 0.49);
    let foothill = ((x.abs().max(z.abs()) - 96.) * 0.09).clamp(0., 1.)
        * (6. + 4. * (x * 0.12 + z * 0.09).sin())
        * valley;
    0.5 + foothill * 0.62 + edge * edge * valley * (folds * 0.38 + peaks * 6.)
}
fn backdrop(m: &mut Mesh) {
    for i in -48..48 {
        for j in -48..48 {
            if (-24..24).contains(&i) && (-24..24).contains(&j) {
                continue;
            }
            let p = |a: i32, b: i32| {
                let (x, z) = (a as f32 * 4., b as f32 * 4.);
                V::new(x, elevation(x, z), z)
            };
            let a = p(i, j);
            let b = p(i, j + 1);
            let d = p(i + 1, j);
            let rock = (a.y - b.y).abs() + (a.y - d.y).abs();
            let color = if a.y > 13. {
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
    for i in 1..3800 {
        let x = (noise(i + 7800) - 0.5) * 303.;
        let z = (noise(i + 5678) - 0.5) * 303.;
        if x.abs().max(z.abs()) < 98. || (x - reach(z).0).abs() < 8. {
            continue;
        }
        let p = V::new(x, elevation(x, z) - 0.7, z);
        if p.y > 12. || (x * 0.128).cos() + (z * 0.15).sin() < -0.61 {
            continue;
        }
        let h = 1.9 + noise(i) * 2.4;
        pine(m, p, h, 2);
    }
}
// The channel drops below the build plane and returns to the distant
// river at the playable boundary. Reclaimed tiles carry their own plinths.
fn drop_at(z: f32) -> f32 {
    ((96. - z.abs()) * 0.22).clamp(0., 1.85)
}
fn river(m: &mut Mesh) {
    let cross = |z: f32| {
        let (x, w) = reach(z);
        let y = 0.526 - drop_at(z);
        [V::new(x - w, y, z), V::new(x + w, y, z)]
    };
    for i in -176..176 {
        let z = i as f32;
        let [a, b] = cross(z);
        let [c, d] = cross(z + 1.);
        quad(m, [a, c, d, b], [-1., 0., 0.]);
        for (p, q, side) in [(a, c, -1.), (b, d, 1.)] {
            let k = V::X * side;
            let bank = |v: V| {
                v + k * (0.55 + 0.22 * (v.z * 2.73).cos()) + V::Y * (drop_at(v.z) * 0.53 - 0.024)
            };
            if (-96..96).contains(&i) {
                let lip = |v: V| V::new(v.x + side * 1.2, 0.5, v.z);
                let far = |v: V| V::new(96. * side, 0.5, v.z);
                quad(m, [bank(p), bank(q), lip(q), lip(p)], [0.27, 0.273, 0.091]);
                quad(m, [lip(p), lip(q), far(q), far(p)], [16., 1., 0.22]);
            }
            quad(m, [p, q, bank(q), bank(p)], [0.55, 0.395, 0.172]);
            let foam = |v: V| v - k * (0.039 + 0.025 * (v.z * 4.2).cos()) + V::Y * 0.004;
            quad(m, [p, q, foam(q), foam(p)], [0.57, 0.78, 0.61]);
        }
    }
}
fn bridge(m: &mut Mesh) {
    let p = V::new(reach(-102.).0, 0.49, -102.);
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
    if g.layer != 0 {
        return strata_ground(g.layer);
    }
    let mut m = Mesh::default();
    backdrop(&mut m);
    river(&mut m);
    bridge(&mut m);
    m
}
fn crown(m: &mut Mesh, p: V, r: f32, c: Color) {
    let top = p + V::Y * r;
    let low = p - V::Y * r * 0.72;
    let edge = |i: usize| {
        let (s, t) = (i as f32 * std::f32::consts::TAU / 7.).sin_cos();
        p + V::new(s, 0.13 * (s * 3. + t).sin(), t) * r
    };
    for i in 0..7 {
        let (a, b) = (edge(i), edge(i + 1));
        m.tri(
            low.to_array(),
            b.to_array(),
            a.to_array(),
            c.map(|v| v * 0.64),
        );
        m.tri(a.to_array(), b.to_array(), top.to_array(), c);
    }
}
// Each fan has a scalloped base, lifted flecks on the sunny edge, and
// a darker underside. Tag 15 is sampled in world space in the Vale shader.
fn pine(m: &mut Mesh, p: V, h: f32, tiers: u32) {
    for j in 0..tiers {
        let t = j as f32 / tiers as f32;
        let ctr = p + V::Y * (0.18 + t * 0.65) * h;
        let top = ctr + V::Y * h * (0.82 - t * 0.65).min(0.23 + 0.59 / tiers as f32);
        let edge = |k: u32| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 10. + t * 2.).sin_cos();
            let ext = if k.is_multiple_of(2) { 1. } else { 0.74 };
            ctr + V::new(s * ext, (1. - ext) * 0.95, c * ext) * (h * 0.237 * (1. - 0.68 * t))
        };
        for k in 0..10 {
            m.tri(
                edge(k).to_array(),
                edge(k + 1).to_array(),
                top.to_array(),
                [15., 0.75 + t * 0.58, 0.],
            );
        }
    }
}
fn bough(m: &mut Mesh, p: V, r: f32, light: f32, hue: f32, seed: u32) {
    let edge = |i: u32| {
        let (s, c) = ((i % 8) as f32 * std::f32::consts::FRAC_PI_4 + noise(seed) * 2.).sin_cos();
        let a = noise(seed + i % 8);
        p + V::new(s, 0.48 * (a - 0.5), c) * (r * (0.87 + a * 0.28))
    };
    let top = p + V::new(0.11, 0.72, -0.11) * r;
    let base = p - V::Y * 0.64 * r;
    for j in 0..8 {
        let (a, b) = (edge(j).to_array(), edge(j + 1).to_array());
        let gain = light * (0.84 + noise(j + seed) * 0.23);
        m.tri(a, b, top.to_array(), [15., gain, hue]);
        m.tri(b, a, base.to_array(), [15., gain * 0.66, hue]);
    }
}
fn tree(m: &mut Mesh, p: V, i: u32) {
    let h = 2.2 + noise(i + 3) * 2.23;
    let leaf = noise(i + 72);
    m.ring(p.to_array(), h * 0.05, h * 0.021, h * 0.62, 6, WOOD);
    if leaf < 0.265 {
        pine(m, p, h, 4);
        return;
    }
    let hue = if leaf > 0.961 {
        4.
    } else if leaf > 0.923 {
        3.
    } else if leaf > 0.6 {
        1.
    } else {
        2.
    };
    let core = p + V::Y * (h * 0.64);
    let count = if p.x.abs().max(p.z.abs()) < 55. {
        10u32
    } else {
        6u32
    };
    for k in 0..count {
        let t = k as f32 / count as f32;
        let (s, c) = (k as f32 * 2.4 + leaf * 20.).sin_cos();
        let r = h * (0.206 - 0.09 * t);
        let tip = core + V::new(s * r, h * (t * 0.35 - 0.105), c * r);
        if k < 3 && count > 6 {
            crate::actors::rod(m, p + V::Y * h * 0.28, tip, 0.073, 0.037, WOOD)
        }
        let j = i + 37 * k;
        bough(
            m,
            tip,
            (0.159 + 0.097 * noise(j + 20)) * h,
            0.77 + 0.54 * t,
            hue,
            j,
        );
        // Smaller overlapping leaf masses break up the outside profile.
        if count > 6 && k.is_multiple_of(2) {
            bough(
                m,
                tip + V::new(s, 0.28, c) * h * 0.138,
                h * 0.111,
                1.06 + t * 0.23,
                hue,
                j + 14,
            );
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
            m.ring(tip.to_array(), 0.102, 0., 0.084, 5, color);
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
            [0.011, 0.99, 0.982],
        );
        m.ring(
            (q + V::Y * 0.48).to_array(),
            0.156,
            0.,
            0.29,
            6,
            [0.011, 0.99, 0.982],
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
            m.ring(
                (pos + V::Y * 0.074).to_array(),
                0.064,
                0.,
                0.071,
                5,
                [0.88, 0.097 + 0.06 * (j % 3) as f32, 0.235],
            );
        }
    }
}
pub fn groves(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    infrastructure(g, &mut m);
    if g.layer != 0 {
        return m;
    }
    for id in 0..PLANE {
        let base = point(id);
        let (center, w) = reach(base.z);
        let dist = (base.x - center).abs() - w;
        let lot = g.city.world.lots.get(&id);
        let reserved = g.city.service_at(id).is_some()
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
        let mut p = base + V::new(noise(i + 33) - 0.5, -0.047, noise(i + 21) - 0.5);
        let (c, r) = reach(p.z);
        let dist = (p.x - c).abs() - r;
        let mid = 0.55 + 0.22 * (p.z * 2.73).cos();
        p.y -= drop_at(p.z)
            * (if dist < mid {
                1. - 0.53 * (dist / mid).max(0.)
            } else {
                0.47 * ((1.2 - dist) / (1.2 - mid)).max(0.)
            });
        if (1.42..4.1).contains(&dist) && noise(i + 187) > 0.60 {
            let q = p + V::Y * 0.14;
            for j in 0..4 {
                let v = q + V::new(
                    noise(i + 50 * j) - 0.5,
                    0.16 * noise(i + j),
                    noise(i + 9 * j) - 0.5,
                );
                bough(&mut m, v, 0.34 + 0.37 * noise(65 * i + j), 1.15, 1., i + j);
            }
            meadow(&mut m, q, i, false);
            continue;
        }
        if (-1.2..1.22).contains(&dist) {
            let mut q = p;
            let bank = (p.x - c).signum();
            q.x = c + bank * (r + 0.11);
            q.y = 0.525 - drop_at(p.z);
            for j in 0..10 {
                let z = p.z + (noise(i + 9 * j) - 0.5) * 2.;
                let (cx, rw) = reach(z);
                let height = noise(i + 27 * j);
                let v = V::new(
                    cx + bank * (rw + height * 1.15 - 0.08),
                    0.5 - (1. - height) * drop_at(z),
                    z,
                );
                let radius = 0.37 + noise(i + 14 * j) * 0.46;
                if j % 3 == 0 {
                    crown(&mut m, v, radius, [0.4, 0.333, 0.244]);
                } else {
                    bough(
                        &mut m,
                        v,
                        radius * 0.9,
                        0.96 + height * 0.32,
                        if j % 4 == 0 { 2. } else { 1. },
                        i + j,
                    );
                    if j % 2 == 0 {
                        meadow(&mut m, v + V::Y * radius * 0.31, i + j, false);
                    }
                }
            }
            for j in 0..4 {
                let a = noise(i + j * 3);
                let tip = q + V::Z * (a - 0.5) * 1.28 + V::X * (a - 0.81) * 0.63;
                crown(
                    &mut m,
                    tip,
                    0.16 + noise(i + j) * 0.39,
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
        let forest =
            (p.x * 0.212).sin() * (p.z * 0.16).cos() + (p.z * 0.24 + p.x * 0.132).sin() * 0.52;
        if (p.x.abs() > 14. || p.z.abs() > 9.) && dist > 1.4 && forest > 0.41 && noise(i) > 0.52 {
            tree(&mut m, p, i);
            if noise(i + 323) > 0.54 {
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
        } else if noise(i + 630) > 0.77 || dist < 1.6 {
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
