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
            "Pub" | "Tavern" => {
                barrel(m, LEFT, OAK);
                bottles(m, RIGHT);
                if self.venue == "Pub" {
                    target(m, NEAR);
                } else {
                    dining(m, NEAR, self.cloth);
                }
                for x in [-0.091, 0., 0.091] {
                    bottle(m, end + V::X * x, COPPER);
                }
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
fn bottles(m: &mut Mesh, p: V) {
    let q = bench(m, p);
    for i in -1..=1 {
        bottle(
            m,
            q + V::X * (i as f32 * 0.106),
            if i == 0 { BRICK } else { JADE },
        );
    }
}
fn target(m: &mut Mesh, p: V) {
    block(m, p, 0.061, 0.53, 0.061, WOOD);
    let start = m.0.len();
    for (i, c) in [INK, LINEN, BRICK, INK, BRASS].into_iter().enumerate() {
        let r = 0.169 - i as f32 * 0.036;
        m.ring([0., i as f32 * 0.007, 0.], r, r, 0.007, 14, c);
    }
    for v in &mut m.0[start..] {
        v.swap(0, 1);
        v[0] += p.x + 0.034;
        v[1] += 0.432;
        v[2] += p.z;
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
                    "Restaurant",
                    "Bakery",
                    "Inn",
                    "Tavern",
                    "Tea house",
                    "Brewery",
                    "Banquet hall",
                ] {
                    for secondary in [false, true] {
                        let mut mesh = Mesh::default();
                        Trade {
                            kind,
                            style,
                            grade,
                            venue,
                            secondary,
                            cloth: JADE,
                            building: grade == 4,
                            worn: grade == 2,
                        }
                        .draw(&mut mesh);
                        check_aisle(&mesh);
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
