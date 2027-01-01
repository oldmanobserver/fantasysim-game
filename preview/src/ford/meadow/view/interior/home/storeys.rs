//! A continuous stairwell serves every residential storey. Furniture is
//! authored in local metres and the same landing points drive the walkers.
use super::*;
use gallery::Stairs;

impl Plan {
    pub(in crate::ford::meadow::view::interior) fn arrange_storeys(&mut self, levels: usize) {
        debug_assert!(self.stairs.is_some() && (2..=4).contains(&levels));
        self.storeys = levels;
        let mut next = usize::from(self.pair.is_some());
        for (i, (bed, aisle)) in self.beds.iter_mut().zip(&mut self.bed_approach).enumerate() {
            let level = if self.pair.is_some_and(|pair| pair.contains(&i)) {
                1
            } else {
                let result = 1 + next % (levels - 1);
                next += 1;
                result
            };
            aisle.y = level as f32 * Stairs::RISE;
            bed.y = aisle.y + 0.255;
        }
    }

    pub(in crate::ford::meadow::view::interior) fn bed_level(&self, i: usize) -> usize {
        (self.bed_approach[i].y / Stairs::RISE).round() as usize
    }

    // The front cross aisle is shared by the reading desk and basin.
    pub(in crate::ford::meadow::view::interior) fn upstairs(
        &self,
        level: usize,
        action: &str,
    ) -> Option<(V, V)> {
        let (w, d) = (self.half.x, self.half.z);
        let y = level as f32 * Stairs::RISE;
        match action {
            "Playing" if level <= 1 => Some((V::new(-0.345, y, d - 0.728), -V::X)),
            "Reading" => Some((V::new(w - 0.476, y, d - 0.51), V::Z)),
            "Washing" => Some((V::new(-w + 0.445, y, d - 0.51), V::Z)),
            "Tidying up" => Some((V::new(w - 0.436, y, 1.46 - d), V::X)),
            _ => None,
        }
    }
}

fn keepsake(m: &mut Mesh, p: V, mask: u8, level: usize, cloth: Color) {
    let Some(thread) = (0..8)
        .filter(|i| mask & (1 << i) != 0)
        .cycle()
        .nth(level - 1)
    else {
        return;
    };
    match thread {
        0 => book(m, p),
        1 => {
            // A hammered tankard
            m.ring(p.to_array(), 0.053, 0.045, 0.102, 8, ROCK);
            for y in [0.006, 0.094] {
                m.ring((p + V::Y * y).to_array(), 0.055, 0.055, 0.011, 8, BRASS);
            }
            block(m, p + V::new(0.053, 0.027, 0.), 0.024, 0.057, 0.022, BRASS);
        }
        2 => {
            // Potted sapling
            m.ring(p.to_array(), 0.042, 0.067, 0.081, 9, BRICK);
            for i in -1..=1 {
                let top = p + V::new(i as f32 * 0.054, if i == 0 { 0.223 } else { 0.174 }, 0.);
                crate::actors::rod(m, p + V::Y * 0.074, top, 0.007, 0.007, WOOD);
                m.ring((top - V::Y * 0.05).to_array(), 0.04, 0.004, 0.084, 6, JADE);
            }
        }
        3 => {
            // Brass hourglass
            for y in [0., 0.153] {
                block(m, p + V::Y * y, 0.12, 0.014, 0.111, BRASS);
            }
            m.ring((p + V::Y * 0.014).to_array(), 0.049, 0.008, 0.071, 8, LINEN);
            m.ring((p + V::Y * 0.085).to_array(), 0.008, 0.049, 0.068, 8, LINEN);
        }
        4 => {
            m.ring(p.to_array(), 0.074, 0.094, 0.055, 12, OAK);
            for dx in [-0.039, 0.039] {
                m.ring(
                    (p + V::new(dx, 0.043, 0.)).to_array(),
                    0.041,
                    0.023,
                    0.05,
                    7,
                    BRICK,
                );
            }
        }
        5 => {
            for x in -1..=1 {
                m.ring(
                    (p + V::X * (x as f32 * 0.055)).to_array(),
                    0.039,
                    0.002,
                    if x == 0 { 0.225 } else { 0.133 },
                    5,
                    cloth,
                );
            }
        }
        6 => {
            m.ring(p.to_array(), 0.057, 0.078, 0.13, 9, WOOD);
            m.ring((p + V::Y * 0.13).to_array(), 0.082, 0.082, 0.014, 9, LINEN);
        }
        _ => {
            bottle(m, p - V::X * 0.047, JADE);
            bottle(m, p + V::X * 0.047, BRICK);
        }
    }
}

pub(super) fn upper(
    m: &mut Mesh,
    s: &Plan,
    level: usize,
    view: V,
    seed: u32,
    plaster: Color,
    cloth: Color,
) {
    let Some(stair) = s.stairs else { return };
    let start = m.0.len();
    let (w, d) = (s.half.x, s.half.z);
    let shade = s.textile.dye(None, [cloth, SLATE, JADE][level - 1]);
    stair.deck(m, seed + level as u32);
    walls(m, s, view, plaster, true);
    if level + 1 < s.storeys {
        stair.draw(m);
    } else if view == V::ZERO {
        rect(m, V::Y * 0.805, -2. * w, 2. * d, WOOD);
        block(m, V::Y * 0.805, 2. * w, 0.035, 2. * d, WOOD);
    }

    // Two private sleeping bays, with a shared foot aisle at z=0.992-d.
    let mut screen = |p: V, x: f32, z: f32| {
        let h = if view == V::ZERO { 0.762 } else { 0.137 };
        block(m, p, x, h, z, plaster);
        block(m, p + V::Y * h, x + 0.013, 0.026, z + 0.013, WOOD);
    };
    screen(V::new(0., 0., 0.438 - d), 0.044, 0.769);
    screen(V::new((w + 0.53) * 0.5, 0., 1.191 - d), w - 0.63, 0.043);
    if d >= 2. {
        for side in [-1., 1.] {
            screen(
                V::new(side * (w + 0.58) * 0.5, 0., 1.833 - d),
                w - 0.7,
                0.041,
            );
        }
    }
    for side in [-1., 1.] {
        let occupied = s
            .beds
            .iter()
            .enumerate()
            .any(|(i, p)| s.bed_level(i) == level && p.x * side > 0.);
        if !occupied {
            shelf(m, V::new(side * (w - 0.443), 0., 0.16 - d), seed, true);
            detail::fixture(
                m,
                &Fixture::Settee,
                V::new(side * (w - 0.933), 0., 0.454 - d),
                0.237,
                0.626,
                shade,
            );
        }
        if w >= 2. {
            let p = V::new(side * (w - 1.685), 0., 0.319 - d);
            table(m, p, 0.32, 0.281, 0.202);
            let q = p + V::Y * 0.202;
            book(m, q + V::Z * 0.061);
            let light = q + V::new(0.07 * side, 0., -0.066);
            m.ring(light.to_array(), 0.061, 0.024, 0.084, 10, BRASS);
            m.ring(
                (light + V::Y * 0.084).to_array(),
                0.083,
                0.048,
                0.102,
                10,
                LINEN,
            );
        }
    }

    // Folded linens and a family keepsake on the chest.
    let chest = V::new(w - 0.201, 0., 1.46 - d);
    block(m, chest, 0.216, 0.298, 0.39, WOOD);
    for y in [0.014, 0.155] {
        block(m, chest + V::new(-0.109, y, 0.), 0.017, 0.127, 0.371, OAK);
        block(
            m,
            chest + V::new(-0.126, y + 0.05, 0.),
            0.018,
            0.032,
            0.052,
            BRASS,
        );
    }
    for j in 0..3 {
        block(
            m,
            chest + V::new(0., 0.298 + j as f32 * 0.029, -0.095),
            0.173,
            0.028,
            0.16,
            if j == 1 { shade } else { LINEN },
        );
    }
    keepsake(
        m,
        chest + V::new(0., 0.298, 0.091),
        s.textile.roots,
        level,
        shade,
    );
    let origin = |action| s.upstairs(0, action).unwrap().0;
    let chair = origin("Reading");
    detail::fixture(m, &Fixture::Desk, chair + V::Z * 0.306, 0.655, 0.249, shade);
    table(m, chair, 0.155, 0.15, 0.16);
    let basin = origin("Washing") + V::Z * 0.306;
    table(m, basin, 0.568, 0.246, 0.221);
    m.ring(
        (basin + V::Y * 0.221).to_array(),
        0.061,
        0.102,
        0.073,
        12,
        LINEN,
    );
    m.ring(
        (basin + V::Y * 0.294).to_array(),
        0.088,
        0.088,
        0.002,
        12,
        [0.16, 0.52, 0.7],
    );
    bottle(m, basin + V::new(-0.172, 0.221, 0.), JADE);
    millwork::features(m, s, level, view, shade);

    let len = 2. * d - 2.05;
    let rug = V::new(0., 0.004, d - 0.313 - len * 0.5);
    rect(m, rug, 1.15, len, shade);
    rect(m, rug + V::Y * 0.001, 1.078, len - 0.072, BRASS);
    rect(m, rug + V::Y * 0.002, 1.035, len - 0.115, shade);
    if d >= 2. {
        let z = 2.326 - d;
        detail::fixture(
            m,
            &Fixture::Settee,
            V::new(w - 0.226, 0., z),
            0.233,
            0.628,
            shade,
        );
        detail::fixture(
            m,
            &Fixture::Tea,
            V::new(w - 0.686, 0., z),
            0.212,
            0.418,
            shade,
        );
        detail::fixture(
            m,
            &Fixture::Cupboard,
            V::new(-w + 0.203, 0., z),
            0.23,
            0.667,
            shade,
        );
        if w > 2. {
            for x in [-w + 0.838, w - 1.218] {
                shelf(m, V::new(x, 0., 1.972 - d), seed + level as u32, level >= 2);
            }
            if d > 2.5 {
                for x in [-w + 0.58, w - 0.58] {
                    let p = V::new(x, 0., 0.563);
                    rect(m, p + V::Y * 0.004, 0.88, 1.01, shade);
                    table(m, p, 0.684, 0.369, 0.243);
                    for i in 0..3 {
                        let q = p + V::new((i as f32 - 1.) * 0.213, 0.244, 0.);
                        match level {
                            1 => block(m, q, 0.184, 0.077, 0.266, [LINEN, shade, BRICK][i]),
                            2 => book(m, q),
                            _ => bottle(m, q, [BRICK, JADE, SLATE][i]),
                        }
                    }
                }
            }
        }
    }
    for v in &mut m.0[start..] {
        v[1] += level as f32 * Stairs::RISE;
    }
    // Beds already have absolute heights, including the occupants' feet.
    beds(m, s, cloth, level);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_floor_has_a_full_deck_and_a_clear_stairwell() {
        for (width, depth) in [(2., 2.), (2., 3.), (5., 5.)] {
            let mut s = Plan::new(footprint(width, depth).half, 6);
            s.add_gallery();
            s.join_beds(0, 4);
            s.arrange_storeys(4);
            assert_eq!(s.bed_level(0), s.bed_level(4));
            let stair = s.stairs.unwrap();
            let mut mesh = Mesh::default();
            stair.deck(&mut mesh, 31);
            let mut area = 0.;
            for triangle in mesh.0.as_chunks::<3>().0 {
                if triangle.iter().any(|v| (v[1] - 0.001).abs() > 0.0001) {
                    continue;
                }
                let point = |i: usize| V::new(triangle[i][0], 0., triangle[i][2]);
                let (a, b, c) = (point(0), point(1), point(2));
                area += (b - a).cross(c - a).length() * 0.5;
                let z = stair.bottom().z;
                assert!(
                    triangle.iter().all(|v| v[0] <= -1.009)
                        || triangle.iter().all(|v| v[0] >= 0.009)
                        || triangle.iter().all(|v| v[2] <= z - 0.205)
                        || triangle.iter().all(|v| v[2] >= z + 0.205)
                );
            }
            assert!(area > 4. * s.half.x * s.half.z * 0.91);
            for level in 1..4 {
                assert!((0..s.beds.len()).any(|i| s.bed_level(i) == level));
                let mut mesh = Mesh::default();
                s.textile.roots = 255;
                furnish_floor(
                    &mut mesh,
                    Room::new(V::ZERO, V::ONE, Homes, 0),
                    V::ZERO,
                    1,
                    &s,
                    level,
                );
                assert!(mesh.0.iter().flatten().all(|v| v.is_finite()));
                assert!(mesh
                    .0
                    .iter()
                    .all(|v| v[1] >= level as f32 * Stairs::RISE - 0.05));
            }
        }
    }
}
