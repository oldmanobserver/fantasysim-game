//! Multi-storey workshops. Mesh and walking code share the flight endpoints.
//! Horizontal positions use room coordinates, rise is always in world units.
use super::*;
mod fixtures;
use civic::Furnish;
pub(in crate::ford::meadow::view) use venues::places::civic_height;
use venues::places::{program, Station::*};

pub(in crate::ford::meadow) const RISE: f32 = 1.2;

pub(in crate::ford::meadow) fn storeys(g: &Meadow, id: Id) -> usize {
    g.city.workplace_storeys(id)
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
    // Two handrails still leave room for an adult Orc to pass.
    const WIDTH: f32 = 0.38;
    const INSET: f32 = 0.005;
    const RAIL: f32 = 0.014;
    pub(in crate::ford::meadow::view::interior) fn new(scale: V, tap: bool) -> Self {
        if tap {
            // Leave the entertainer and the pub's throwing line in place.
            let x = -scale.x * 0.41;
            return Self {
                start: V::new(x, 0., -0.135),
                end: V::new(x, 0., -0.953),
                cross: V::new(0., 0., 0.025),
                landing: V::new(0., 0., -1.084),
                width: Self::WIDTH,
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
            width: Self::WIDTH,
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
        let edge = across * (self.width * 0.5 - Self::INSET);
        for side in [-1., 1.] {
            let a = self.start + edge * side;
            let b = self.end + edge * side + V::Y * RISE;
            for j in 0..=4 {
                block(m, a.lerp(b, j as f32 / 4.), 0.024, 0.241, 0.024, OAK);
            }
            crate::actors::rod(
                m,
                a + V::Y * 0.238,
                b + V::Y * 0.238,
                Self::RAIL,
                Self::RAIL,
                BRASS,
            );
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
                    let at = floor(x, z);
                    item.draw(m, at, cloth, site.staff > 0, seed + index as u32);
                    if site.kind == Kind::Shelter && item == Bed && self.level == 1 {
                        // The upper left dorm has two beds, the right has four.
                        if (wing * 2 + index) < g.city.shelter_bunks(id) as usize {
                            bed(m, at + V::Y * 0.463, cloth);
                            for x in [-0.17, 0.17] {
                                for z in [-0.34, 0.34] {
                                    block(m, at + V::new(x, 0., z), 0.032, 0.59, 0.032, WOOD);
                                }
                            }
                            for y in [0.253, 0.37, 0.487] {
                                block(m, at + V::new(0., y, 0.34), 0.338, 0.021, 0.032, OAK);
                            }
                        }
                    }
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
            social::taproom::pair(m, left, cloth);
            if venue == "Inn" {
                bed(m, V::new(right.x, 0., 0.147), cloth);
            } else {
                social::taproom::pair(m, right, cloth);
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
            (Commerce, 2, "Inn") => [Bed, Bed],
            (Commerce, 2, _) => [Ledger, Chart],
            _ => [Stacks, Desk],
        };
        for (i, (item, p)) in items.into_iter().zip([left, right]).enumerate() {
            let p = if item == Bed {
                V::new(p.x, 0., 0.147)
            } else {
                p
            };
            item.draw(m, p, cloth, staff, seed + i as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportions_for_every_people() {
        let mut bed_mesh = Mesh::default();
        bed(&mut bed_mesh, V::ZERO, WOOD);
        let mattress = bed_mesh
            .0
            .iter()
            .filter(|p| p[3..] == LINEN)
            .fold(V::ZERO, |size, p| {
                size.max(V::new(p[0].abs(), 0., p[2].abs()) * 2.)
            });
        let mut front = Mesh::default();
        wall(&mut front, V::Z, V::ZERO, PLASTER);
        let jamb = front
            .0
            .iter()
            .filter(|p| p[1] == 0.)
            .map(|p| p[0].abs())
            .fold(f32::INFINITY, f32::min)
            * 2.;
        let lintel = front
            .0
            .iter()
            .filter(|p| p[1] > 0.)
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        let mut stool = Mesh::default();
        table(&mut stool, V::ZERO, 0.155, 0.15, 0.16);
        let seat = stool.0.iter().map(|v| v[1]).fold(0., f32::max);
        let metres =
            province::DISTRICT_METRES as f32 / f32::from(SIDE) / point(1).distance(point(0));
        for (i, name) in figures::CALIBRATION_NAMES.iter().enumerate() {
            let mut mesh = Mesh::default();
            for frame in 0..12 {
                figures::guest(&mut mesh, V::ZERO, V::Z, i, frame as f32 / 3.);
            }
            let height = mesh.0.iter().map(|p| p[1]).fold(0., f32::max);
            let breadth = mesh.0.iter().map(|p| p[0].abs() * 2.).fold(0., f32::max);
            eprintln!("{name} breadth {:.2} m, height {:.2} m, seat {:.2} m, rise to dining surface {:.2} m",breadth*metres,height*metres,seat*metres,(0.247-seat)*metres);
            assert!(
                height < mattress.z && breadth < mattress.x,
                "{name} mattress {mattress:?}"
            );
            assert!(
                height < gallery::Stairs::RISE - 0.101 && height < RISE - 0.094,
                "{name} ceiling"
            );
            assert!(
                breadth < jamb && height < lintel,
                "{name} door {jamb} {lintel}"
            );
            assert!(seat < height * 0.5);
            for (scale, tap) in [
                (V::ONE, false),
                (V::new(1.722, 1.28, 2.922), false),
                (V::new(2.01, 1., 2.015), true),
            ] {
                let flight = Flight::new(scale, tap);
                let clear = flight.width - 2. * (Flight::RAIL + Flight::INSET);
                assert!(clear >= breadth, "{name} between handrails {clear}");
                let (lo, hi) = flight.aperture();
                assert!(lo.z >= -0.627 * scale.z && hi.z <= 0.627 * scale.z);
                assert!(lo.x >= -0.737 * scale.x && hi.x <= 0.737 * scale.x);
            }
        }
    }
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
