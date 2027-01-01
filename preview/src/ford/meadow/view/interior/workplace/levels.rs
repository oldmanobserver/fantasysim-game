//! Multi-storey workshops. Mesh and walking code share the flight endpoints.
//! Horizontal positions use room coordinates, rise is always in world units.
use super::*;
mod fixtures;
use civic::Station::{self, *};

pub(in crate::ford::meadow) const RISE: f32 = 1.2;

pub(in crate::ford::meadow) fn storeys(g: &Meadow, id: Id) -> usize {
    let city = &g.city;
    if let Some(s) = city.world.services.sites.get(&id) {
        return if s.progress < 6 {
            1
        } else {
            civic_height(s.kind)
        };
    }
    let (Some(plot), Some(lot)) = (city.world.plots.get(&id), city.world.lots.get(&id)) else {
        return 1;
    };
    if !lot.built() {
        return 1;
    }
    let grade = city.business_stage(id).0;
    match lot.kind {
        Commerce if city.taproom(id).is_some() => 1 + usize::from(plot.depth > 1),
        Commerce if city.venue_kind(id) == "Inn" => {
            if grade >= 4 {
                3
            } else {
                2
            }
        }
        Commerce
            if grade >= 2
                || (plot.depth > 1
                    && matches!(
                        city.venue_kind(id),
                        "Bakery" | "Restaurant" | "Banquet hall" | "Tea house" | "Brewery"
                    )) =>
        {
            2 + usize::from(grade >= 4) + usize::from(grade >= 6)
        }
        Industry if !city.extraction(id) && plot.width > 1 => 2 + usize::from(grade >= 4),
        Clinic if city.clinic_wing(id).is_some() => 2,
        School if city.classrooms(id) => 2,
        _ => 1,
    }
}

pub(in crate::ford::meadow::view) fn civic_height(k: Kind) -> usize {
    use Kind::*;
    match k {
        Stadium | Arena | Archery | RuneField | RaceTrack | Pavilion | Grove | SacredGrove
        | Moonwell | Druids | LifeTree => 1,
        University | Academy | Archive | Cathedral => 4,
        TownHall | Guild | Hospital | Watch | GreatForge | Engineering | Vault | Merchants
        | Runes | Masons | Ancestors => 3,
        Library | Bank | Temple | Granary | Forge | Fire | Kitchen | Shelter | Mint | Exchange => 2,
    }
}

pub(super) struct Deck {
    pub(super) level: usize,
    pub(super) count: usize,
}

#[derive(Clone, Copy)]
pub(in crate::ford::meadow::view::interior) struct Flight {
    pub start: V,
    pub end: V,
    pub cross: V,
    pub landing: V,
    pub width: f32,
}

impl Flight {
    pub(in crate::ford::meadow::view::interior) fn new(scale: V, tap: bool) -> Self {
        if tap {
            // Leave the entertainer and the pub's throwing line in place.
            let x = -scale.x * 0.41;
            return Self {
                start: V::new(x, 0., -0.135),
                end: V::new(x, 0., -0.953),
                cross: V::new(0., 0., 0.025),
                landing: V::new(0., 0., -1.084),
                width: 0.285,
            };
        }
        let x = (0.345 * scale.x).min(0.75);

        // In deep rooms the transverse aisle must pass behind the headboards.
        let deep = scale.z >= 1.9;
        let z = if deep { -0.439 } else { -0.424 } * scale.z;
        let aisle = if deep { -0.254 } else { -0.142 } * scale.z;
        Self {
            start: V::new(-x, 0., z),
            end: V::new(x, 0., z),
            cross: V::new(0., 0., aisle),
            landing: V::new(0., 0., aisle),
            width: (0.29 * scale.z).min(0.38),
        }
    }

    pub(in crate::ford::meadow::view::interior) fn points(self) -> [V; 8] {
        let axis = (self.end - self.start).normalize();
        let low = self.start - axis * 0.145;
        let high = self.end + axis * 0.145;
        let top = V::Y * RISE;
        [
            self.cross,
            self.cross + axis * (low - self.cross).dot(axis),
            low,
            self.start,
            self.end + top,
            high + top,
            self.landing + axis * (high - self.landing).dot(axis) + top,
            self.landing + top,
        ]
    }

    fn draw(self, m: &mut Mesh) {
        let axis = (self.end - self.start).normalize();
        let across = V::new(-axis.z, 0., axis.x);
        let size =
            axis.abs() * (self.end.distance(self.start) / 14. + 0.002) + across.abs() * self.width;
        for i in 0..14 {
            let t = (i as f32 + 0.5) / 14.;
            let p = self.start.lerp(self.end, t) + V::Y * (RISE * (i + 1) as f32 / 14.);
            block(m, p - V::Y * 0.094, size.x, 0.094, size.z, WOOD);
            block(
                m,
                p - V::Y * 0.014,
                size.x + 0.004,
                0.014,
                size.z + 0.004,
                if i % 2 == 0 { OAK } else { BRASS },
            );
        }
        let edge = across * (self.width * 0.5 - 0.011);
        for side in [-1., 1.] {
            let a = self.start + edge * side;
            let b = self.end + edge * side + V::Y * RISE;
            for j in 0..=4 {
                block(m, a.lerp(b, j as f32 / 4.), 0.024, 0.241, 0.024, OAK);
            }
            crate::actors::rod(m, a + V::Y * 0.238, b + V::Y * 0.238, 0.014, 0.014, BRASS);
        }
    }

    fn aperture(self) -> (V, V) {
        let axis = (self.end - self.start).normalize();
        let edge = V::new(axis.z.abs(), 0., axis.x.abs()) * (self.width * 0.5 + 0.012);
        (
            self.start.min(self.end) - edge,
            self.start.max(self.end) + edge,
        )
    }

    // When the floor below is hidden or spread out, keep a lined stairwell
    // and the actual descending treads instead of a view through to terrain.
    fn descending(self, m: &mut Mesh) {
        let (lo, hi) = self.aperture();
        let base = (lo + hi) * 0.5 - V::Y * RISE;
        let span = hi - lo;
        block(
            m,
            base - V::Y * 0.034,
            span.x + 0.032,
            0.034,
            span.z + 0.032,
            INK,
        );
        for sign in [-1., 1.] {
            block(
                m,
                base + V::X * sign * (span.x * 0.5 + 0.008),
                0.016,
                RISE - 0.046,
                span.z,
                WOOD,
            );
            block(
                m,
                base + V::Z * sign * (span.z * 0.5 + 0.008),
                span.x + 0.032,
                RISE - 0.046,
                0.016,
                WOOD,
            );
        }
        let start = m.0.len();
        self.draw(m);
        for v in &mut m.0[start..] {
            v[1] -= RISE;
        }
    }

    // Clip both horizontal slabs around the same opening. There is no
    // invisible ceiling through the stairs in a first-person view.
    fn slab(self, m: &mut Mesh, scale: V, y: f32, opening: bool, color: Color) {
        let x = 0.737 * scale.x;
        let z = 0.627 * scale.z;
        let mut panel = |a: f32, b: f32, c: f32, d: f32| {
            if c > a && d > b {
                block(
                    m,
                    V::new((a + c) * 0.5, y - 0.046, (b + d) * 0.5),
                    c - a,
                    0.046,
                    d - b,
                    color,
                );
            }
        };
        if !opening {
            panel(-x, -z, x, z);
            return;
        }
        let (lo, hi) = self.aperture();
        panel(-x, -z, x, lo.z);
        panel(-x, hi.z, x, z);
        panel(-x, lo.z, lo.x, hi.z);
        panel(hi.x, lo.z, x, hi.z);
    }
}

impl Deck {
    pub(super) fn draw(&self, g: &Meadow, id: Id, m: &mut Mesh, room: Room, view: V, seed: u32) {
        let start = m.0.len();
        let tap = g.city.taproom(id);
        let flight = Flight::new(room.scale, tap.is_some());
        let upper = self.level + 1 < self.count;
        let cloth = [JADE, BRICK, SLATE, IVORY][(seed as usize + self.level) % 4];
        let mut walls = room;
        walls.origin = V::ZERO;
        walls.scale.y = RISE / 0.79;
        for axis in [V::X, -V::X, V::Z, -V::Z] {
            wall(m, axis, view, if room.style == 1 { ROCK } else { PLASTER });
        }
        walls.finish(m, start);
        flight.slab(
            m,
            room.scale,
            0.,
            self.level > 0,
            if room.style == 1 { ROCK } else { OAK },
        );
        if view == V::ZERO {
            flight.slab(m, room.scale, RISE, upper, WOOD);
        }

        use crate::ford::meadow::floors::Mode;
        if self.level > 0 && matches!(g.floor_mode(id), Mode::Only(_) | Mode::Spread) {
            flight.descending(m);
        }
        if upper {
            flight.draw(m);
        }
        let floor = |x, z| V::new(x * room.scale.x, 0., z * room.scale.z);
        if let Some(plan) = tap {
            if self.level == 0 {
                let (grade, building, worn) = g.city.business_stage(id);
                trade::Trade {
                    kind: Commerce,
                    venue: g.city.venue_kind(id),
                    style: room.style,
                    grade,
                    building,
                    worn,
                    secondary: false,
                    cloth,
                }
                .taproom(m, V::ZERO, plan);
            } else {
                social::taproom::pair(m, floor(-0.429, 0.166), cloth);
                bed(m, floor(0.421, 0.207), cloth);
                shelf(m, floor(0.39, -0.494), seed, true);
                barrel(m, floor(0.391, -0.291), WOOD);
                rect(m, floor(0., 0.05) + V::Y * 0.004, 0.328, 1.423, cloth);
                if plan.wide {
                    desk(m, floor(0.46, -0.088), cloth);
                    shelf(m, floor(-0.478, 0.486), seed, false);
                }
            }
        } else {
            rect(
                m,
                floor(0., 0.245) + V::Y * 0.004,
                0.383,
                0.582 * room.scale.z,
                cloth,
            );
            for x in [-0.164, 0.164] {
                rect(
                    m,
                    floor(0., 0.245) + V::new(x, 0.005, 0.),
                    0.013,
                    0.571 * room.scale.z,
                    BRASS,
                );
            }
            if let Some(site) = g.city.world.services.sites.get(&id) {
                let wing = usize::from(room.origin.x > 0.);
                let program = program(site.kind, wing, self.level);
                for (index, item) in program.into_iter().enumerate() {
                    let x = if index % 2 == 0 { -0.445 } else { 0.445 };
                    let z = if index < 2 {
                        if item == Bed {
                            0.01
                        } else {
                            0.083
                        }
                    } else {
                        0.404
                    };
                    item.draw(m, floor(x, z), cloth, site.staff > 0, seed + index as u32);
                }
            } else if room.kind == School {
                for x in [-0.547, -0.343, 0.343, 0.547] {
                    let q = floor(x, 0.22);
                    table(m, q - V::Z * 0.094, 0.201, 0.21, 0.232);
                    book(m, q + V::new(0., 0.232, -0.094));
                    seat(m, q + V::Z * 0.164, cloth);
                }
            } else {
                self.shop(g, id, m, room, cloth, seed);
            }
        }
        // Brass studs on both door posts identify floors at close range.
        for i in 0..=self.level {
            for sign in [-1., 1.] {
                block(
                    m,
                    floor(0.244 * sign, 0.55) + V::Y * (0.056 + i as f32 * 0.058),
                    0.039,
                    0.031,
                    0.029,
                    BRASS,
                );
            }
        }
        for v in &mut m.0[start..] {
            let p = V::new(v[0], v[1], v[2]) + room.origin;
            v[..3].copy_from_slice(&p.to_array());
        }
    }

    fn shop(&self, g: &Meadow, id: Id, m: &mut Mesh, room: Room, cloth: Color, seed: u32) {
        let city = &g.city;
        let venue = city.venue_kind(id);
        let staff = city.staffed(id);
        let left = V::new(-0.445 * room.scale.x, 0., 0.248 * room.scale.z);
        let right = V::new(-left.x, 0., left.z);
        if room.scale.x > 1.8 && room.scale.z > 1.5 {
            for sign in [-1., 1.] {
                let p = V::new(sign * 0.573 * room.scale.x, 0., -0.04 * room.scale.z);
                let front = V::new(sign * 0.473 * room.scale.x, 0., 0.492 * room.scale.z);
                if room.scale.z >= 1.9 {
                    if venue == "Brewery" {
                        fixtures::brewhouse(m, front, self.level);
                    } else if room.kind == Industry {
                        fixtures::metalwork(m, front, self.level, staff);
                    }
                }
                match (room.kind, venue, self.level) {
                    (Commerce, "Brewery", _) => {
                        for j in -1..=1 {
                            barrel(m, p + V::Z * j as f32 * 0.29, OAK);
                        }
                    }
                    (Industry, _, 0) => {
                        anvil(m, p);
                        hammer(m, p + V::Y * 0.346, ROCK);
                    }
                    (Industry, _, _) => Tools.draw(m, p, cloth, staff, seed),
                    _ => Stacks.draw(m, p, cloth, staff, seed),
                }
            }
        }
        if room.kind == Commerce
            && self.level == 1
            && matches!(venue, "Restaurant" | "Banquet hall" | "Tea house" | "Inn")
        {
            for p in [left, right] {
                social::taproom::pair(m, p, cloth);
            }
            return;
        }
        let items = match (room.kind, self.level, venue) {
            (Clinic, 0, _) => [Exam, Herbs],
            (Clinic, _, _) => [
                Bed,
                if city.clinic_wing(id) == Some(services::Wing::Ward) {
                    Bed
                } else {
                    Exam
                },
            ],
            (Industry, 0, _) => [Anvil, Tools],
            (Industry, 1, _) => [Press, Samples],
            (Industry, _, _) => [Chart, Ledger],
            (Commerce, 0, "Bakery") => [Hearth, Rations],
            (Commerce, 0, "Brewery") => [Grain, Bowl],
            (Commerce, 0, "Inn") => [Wardrobe, Ledger],
            (Commerce, 0, "Restaurant" | "Banquet hall") => [Hearth, Places],
            (Commerce, 0, "Tea house") => [Water, Places],
            (Commerce, 0, _) => [Samples, Scale],
            (Commerce, 1, "Bakery") => [Grain, Tools],
            (Commerce, 1, "Brewery") => [Grain, Grain],
            (Commerce, 1, _) => [Strongbox, Samples],
            (Commerce, 2, "Inn") => [Bed, Wardrobe],
            (Commerce, 2, _) => [Ledger, Chart],
            _ => [Stacks, Desk],
        };
        for (i, (item, p)) in items.into_iter().zip([left, right]).enumerate() {
            let p = if item == Bed {
                V::new(p.x, 0., 0.208)
            } else {
                p
            };
            item.draw(m, p, cloth, staff, seed + i as u32);
        }
    }
}

// Keep reception at street level, with private work or equipment upstairs.
// The two wings have complementary programs on each floor.
fn program(kind: Kind, wing: usize, level: usize) -> [Station; 4] {
    use Kind::*;
    if level == 0 {
        return civic::wings(kind)[wing];
    }
    let rooms = match (kind, level) {
        (Hospital, 1) => [[Exam, Herbs, Water, Desk], [Bed, Bed, Exam, Herbs]],
        (Hospital, _) => [[Bed, Bed, Water, Wardrobe], [Bed, Bed, Desk, Herbs]],
        (TownHall, 1) => [[Lectern, Chart, Pew, Pew], [Ledger, Desk, Stacks, Chart]],
        (TownHall, _) => [
            [Stacks, Stacks, Ledger, Strongbox],
            [Chart, Ledger, Desk, Arms],
        ],
        (Library, _) | (Archive, 1) => {
            [[Stacks, Chart, Desk, Ledger], [Stacks, Stacks, Desk, Desk]]
        }
        (Archive, 2) => [
            [Memorial, Chart, Ledger, Stacks],
            [Stacks, Ledger, Strongbox, Desk],
        ],
        (Archive, _) => [
            [Stacks, Strongbox, Stacks, Strongbox],
            [Lectern, Samples, Chart, Stacks],
        ],
        (University, 1) | (Academy, 1) => [
            [Chart, Lectern, Desk, Desk],
            [Samples, Stacks, Ledger, Desk],
        ],
        (University, 2) | (Engineering, 1) => [
            [Tools, Chart, Press, Samples],
            [Anvil, Samples, Tools, Ledger],
        ],
        (University, _) => [
            [Stacks, Stacks, Chart, Desk],
            [Lectern, Ledger, Stacks, Desk],
        ],
        (Academy, 2) | (Runes, 1) => [
            [Rune, Crystal, Samples, Chart],
            [Crystal, Tools, Rune, Stacks],
        ],
        (Academy, _) | (Runes, _) => [
            [Lectern, Chart, Crystal, Stacks],
            [Crystal, Crystal, Chart, Ledger],
        ],
        (Guild, 1) | (Masons, 1) | (Engineering, _) => {
            [[Chart, Samples, Tools, Desk], [Anvil, Tools, Press, Water]]
        }
        (Forge, _) | (GreatForge, 1) => {
            [[Tools, Press, Samples, Ledger], [Anvil, Water, Tools, Arms]]
        }
        (Bank, _) | (Vault, 1) | (Exchange, _) | (Mint, _) => [
            [Scale, Ledger, Samples, Desk],
            [Strongbox, Strongbox, Ledger, Scale],
        ],
        (Vault, _) => [
            [Arms, Strongbox, Ledger, Chart],
            [Strongbox, Arms, Strongbox, Strongbox],
        ],
        (Granary, _) => [[Grain, Scale, Grain, Ledger], [Grain, Grain, Grain, Grain]],
        (Kitchen, _) => [
            [Bowl, Places, Places, Places],
            [Water, Grain, Rations, Places],
        ],
        (Shelter, _) => [[Bed, Bed, Wardrobe, Water], [Bed, Bed, Bed, Bed]],
        (Temple, _) | (Cathedral, 1) | (Ancestors, 1) => [
            [Memorial, Candle, Pew, Pew],
            [Stacks, Ledger, Candle, Memorial],
        ],
        (Cathedral, 2) | (Ancestors, _) => [
            [Stacks, Ledger, Desk, Memorial],
            [Candle, Chart, Stacks, Desk],
        ],
        (Cathedral, _) => [
            [Candle, Lectern, Pew, Pew],
            [Candle, Candle, Memorial, Candle],
        ],
        (Watch, 1) | (Fire, _) => [[Chart, Tools, Arms, Ledger], [Bed, Bed, Wardrobe, Water]],
        (Watch, _) => [[Chart, Arms, Chart, Desk], [Arms, Chart, Tools, Arms]],
        (Merchants, 1) => [
            [Scale, Samples, Ledger, Chart],
            [Strongbox, Chart, Stacks, Desk],
        ],
        (Guild, _) | (GreatForge, _) | (Merchants, _) | (Masons, _) => [
            [Ledger, Chart, Desk, Desk],
            [Stacks, Samples, Ledger, Strongbox],
        ],
        _ => unreachable!("open grounds have no upper floor"),
    };
    rooms[wing]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_aisle_passes_behind_ward_beds() {
        for r in [2., 3.] {
            let scale = V::new(r * 0.574, 1.28, r * 0.974);
            let f = Flight::new(scale, false);
            let (_, hi) = f.aperture();
            let rear = 0.01 * scale.z - 0.38;
            for i in [0, 1, 6, 7] {
                let z = f.points()[i].z;
                assert!(z + 0.12 < rear && z - 0.12 > hi.z);
            }
        }
    }

    #[test]
    fn civic_wings_change_purpose_and_leave_flights_open() {
        for kind in services::ALL.into_iter().chain(services::SIGNATURES) {
            for level in 1..civic_height(kind) {
                let pair = |n| [program(kind, 0, n), program(kind, 1, n)];
                assert_ne!(pair(level), pair(level - 1), "{kind:?} level {level}");
            }
        }
        for (scale, tap) in [
            (V::ONE, false),
            (V::new(1.722, 1.28, 2.922), false),
            (V::new(2.01, 1., 2.015), true),
        ] {
            let flight = Flight::new(scale, tap);
            let mut mesh = Mesh::default();
            flight.slab(&mut mesh, scale, RISE, true, WOOD);
            let point = (flight.start + flight.end) * 0.5;
            for t in mesh.0.as_chunks::<3>().0 {
                assert!([0, 2].into_iter().any(
                    |i| t.iter().all(|v| v[i] < point[i]) || t.iter().all(|v| v[i] > point[i])
                ));
            }
            let mut well = Mesh::default();
            flight.descending(&mut well);
            assert!(well.0.iter().any(|v| v[1] <= -RISE && v[3..] == INK));
            assert!(well.0.iter().any(|v| v[1].abs() < 0.001 && v[3..] == BRASS));
            assert!(well.0.iter().all(|v| v[1] >= -RISE - 0.035 && v[1] < 0.26));
            flight.draw(&mut mesh);
            assert!(mesh.0.iter().all(|v| v.iter().all(|x| x.is_finite())
                && v[0].abs() < scale.x * 0.74
                && v[2].abs() < scale.z * 0.63));
        }
    }
}
