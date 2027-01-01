use super::*;

/// Architectural operator and venue identity are independent. A gem exchange
/// may be an inn and still needs its private grocery counter.
#[derive(Clone, Copy)]
pub(super) struct Trade<'a> {
    pub kind: Use,
    pub venue: &'a str,
    pub style: u8,
    pub grade: u8,
    pub building: bool,
    pub worn: bool,
    pub secondary: bool,
    pub cloth: Color,
}
impl Trade<'_> {
    pub(super) fn draw(self, m: &mut Mesh) {
        self.stores(m);
        match self.kind {
            Industry => self.workshop(m),
            Farms => self.farm(m),
            _ if self.secondary => self.annex(m),
            _ => self.shop(m),
        }
    }

    // An extra crate, bin or roll of cloth for each level of fit-out.
    // Quantity indicates installed storage, not simulated stock.
    fn stores(self, m: &mut Mesh) {
        if self.grade == 0 && !self.building && !self.worn {
            return;
        }
        let base = V::new(0., 0., -0.472);
        let c = if self.worn { ROCK } else { OAK };
        block(m, base, 0.407, 0.105, 0.128, c);
        for i in 0..self.grade.min(6) {
            let q = base
                + V::new(
                    (f32::from(i % 3) - 1.) * 0.126,
                    0.105 + f32::from(i / 3) * 0.132,
                    0.,
                );
            block(m, q, 0.116, 0.132, 0.12, c);
            block(m, q + V::new(0., 0.052, 0.059), 0.049, 0.032, 0.008, BRASS);
        }
        if self.building {
            for x in [-0.185, 0.185] {
                block(m, base + V::X * x, 0.02, 0.53, 0.02, WOOD);
            }
            block(m, base + V::Y * 0.46, 0.39, 0.071, 0.025, BRASS);
        }
    }

    fn shop(self, m: &mut Mesh) {
        // The front right counter is kept in every venue so a shopping
        // resident always has a retail point reachable from the door.
        let counter = bench(m, COUNTER);
        block(m, counter - V::Y * 0.048, 0.385, 0.028, 0.397, self.cloth);
        match self.style {
            1 => {
                for i in -1..=1 {
                    gem(
                        m,
                        counter + V::new(i as f32 * 0.11, 0., 0.108),
                        [WATER, BRICK, JADE][(i + 1) as usize],
                    );
                }
            }
            2 => produce(m, counter + V::Z * 0.061, [JADE, BRASS]),
            _ => book(m, counter + V::Z * 0.109),
        }
        let end = counter - V::Z * 0.107;
        match self.venue {
            "Bakery" => {
                oven(m, LEFT, !self.worn);
                let p = bench(m, RIGHT);
                block(m, p, 0.307, 0.01, 0.263, LINEN);
                block(m, p + V::new(0., 0.011, -0.061), 0.28, 0.043, 0.043, OAK);
                for x in [-0.063, 0.063] {
                    m.ring(
                        (p + V::new(x, 0.011, 0.063)).to_array(),
                        0.057,
                        0.042,
                        0.042,
                        8,
                        IVORY,
                    );
                }
                barrel(m, NEAR, OAK);
                for i in -1..=1 {
                    loaf(m, end + V::X * (i as f32 * 0.117));
                }
            }
            "Inn" => {
                bed(m, V::new(-0.448, 0., -0.101), self.cloth);
                block(m, NEAR + V::Z * 0.121, 0.324, 0.154, 0.148, WOOD);
                block(m, NEAR + V::new(0., 0.076, 0.197), 0.07, 0.049, 0.01, BRASS);
                desk(m, RIGHT, self.cloth);
                m.ring(end.to_array(), 0.069, 0.021, 0.064, 8, BRASS);
                block(m, end + V::Y * 0.064, 0.019, 0.041, 0.019, INK);
            }
            "Tea house" => {
                let q = bench(m, LEFT);
                pot(m, q, JADE, OAK);
                dining(m, RIGHT, JADE);
                dining(m, NEAR, JADE);
                for x in [-0.085, 0.085] {
                    m.ring((end + V::X * x).to_array(), 0.036, 0.053, 0.071, 9, IVORY);
                    m.ring(
                        (end + V::new(x, 0.071, 0.)).to_array(),
                        0.046,
                        0.046,
                        0.003,
                        9,
                        OAK,
                    );
                }
            }
            "Brewery" => {
                let p = bench(m, LEFT);
                pot(m, p, COPPER, BRASS);
                block(m, p + V::Y * 0.155, 0.044, 0.213, 0.044, COPPER);
                block(m, p + V::new(0.069, 0.334, 0.), 0.173, 0.04, 0.044, COPPER);
                barrel(m, RIGHT, WOOD);
                barrel(m, NEAR, OAK);
                bottle(m, end, JADE);
            }
            "Restaurant" | "Banquet hall" => {
                let q = bench(m, LEFT);
                pot(m, q, INK, BRICK);
                dining(m, NEAR, self.cloth);
                if self.venue == "Restaurant" {
                    oven(m, RIGHT, !self.worn);
                } else {
                    dining(m, RIGHT, BRICK);
                }
                place(m, end, BRASS);
            }
            _ => {
                for (p, colors) in [(LEFT, [BRICK, BRASS]), (NEAR, [JADE, BRICK])] {
                    let q = bench(m, p);
                    produce(m, q, colors);
                }
                barrel(m, RIGHT, WOOD);
                bottle(m, end, JADE);
            }
        }
    }

    fn annex(self, m: &mut Mesh) {
        if self.venue == "Inn" {
            for x in [-0.445, 0.445] {
                bed(m, V::new(x, 0., 0.), self.cloth);
            }
        } else if matches!(self.venue, "Market" | "Bakery" | "Brewery") {
            barrel(m, LEFT, OAK);
            barrel(m, RIGHT, WOOD);
            desk(m, NEAR, self.cloth);
            let q = bench(m, COUNTER);
            produce(m, q, [BRICK, BRASS]);
        } else {
            for p in [LEFT, RIGHT, NEAR, COUNTER] {
                dining(m, p, self.cloth);
            }
        }
    }

    fn farm(self, m: &mut Mesh) {
        barrel(m, RIGHT, WOOD);
        let q = bench(m, LEFT);
        produce(m, q, [BRASS, JADE]);
        desk(m, NEAR, self.cloth);
        let p = bench(m, COUNTER);
        produce(m, p, [BRICK, BRASS]);
    }

    fn workshop(self, m: &mut Mesh) {
        let p = bench(m, COUNTER);
        hammer(m, p, ROCK);
        match self.style {
            1 => {
                oven(m, LEFT, !self.worn);
                anvil(m, RIGHT);
                pot(m, NEAR, INK, WATER);
            }
            2 => {
                let q = bench(m, LEFT);
                for i in -1..=1 {
                    block(
                        m,
                        q + V::Z * (i as f32 * 0.081),
                        0.31,
                        0.055,
                        0.067,
                        PLASTER,
                    );
                }
                barrel(m, RIGHT, OAK);
                seat(m, NEAR, JADE);
            }
            _ => {
                let q = bench(m, LEFT);
                for x in [-0.127, 0.127] {
                    block(m, q + V::X * x, 0.025, 0.285, 0.034, WOOD);
                }
                block(m, q + V::Y * 0.285, 0.306, 0.048, 0.048, WOOD);
                for i in -4..=4 {
                    block(
                        m,
                        q + V::X * (i as f32 * 0.024),
                        0.285 * 0.05,
                        0.285,
                        0.011,
                        LINEN,
                    );
                }
                block(
                    m,
                    q + V::new(0., 0.003, 0.02),
                    0.205,
                    0.159,
                    0.017,
                    self.cloth,
                );
                barrel(m, RIGHT, SLATE);
                for i in 0..4 {
                    block(
                        m,
                        NEAR + V::Y * (i as f32 * 0.055),
                        0.28,
                        0.052,
                        0.235,
                        [ROCK, SLATE][i % 2],
                    );
                }
            }
        }
    }
}

fn loaf(m: &mut Mesh, p: V) {
    m.ring(p.to_array(), 0.055, 0.041, 0.055, 8, BRASS);
    block(m, p + V::Y * 0.055, 0.018, 0.006, 0.06, PLASTER);
}
fn dining(m: &mut Mesh, p: V, c: Color) {
    table(m, p - V::Z * 0.103, 0.383, 0.212, 0.245);
    block(m, p + V::new(0., 0.245, -0.103), 0.202, 0.005, 0.212, c);
    place(m, p + V::new(0., 0.25, -0.103), BRICK);
    seat(m, p + V::Z * 0.136, c);
}
impl Trade<'_> {
    pub(super) fn taproom(self, m: &mut Mesh, origin: V, plan: venues::Taproom) {
        use social::taproom::*;
        let h = half(plan);
        let tint = if self.venue == "Pub" { JADE } else { BRICK };
        let wood = if self.worn { ROCK } else { OAK };
        // The second indoor party sits above the stair in a deep taproom.
        for i in 0..plan.indoor_pairs().min(1) {
            pair(m, origin + table_at(plan, i), tint);
        }
        patio(m, origin, plan, tint);
        for i in 0..plan.stools() {
            stool(m, origin + bar_stool(i), tint);
        }
        // Backbar with two ranks of bottles, copper taps, a serving rail
        // and a ledger at the grocery end. Staff enter from the left.
        let length = h.x - 0.372;
        let counter = origin + V::X * (0.24 + length * 0.5);
        block(m, counter, length, 0.245, 0.161, wood);
        block(m, counter + V::Z * 0.086, length, 0.031, 0.022, BRASS);
        block(
            m,
            counter + V::Y * 0.245,
            length + 0.036,
            0.031,
            0.192,
            WOOD,
        );
        block(
            m,
            counter + V::Y * 0.276,
            length + 0.038,
            0.009,
            0.191,
            BRASS,
        );
        book(m, origin + V::new(0.348, 0.285, 0.));
        let shelf = counter - V::Z * (h.z - 0.122);
        block(m, shelf, length, 0.625, 0.057, WOOD);
        for row in 0..2 {
            let rack = shelf + V::new(0., 0.289 + row as f32 * 0.167, 0.046);
            block(m, rack, length, 0.028, 0.118, wood);
            let count = if plan.wide { 9 } else { 4 };
            for i in 0..count {
                let q = rack
                    + V::new(
                        length * ((i as f32 + 0.5) / count as f32 - 0.5),
                        0.028,
                        0.023,
                    );
                bottle(
                    m,
                    q,
                    [JADE, BRICK, COPPER, WATER][(i + row + self.grade as usize) % 4],
                );
            }
        }
        for i in 0..if plan.wide { 3 } else { 1 } {
            let tap = origin + V::new(h.x - 0.211 - i as f32 * 0.163, 0.285, -0.045);
            block(m, tap, 0.034, 0.137, 0.036, COPPER);
            block(
                m,
                tap + V::new(0., 0.096, -0.028),
                0.042,
                0.035,
                0.089,
                BRASS,
            );
            block(m, tap + V::Y * 0.137, 0.04, 0.061, 0.043, tint);
        }
        let back = origin - V::Z * (h.z - 0.105);
        if self.venue == "Pub" {
            block(m, back, 0.048, 0.53, 0.042, WOOD);
            let start = m.0.len();
            for (i, c) in [INK, LINEN, BRICK, INK, BRASS].into_iter().enumerate() {
                let r = 0.151 - i as f32 * 0.032;
                m.ring([0., 0.021 + i as f32 * 0.006, 0.], r, r, 0.006, 18, c);
            }
            for v in &mut m.0[start..] {
                v.swap(1, 2);
                v[0] += back.x;
                v[1] += back.y + 0.427;
                v[2] += back.z;
            }
        } else {
            // A curtained storytelling nook and an open songbook.
            block(m, back, 0.396, 0.638, 0.028, tint);
            for x in [-0.17, 0.17] {
                block(m, back + V::X * x, 0.041, 0.639, 0.062, BRASS);
            }
            block(m, back + V::Y * 0.593, 0.385, 0.018, 0.044, BRASS);
            let stand = back + V::new(-0.224, 0., 0.28);
            block(m, stand, 0.043, 0.287, 0.048, WOOD);
            block(m, stand + V::Y * 0.287, 0.139, 0.021, 0.117, wood);
            book(m, stand + V::Y * 0.308);
        }
        if plan.wide {
            barrel(m, origin + V::new(-h.x + 0.268, 0., -h.z + 0.265), wood);
        }
    }
}
#[test]
fn all_private_stages_keep_an_open_pedestrian_lane() {
    let mut seen = std::collections::BTreeSet::new();
    for kind in [Commerce, Farms, Industry] {
        for style in 0..3 {
            for grade in 0..7 {
                for venue in [
                    "Market",
                    "Pub",
                    "Tavern",
                    "Restaurant",
                    "Bakery",
                    "Inn",
                    "Tea house",
                    "Brewery",
                    "Banquet hall",
                ] {
                    for secondary in [false, true] {
                        let mut mesh = Mesh::default();
                        let trade = Trade {
                            kind,
                            style,
                            grade,
                            venue,
                            secondary,
                            cloth: JADE,
                            building: grade == 4,
                            worn: grade == 2,
                        };
                        if kind == Commerce && matches!(venue, "Pub" | "Tavern") && !secondary {
                            for (wide, deep) in
                                [(true, true), (true, false), (false, true), (false, false)]
                            {
                                mesh.0.clear();
                                let plan = venues::Taproom { wide, deep };
                                trade.taproom(&mut mesh, V::ZERO, plan);
                                let half = social::taproom::half(plan);
                                let front = half.z + if deep { 1.079 } else { 0. };
                                assert!(!mesh.0.is_empty());
                                for v in &mesh.0 {
                                    assert!(
                                        v[0].abs() < half.x.max(if deep { 0.99 } else { 0. })
                                            && (-half.z..front).contains(&v[2])
                                            && (0.0..0.795).contains(&v[1]),
                                        "{venue} {plan:?} {v:?}"
                                    );
                                }
                                for t in mesh.0.as_chunks::<3>().0 {
                                    assert!(
                                        t.iter().all(|v| v[0] < -0.115)
                                            || t.iter().all(|v| v[0] > 0.115)
                                            || t.iter().all(|v| v[2] < 0.179 - half.z),
                                        "{venue} {plan:?} {t:?}"
                                    );
                                }
                            }
                        } else {
                            trade.draw(&mut mesh);
                            check_aisle(&mesh);
                        }
                        if kind == Commerce && grade == 0 && style == 0 && !secondary {
                            seen.insert(
                                mesh.0
                                    .iter()
                                    .map(|v| v.map(f32::to_bits))
                                    .collect::<Vec<_>>(),
                            );
                        }
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 9);
}
#[test]
fn catalogue_trade_equipment_for_each_upgrade_and_style() {
    for (kind, venues) in [
        (
            Commerce,
            &[
                "Market",
                "Pub",
                "Restaurant",
                "Bakery",
                "Inn",
                "Tavern",
                "Tea house",
                "Brewery",
                "Banquet hall",
            ][..],
        ),
        (Industry, &["Workshop"][..]),
        (Farms, &["Farm"][..]),
    ] {
        for &venue in venues {
            for style in 0..8 {
                for grade in 0..=6 {
                    for (building, worn, secondary) in [
                        (false, false, false),
                        (false, true, false),
                        (true, false, false),
                        (false, false, true),
                    ] {
                        let mut m = Mesh::default();
                        Trade {
                            kind,
                            venue,
                            style,
                            grade,
                            building,
                            worn,
                            secondary,
                            cloth: LINEN,
                        }
                        .draw(&mut m);
                        assert!(!m.0.is_empty() && m.0.len().is_multiple_of(3));
                        assert!(
                            m.0.iter().all(|v| v.iter().all(|n| n.is_finite())
                                && v[0].abs() < 1.
                                && v[2].abs() < 1.),
                            "{kind:?} {venue} {style} {grade}"
                        );
                    }
                }
            }
        }
    }
}
