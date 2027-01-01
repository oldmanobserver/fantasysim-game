//! Below-ground pantry. The upper deck supplies its ceiling and the same
//! stair aperture as the flights above, including the left-hand landing.
use super::*;
use gallery::Stairs;

impl Plan {
    pub(in crate::ford::meadow::view::interior) fn supplies(&self) -> Option<V> {
        let stairs = self.stairs.filter(|_| self.cellar)?;
        Some(V::new(
            self.half.x - 0.514,
            -Stairs::RISE,
            stairs.bottom().z,
        ))
    }
}

pub(super) fn hatch(m: &mut Mesh, stairs: Stairs) {
    let center = V::new(-0.5, 0., stairs.bottom().z);
    // Folded trapdoor secured along the far rail, with strap hinges and ring.
    let lid = center - V::Z * 0.251;
    for i in -3..=3 {
        block(
            m,
            lid + V::X * (i as f32 * 0.135),
            0.133,
            0.37,
            0.029,
            if i % 2 == 0 { WOOD } else { OAK },
        );
    }
    for sign in [-1., 1.] {
        let at = lid + V::X * (sign * 0.347);
        block(m, at - V::Z * 0.019, 0.037, 0.348, 0.013, INK);
        block(m, at - V::Z * 0.048, 0.046, 0.009, 0.094, INK);
        for y in [0.077, 0.266] {
            block(m, at + V::new(0., y, -0.03), 0.015, 0.015, 0.009, BRASS);
        }
    }
    let at = lid + V::new(0., 0.265, -0.041);
    for side in [-1., 1.] {
        block(m, at + V::X * (0.053 * side), 0.014, 0.043, 0.054, BRASS);
    }
    block(m, at - V::Z * 0.028, 0.117, 0.015, 0.019, BRASS);
}

fn barrel(m: &mut Mesh, p: V) {
    m.ring(p.to_array(), 0.113, 0.134, 0.15, 12, WOOD);
    m.ring((p + V::Y * 0.15).to_array(), 0.134, 0.113, 0.15, 12, OAK);
    for (y, r) in [(0.028, 0.124), (0.139, 0.137), (0.251, 0.124)] {
        m.ring((p + V::Y * y).to_array(), r, r, 0.021, 12, INK);
    }
    m.ring((p + V::Y * 0.3).to_array(), 0.114, 0.114, 0.009, 12, OAK);
    m.ring(
        (p + V::new(0.061, 0.309, 0.)).to_array(),
        0.018,
        0.017,
        0.012,
        7,
        WOOD,
    );
}

fn sack(m: &mut Mesh, p: V, cloth: Color) {
    for (y, r1, r2, h) in [
        (0., 0.078, 0.101, 0.136),
        (0.136, 0.101, 0.024, 0.077),
        (0.213, 0.024, 0.052, 0.041),
    ] {
        m.ring((p + V::Y * y).to_array(), r1, r2, h, 9, cloth);
    }
    m.ring((p + V::Y * 0.201).to_array(), 0.039, 0.034, 0.021, 8, WOOD);
}

fn crate_of_roots(m: &mut Mesh, p: V) {
    block(m, p, 0.348, 0.023, 0.284, WOOD);
    for sign in [-1., 1.] {
        block(m, p + V::X * (sign * 0.16), 0.024, 0.137, 0.284, OAK);
        for y in [0.019, 0.082] {
            block(
                m,
                p + V::new(0., y, sign * 0.135),
                0.335,
                0.049,
                0.016,
                WOOD,
            );
        }
    }
    for i in -1..=1 {
        for j in -1..=1 {
            let q = p + V::new(i as f32 * 0.092, 0.061, j as f32 * 0.084);
            m.ring(q.to_array(), 0.023, 0.049, 0.074, 7, BRICK);
            m.ring((q + V::Y * 0.135).to_array(), 0.049, 0.014, 0.026, 7, BRICK);
            m.ring((q + V::Y * 0.161).to_array(), 0.008, 0.026, 0.031, 5, JADE);
        }
    }
}

pub(in crate::ford::meadow::view::interior) fn cellar(
    m: &mut Mesh,
    room: Room,
    view: V,
    seed: u32,
    s: &Plan,
) {
    let Some(at) = s.supplies() else { return };
    let start = m.0.len();
    let (w, d) = (s.half.x, s.half.z);
    let cloth = s.textile.dye(None, [0.67, 0.49, 0.268]);
    block(m, -V::Y * 0.079, 2. * w, 0.076, 2. * d, ROCK);
    let rows = (d * 6.).ceil() as u32;
    let step = 2. * d / rows as f32;
    for i in 0..rows {
        let q = V::new(0., -0.004, -d + step * (i as f32 + 0.5));
        block(
            m,
            q,
            2. * w,
            0.005,
            step - 0.004,
            ROCK.map(|v| v * (0.72 + 0.24 * noise(seed + i))),
        );
    }
    for axis in [V::X, -V::X, V::Z, -V::Z] {
        let side = axis.x != 0.;
        let radius = if side { w } else { d };
        let half = if side { d } else { w };
        let courses = if axis.dot(view) > 0.1 { 1 } else { 6 };
        let tangent = V::new(axis.z, 0., -axis.x);
        let origin = axis * (radius - 0.045);
        for row in 0..courses {
            let n = (half * 4.).ceil() as u32 + row % 2;
            let width = 2. * half / n as f32;
            for i in 0..n {
                let p = origin
                    + V::Y * (row as f32 * 0.132)
                    + tangent * ((i as f32 + 0.5) * width - half);
                // Leave two complete masonry bays open high in opposite
                // walls. Iron bars admit air without taking any aisle space.
                if row == 4 && side && i == n / 2 {
                    for j in -2..=2 {
                        let bar = p + tangent * (j as f32 * width / 5.);
                        block(m, bar, 0.026, 0.132, 0.013, SLATE);
                    }
                    block(m, p - V::Y * 0.012, 0.122, 0.015, width, ROCK);
                    continue;
                }
                block(
                    m,
                    p,
                    if side { 0.09 } else { width - 0.004 },
                    0.131,
                    if side { width - 0.004 } else { 0.09 },
                    ROCK.map(|v| v * (0.65 + 0.32 * noise(seed + i + row * 19))),
                );
            }
        }
        if courses > 1 {
            block(
                m,
                origin + V::Y * 0.72,
                if side { 0.131 } else { 2. * w },
                0.066,
                if side { 2. * d } else { 0.131 },
                WOOD,
            );
        }
    }
    s.stairs.unwrap().draw(m);
    // A clear, straight aisle continues from the last tread to the sorting bench.
    let bench = V::new(w - 0.232, 0., at.z);
    table(m, bench, 0.25, 0.723, 0.245);
    book(m, bench + V::new(0., 0.245, 0.18));
    bottle(m, bench + V::new(0., 0.245, -0.228), JADE);
    m.ring(
        (bench + V::Y * 0.245).to_array(),
        0.066,
        0.099,
        0.069,
        10,
        WOOD,
    );
    m.ring(
        (bench + V::Y * 0.314).to_array(),
        0.087,
        0.05,
        0.026,
        10,
        BRASS,
    );
    let light = bench + V::new(0.095, 0.391, 0.258);
    block(m, light, 0.057, 0.141, 0.104, WOOD);
    block(
        m,
        light - V::X * 0.054,
        0.072,
        0.125,
        0.074,
        [1., 0.62, 0.12],
    );
    for y in [0., 0.12] {
        block(m, light + V::new(-0.049, y, 0.), 0.125, 0.018, 0.117, BRASS);
    }
    let n = ((2. * w - 0.427) / 0.535).floor() as u32;
    for i in 0..n {
        let x = (i as f32 - (n - 1) as f32 * 0.5) * 0.535;
        shelf(m, V::new(x, 0., 0.169 - d), seed + i, false);
        if i % 2 == 0 {
            crate_of_roots(m, V::new(x, 0., 0.515 - d));
        } else {
            for sign in [-1., 1.] {
                sack(m, V::new(x + sign * 0.114, 0., 0.508 - d), cloth);
            }
        }
    }
    for i in 0..((2. * w - 0.447) / 0.311).floor() as u32 {
        let p = V::new(-w + 0.283 + 0.311 * i as f32, 0., d - 0.29);
        if i % 3 == 2 {
            sack(m, p, LINEN);
        } else {
            barrel(m, p);
        }
    }
    // Leave room on both sides of the packing benches, including the cook's
    // east-west route along the bottom of the stairs and the central aisle.
    if w >= 1.95 && d >= 2.05 {
        for side in [-1., 1.] {
            let p = V::new(side * w * 0.48, 0., 0.32);
            table(m, p, 0.52, 1.14, 0.24);
            for z in [-0.35, 0.] {
                let q = p + V::new(0., 0.24, z);
                if side < 0. {
                    crate_of_roots(m, q);
                } else {
                    for x in [-0.12, 0.12] {
                        sack(m, q + V::X * x, if x < 0. { LINEN } else { cloth });
                    }
                }
            }
            book(m, p + V::new(-0.07, 0.24, 0.36));
            bottle(m, p + V::new(0.14, 0.24, 0.39), JADE);
            if d >= 2.45 {
                for dx in [-0.16, 0.16] {
                    barrel(m, p + V::new(dx, 0., 0.79));
                }
            }
        }
    }
    if d > 1.8 {
        for x in [-w + 0.316, w - 0.316] {
            for j in 0..3 {
                crate_of_roots(m, V::new(x, 0., d - 0.76 - j as f32 * 0.352));
            }
        }
    }
    for v in &mut m.0[start..] {
        v[1] -= Stairs::RISE;
    }
    room.finish(m, start);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cellar_and_hatch_use_one_opening_only_under_eligible_homes() {
        for side in 2..=5 {
            let half = footprint(side as f32, side as f32).half;
            let mut plan = Plan::new(half, 6);
            let mut mesh = Mesh::default();
            let room = Room::new(V::ZERO, V::ONE, Homes, 0);
            cellar(&mut mesh, room, V::ZERO, 4, &plan);
            assert!(mesh.0.is_empty());
            plan.cellar = true;
            plan.add_gallery();
            cellar(&mut mesh, room, V::ZERO, 4, &plan);
            assert!(mesh.0.iter().any(|v| v[1] < -0.83));
            assert!(mesh.0.iter().flatten().all(|x| x.is_finite()));
            assert!(mesh.0.iter().all(|v| v[1] < 0.28));
            let mut ground = Mesh::default();
            furnish_floor(&mut ground, room, V::ZERO, 4, &plan, 0);
            let z = plan.stairs.unwrap().bottom().z;
            // No foundation or runner over the centre of the cellar steps.
            for triangle in ground.0.as_chunks::<3>().0 {
                if triangle.iter().any(|v| v[1] > 0.01) {
                    continue;
                }
                assert!(
                    triangle.iter().all(|v| v[0] <= -1.)
                        || triangle.iter().all(|v| v[0] >= -0.09)
                        || triangle.iter().all(|v| v[2] <= z - 0.17)
                        || triangle.iter().all(|v| v[2] >= z + 0.17)
                );
            }
        }
    }
}
