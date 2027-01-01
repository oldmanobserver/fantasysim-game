//! Physical places on a revealed school or workplace floor. The attendance
//! roster stays in the city. Extra workers or visitors remain in the street
//! when every workstation is occupied instead of stacking on one point.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
struct Station {
    x: f32,
    z: f32,
    face: V,
    seat: bool,
}
impl Station {
    fn new(x: f32, z: f32, face: V) -> Self {
        Self {
            x,
            z,
            face,
            seat: false,
        }
    }
    fn chair(x: f32, z: f32) -> Self {
        Self {
            x,
            z,
            face: -V::Z,
            seat: true,
        }
    }
}

fn pupil(slot: usize, extended: bool) -> Option<Station> {
    let cols: &[f32] = if extended {
        &[-0.547, 0.547, -0.343, 0.343]
    } else {
        &[-0.445, 0.445]
    };
    let row = *[-0.272, 0.272].get(slot / cols.len())?;
    Some(Station::chair(
        cols[slot % cols.len()],
        row + if extended { 0.136 } else { 0.134 },
    ))
}
// Mirrors the dining tables in workplace/trade.rs. The inn and pub
// have no dining chair on this floor. Never sit at their chest or target.
fn dining(venue: &str, slot: usize) -> Option<Station> {
    match (venue, slot) {
        ("Restaurant" | "Tea house" | "Tavern" | "Banquet hall", 0) => {
            Some(Station::chair(-0.445, 0.408))
        }
        ("Tea house" | "Banquet hall", 1) => Some(Station::chair(0.445, -0.136)),
        _ => None,
    }
}

fn worker(kind: Use, slot: usize) -> Option<Station> {
    match kind {
        School => [
            Station::new(0., -0.257, V::Z),
            Station::new(0., 0.07, -V::Z),
        ]
        .get(slot)
        .copied(),
        Clinic => [Station::new(0., 0.12, -V::X), Station::new(0., -0.18, V::X)]
            .get(slot)
            .copied(),
        Commerce | Industry | Farms => [
            Station::new(-0.12, -0.235, -V::X),
            Station::new(0.12, -0.235, V::X),
            Station::new(-0.12, 0.232, -V::X),
            Station::new(0., 0., V::X),
        ]
        .get(slot)
        .copied(),
        _ => None,
    }
}

pub(in crate::ford::meadow::view) struct Stations {
    site: Id,
    places: BTreeMap<u64, (Station, &'static str)>,
    room: Room,
    center: V,
    front: V,
    side: V,
}

impl Stations {
    pub(in crate::ford::meadow::view) fn regional_guest(&self, g: &Meadow, m: &mut Mesh) {
        if self.room.kind != Commerce || self.places.values().any(|(p, _)| p.x > 0. && p.z > 0.) {
            return;
        }
        let Some((profile, _)) = g.city.regional_call(self.site) else {
            return;
        };
        let at = self.center + self.front * (0.232 * self.room.scale.z) + self.side * 0.09;
        figures::guest(m, at, self.side, profile, g.time());
    }
    pub(in crate::ford::meadow::view) fn new(g: &Meadow, layer: Id) -> Option<Self> {
        let (site, _) = interior_key(g)?;
        if floor(site) != layer || g.city.world.lots.get(&site)?.kind == Homes {
            return None;
        }
        let (room, center, front, side) = layout(g, site)?;
        if room.kind == Commerce && g.visit.is_none() && courts(g).contains(&site) {
            return None;
        }
        let door = g.city.door(site)?;
        let mut places = BTreeMap::new();
        let mut pupils = 0;
        let mut staff = 0;
        let mut counter = false;
        let mut diners = 0;
        let venue = g.city.venue_kind(site);
        let extended = room.kind == School && g.city.classrooms(site);
        for (&id, r) in &g.city.world.economy.residents {
            let watched = g.visit.filter(|v| v.person == id && v.site == site);
            if watched.is_none()
                && (r.target != Some(site)
                    || r.blocked
                    || g.city.evacuating(id)
                    || g.city.is_guard(id))
            {
                continue;
            }
            let action = watched.map_or_else(|| g.city.daily_action(id), |v| v.action);
            let arriving = watched.is_some() || r.at == door && r.next == door;
            // Reserve the same desk on the walk to school and through class.
            let station = if room.kind == School && matches!(action, "Studying" | "To school") {
                let desk = pupil(pupils, extended);
                pupils += 1;
                desk
            } else if (watched.is_none() && r.leisure)
                || matches!(
                    action,
                    "Shopping" | "Dining out" | "Sharing tea" | "Socializing" | "Dancing"
                )
                || watched.is_some_and(|v| v.checkout)
            {
                if !arriving {
                    continue;
                }
                let chair = (room.kind == Commerce
                    && matches!(action, "Dining out" | "Sharing tea" | "Socializing"))
                .then(|| dining(venue, diners))
                .flatten();
                if chair.is_some() {
                    diners += 1;
                    chair
                } else if !counter {
                    counter = true;
                    Some(Station::new(0.12, 0.232, V::X))
                } else {
                    None
                }
            } else {
                // Reserve staff stations while the rest of the shift is on
                // its way so an earlier ID arriving late cannot move a baker.
                if !arriving && r.job != Some(site) {
                    continue;
                }
                let place = worker(room.kind, staff);
                staff += 1;
                place
            };
            if let Some(spot) = station.filter(|_| arriving) {
                places.insert(id, (spot, action));
            }
        }
        Some(Self {
            site,
            places,
            room,
            center,
            front,
            side,
        })
    }
    pub(in crate::ford::meadow::view) fn contains(&self, id: u64) -> bool {
        self.places.contains_key(&id)
    }
    pub(in crate::ford::meadow::view) fn pose(
        &self,
        g: &Meadow,
        id: u64,
        feet: &mut V,
        dir: &mut V,
    ) -> Option<Pose> {
        let &(station, action) = self.places.get(&id)?;
        let front = self.front;
        let side = self.side;
        let local = |x: f32, z: f32| {
            self.center + self.room.scale.x * x * side + self.room.scale.z * z * front
        };
        let visit = g.visit.filter(|v| v.person == id);
        let u = route::progress(
            g,
            id,
            feet,
            self.places.range(..id).map(|(&other, _)| other),
        );
        let target = local(station.x, station.z);
        let access = if station.seat {
            // Approach the aisle edge of the chair before turning to face
            // the desk. Stop short of the tabletop and its front legs.
            local(station.x - station.x.signum() * 0.105, station.z - 0.053)
        } else {
            target
        };
        let sit = route::Aisle {
            door: local(0., 0.61),
            front,
            access,
            target,
            face: station.face.x * side + station.face.z * front,
        }
        .walk(feet, dir, u, 0.54, visit.is_some_and(|v| v.leaving));
        let mut p = gesture(
            self.room.kind,
            action,
            g.time() + noise(id as u32),
            u < 1. && sit == 0.,
            0.,
        );
        p.sit = sit;
        p.seat_top = 0.162 * self.room.scale.y;
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meal_places_match_the_actual_dining_chairs() {
        for (venue, count) in [
            ("Tea house", 2),
            ("Restaurant", 1),
            ("Tavern", 1),
            ("Inn", 0),
            ("Pub", 0),
        ] {
            let mut seats = Vec::new();
            for slot in 0..count {
                let station = dining(venue, slot).unwrap();
                assert!(station.seat && station.face == -V::Z);
                assert!(station.x.abs() > 0.3 && station.z.abs() < 0.5);
                assert!(!seats.contains(&(station.x, station.z)));
                seats.push((station.x, station.z));
            }
            assert!(dining(venue, count).is_none());
        }
    }

    #[test]
    fn pupils_walk_from_the_street_then_sit_and_retrace_the_aisle() -> Result<(), String> {
        let mut g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
        let (&id, r) = g
            .city
            .world
            .economy
            .residents
            .iter()
            .find(|(&id, _)| g.city.activity(id) == "Studying")
            .unwrap();
        let site = r.target.unwrap();
        let before = g.city.encode()?;
        g.paused = true;
        g.start_observing(id);
        g.update_visit(id, 0.);
        let room = Stations::new(&g, floor(site)).unwrap();
        let origin = room.center + room.front * 2. + room.side * 0.7;
        let mut previous = origin;
        for i in 0..=160 {
            let mut sample = |leaving| {
                let v = g.visit.as_mut().unwrap();
                v.progress = i as f32 / 160.;
                v.leaving = leaving;
                let (mut feet, mut facing) = (origin, V::ZERO);
                let pose = room.pose(&g, id, &mut feet, &mut facing).unwrap();
                assert!((facing.length() - 1.).abs() < 0.001);
                if pose.sit > 0. {
                    assert!(facing.dot(-room.front) > 0.999);
                    assert!(!pose.moving);
                }
                (feet, pose.sit)
            };
            let (at, sit) = sample(false);
            assert_eq!(sample(true), (at, sit));
            assert!(at.distance(previous) < 0.065, "{i}: {at:?} {previous:?}");
            let depth = (at - room.center).dot(room.front) / room.room.scale.z;
            if (depth - 0.61).abs() < 0.02 {
                assert!((at - room.center).dot(room.side).abs() < 0.001);
            }
            if i == 160 {
                assert_eq!(sit, 1.);
            }
            previous = at;
        }
        assert_eq!(before, g.city.encode()?);
        Ok(())
    }

    #[test]
    fn incoming_colleagues_use_their_last_road_edge_without_moving_settled_people(
    ) -> Result<(), String> {
        let mut g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
        let before = g.city.encode()?;
        let mut arrivals = Vec::new();
        for (&id, r) in &g.city.world.economy.residents {
            if r.at == r.next
                && r.at + 1 < PLANE
                && g.city
                    .world
                    .lots
                    .get(&(r.at + 1))
                    .is_some_and(|l| l.kind.road())
            {
                arrivals.push(id);
                g.approach.insert(id, (r.at + 1, r.at));
                if arrivals.len() == 2 {
                    break;
                }
            }
        }
        assert_eq!(arrivals.len(), 2);
        let mut feet = V::ZERO;
        g.clock = 0.4;
        let first = route::progress(&g, arrivals[0], &mut feet, std::iter::empty());
        let second = route::progress(&g, arrivals[1], &mut feet, std::iter::once(arrivals[0]));
        assert!(0. < second && second < first && first < 1.);
        assert!(feet.is_finite() && feet != V::ZERO);
        g.approach.clear();
        assert_eq!(
            route::progress(&g, arrivals[1], &mut feet, std::iter::empty()),
            1.
        );
        assert_eq!(before, g.city.encode()?);
        Ok(())
    }
    #[test]
    fn school_and_workstation_limits_keep_separate_places() {
        for (extended, count) in [(false, 4), (true, 8)] {
            let mut occupied = Vec::new();
            for desk in 0..count {
                let spot = pupil(desk, extended).unwrap();
                assert!(spot.x.abs() > 0.3 && spot.z.abs() < 0.5 && spot.face == -V::Z);
                assert!(!occupied.contains(&(spot.x, spot.z)));
                occupied.push((spot.x, spot.z));
            }
            assert!(pupil(count, extended).is_none());
        }
        for kind in [Industry, Commerce, Farms] {
            let mut occupied = vec![(0.12f32, 0.232f32)];
            for i in 0..4 {
                let slot = worker(kind, i).unwrap();
                assert!(occupied
                    .iter()
                    .all(|&(x, z)| (x - slot.x).hypot(z - slot.z) > 0.23));
                occupied.push((slot.x, slot.z));
            }
            assert!(worker(kind, 4).is_none());
        }
    }
    #[test]
    fn living_street_pupils_share_a_classroom_and_keep_their_seats() -> Result<(), String> {
        let mut g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
        let (&child, r) = g
            .city
            .world
            .economy
            .residents
            .iter()
            .find(|(&id, _)| g.city.activity(id) == "Studying")
            .unwrap();
        let school = r.target.unwrap();
        let before = g.city.encode()?;
        g.paused = true;
        g.start_observing(child);
        g.update_visit(child, 0.);
        let room = Stations::new(&g, floor(school)).unwrap();
        let mut feet = V::ZERO;
        let mut dir = V::ZERO;
        let seated = room.pose(&g, child, &mut feet, &mut dir).unwrap();
        assert_eq!(seated.sit, 1.);
        assert!(dir.dot(-room.front) > 0.99);
        let present = g
            .city
            .world
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| {
                (r.target == Some(school) && g.city.activity(id) == "Studying").then_some(id)
            });
        for id in present {
            assert!(room.contains(id));
        }
        world_people(&mut g);
        assert_eq!(
            g.observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == child)
                .count(),
            1
        );
        assert_eq!(before, g.city.encode()?);
        Ok(())
    }
    #[test]
    fn sleep_preserves_height_and_stools_support_different_statures() {
        for (dwarf, height) in [(false, 0.298), (true, 0.264), (false, 0.16), (true, 0.18)] {
            let lying = Pose {
                sleep: 1.,
                ..Pose::default()
            };
            let (x, y) = lying.position(0., height * 1.84, height, dwarf);
            assert!((x + height * 1.84).abs() < 0.001);
            assert!((y - height * 0.16).abs() < 0.001);
            let seated = Pose {
                seat_top: 0.162,
                sit: 1.,
                ..Pose::default()
            };
            let (_, feet) = seated.position(0., 0., height, dwarf);
            let hip = height * if dwarf { 0.61 } else { 0.914 };
            let (_, hips) = seated.position(0., hip, height, dwarf);
            assert!(feet >= 0. && feet < seated.seat_top);
            assert!((hips - height * 0.09 - seated.seat_top).abs() < 0.001);
        }
    }
}
