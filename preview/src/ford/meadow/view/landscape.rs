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
    let peaks = ((edge - 0.65) / 0.35).max(0.) * (x * 0.086 + z * 0.061).sin().abs().powi(4);
    0.5 + edge * edge * valley * (folds + peaks * 17.)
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
            let color = if a.y > 28. {
                [0.78, 0.818, 0.75]
            } else if rock > 5. {
                [0.28, 0.25, 0.19]
            } else if a.y > 12. {
                [0.085, 0.21, 0.125]
            } else {
                [16., 1. - a.y * 0.018, 0.22]
            };
            quad(m, [a, b, p(i + 1, j + 1), d], color);
        }
    }
    for i in 1..1080 {
        let x = (noise(i + 7800) - 0.5) * 285.;
        let z = (noise(i + 5678) - 0.5) * 285.;
        if x.abs().max(z.abs()) < 99. || (x - reach(z).0).abs() < 8. {
            continue;
        }
        m.ring(
            [x, elevation(x, z) - 1.1, z],
            1.65,
            0.,
            3.9 + noise(i) * 4.7,
            6,
            [0.042, 0.183 + 0.072 * noise(i + 555), 0.086],
        );
    }
}
// The channel drops below the build plane and returns to the distant
// river at the playable boundary. Reclaimed tiles carry their own plinths.
fn drop_at(z: f32) -> f32 {
    ((96. - z.abs()) * 0.12).clamp(0., 0.94)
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
fn tree(m: &mut Mesh, p: V, i: u32) {
    let h = 1.6 + noise(i + 3) * 2.34;
    let leaf = noise(i + 72);
    m.ring(p.to_array(), 0.13, 0.066, h * 0.52, 5, WOOD);
    if leaf < 0.37 {
        for n in 0..3 {
            let j = n as f32;
            m.ring(
                (p + V::Y * h * (0.21 + j * 0.19)).to_array(),
                h * (0.28 - j * 0.053),
                0.,
                h * 0.46,
                7,
                [0.025 + j * 0.024, 0.151 + j * 0.052, 0.078],
            );
        }
    } else {
        let hue = if leaf > 0.968 {
            [0.94, 0.39, 0.41]
        } else if leaf > 0.925 {
            [0.73, 0.313, 0.044]
        } else if leaf > 0.75 {
            [0.29, 0.428, 0.037]
        } else {
            [0.091, 0.291, 0.048]
        };
        let top = p + V::Y * h * 0.62;
        let axis = V::new((leaf * 15.).sin(), 0., (leaf * 15.).cos());
        for side in [-1., 1.] {
            crown(m, top + axis * (h * 0.167 * side), h * 0.216, hue);
            let flank = top + (axis.cross(V::Y) * side * 0.181 + V::Y * 0.043) * h;
            crown(m, flank, h * 0.166, hue.map(|n| n * (0.96 + side * 0.16)));
        }
        crown(m, top + V::Y * h * 0.169, h * 0.266, hue.map(|n| n * 1.24));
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
fn crossing(m: &mut Mesh, p: V) {
    // Spring the arch from two stone feet below the road deck.
    for side in [-1., 1.] {
        let foot = p + V::new(side * 0.89, -1.1, 0.);
        block(m, foot, 0.22, 1.05, 2., ROCK);
        let q = p + V::new(side * 0.812, -0.045, 0.);
        for j in 0..5 {
            let depth = 0.146 + 0.024 * (4 - j) as f32 * (4 - j) as f32;
            block(
                m,
                q - V::new(side * 0.18 * j as f32, depth, 0.),
                0.182,
                depth,
                2.,
                [0.43, 0.35, 0.237],
            );
        }
    }
}
fn parapet(m: &mut Mesh, p: V, light: bool) {
    block(m, p, 2., 0.117, 0.15, ROCK);
    block(m, p + V::Y * 0.38, 2., 0.074, 0.134, WOOD);
    for i in -2..=2 {
        let q = p + V::X * (i as f32 * 0.41);
        block(m, q, 0.083, 0.39, 0.084, WOOD);
    }
    block(m, p, 0.195, 0.49, 0.189, ROCK);
    block(m, p + V::Y * 0.49, 0.233, 0.06, 0.202, [0.61, 0.54, 0.38]);
    if light {
        block(m, p + V::Y * 0.55, 0.085, 0.42, 0.085, WOOD);
        block(m, p + V::Y * 0.97, 0.17, 0.21, 0.16, [1., 0.52, 0.088]);
        m.ring((p + V::Y * 1.18).to_array(), 0.186, 0., 0.18, 4, SLATE);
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
                crossing(&mut m, base);
            } else {
                block(&mut m, base - V::Y * 1.1, 2., 1.06, 2., ROCK);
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
                    parapet(&mut m, post, id.is_multiple_of(3));
                }
            }
            continue;
        }
        let mut p = base + V::new(noise(i + 33) - 0.5, -0.047, noise(i + 21) - 0.5);
        let (c, r) = reach(p.z);
        let dist = (p.x - c).abs() - r;
        p.y -= drop_at(p.z) * (1.2 - dist).clamp(0., 1.) * 0.79;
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
        crossing(&mut m, V::Y * 0.55);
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
