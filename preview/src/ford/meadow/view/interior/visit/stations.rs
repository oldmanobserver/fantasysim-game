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
    level: usize,
}
impl Station {
    fn new(x: f32, z: f32, face: V) -> Self {
        Self {
            x,
            z,
            face,
            seat: false,
            level: 0,
        }
    }
    fn chair(x: f32, z: f32) -> Self {
        Self {
            x,
            z,
            face: -V::Z,
            seat: true,
            level: 0,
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
// Taproom places are physical units, independent of the shell's scale.
fn tap_guest(plan: venues::Taproom, venue: &str, slot: usize) -> Option<Station> {
    use social::taproom::*;
    if slot >= plan.capacity() {
        return None;
    }
    if slot == 2 {
        let z = if venue == "Pub" {
            -half(plan).z + 0.402
        } else {
            -half(plan).z + 0.304
        };
        return Some(Station::new(
            0.,
            z,
            if venue == "Pub" { -V::Z } else { V::Z },
        ));
    }
    let index = slot - usize::from(slot > 2);
    if index >= 2 * (plan.indoor_pairs() + plan.patio_pairs()) {
        let p = bar_stool(index - 2 * (plan.indoor_pairs() + plan.patio_pairs()));
        return Some(Station::chair(p.x, p.z));
    }
    // Seat the first party at the bar end and the second above the pub.
    // Preserve the patio pair count and all numbered reservations.
    let i = index / 2;
    let side = if index.is_multiple_of(2) { 1. } else { -1. };
    let p = table_at(plan, i) + V::Z * side * 0.275;
    Some(Station {
        x: p.x,
        z: p.z,
        face: -V::Z * side,
        seat: true,
        level: 0,
    })
}

fn barkeeper(plan: venues::Taproom, slot: usize) -> Option<Station> {
    let p = match slot {
        0 => V::new(0.44, 0., -0.252),
        1 if plan.wide => V::new(1.053, 0., -0.252),
        1 if plan.deep => V::new(0.44, 0., -0.859),
        2 if plan.deep && plan.wide => V::new(0.44, 0., -0.859),
        3 if plan.deep && plan.wide => V::new(1.053, 0., -0.859),
        _ => return None,
    };
    Some(Station::new(
        p.x,
        p.z,
        if p.z < -0.5 { -V::Z } else { V::Z },
    ))
}
fn dining(venue: &str, slot: usize) -> Option<Station> {
    match (venue, slot) {
        ("Restaurant" | "Tea house" | "Banquet hall", 0) => Some(Station::chair(-0.445, 0.408)),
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
        if self.room.kind != Commerce || !g.floor_mode(self.site).visible(0) {
            return;
        }
        if let Some(plan) = g.city.taproom(self.site) {
            // The third actual guest leads the entertainment. The dart
            // leaves the hand near the peak of the throwing gesture.
            if g.city.venue_kind(self.site) == "Pub" {
                if let Some((&id, (line, _))) = self.places.iter().find(|(_, (p, _))| p.x == 0.) {
                    let t = g.time() + noise(id as u32);
                    let phase = (t * 2.13 - 1.32).rem_euclid(std::f32::consts::TAU);
                    let mut feet = V::ZERO;
                    if phase < 4.86
                        && route::progress(
                            g,
                            id,
                            &mut feet,
                            self.places.range(..id).map(|(&other, _)| other),
                        ) >= 1.
                    {
                        let u = (phase / 0.46).min(1.);
                        let turn = (t * 2.13 - 1.32 - phase).round() as i32;
                        let from = self.center + self.front * (line.z - 0.131) + V::Y * 0.376;
                        let to = self.center - self.front * (social::taproom::half(plan).z - 0.151)
                            + V::Y * (0.38 + 0.078 * noise(turn as u32))
                            + self.side * (noise(turn.wrapping_add(4) as u32) - 0.5) * 0.143;
                        let tip = from.lerp(to, u) + V::Y * (0.149 * u * (1. - u));
                        crate::actors::rod(m, tip, tip + self.front * 0.078, 0.004, 0.007, BRASS);
                        crate::actors::rod(
                            m,
                            tip + self.front * 0.057,
                            tip + self.front * 0.084,
                            0.007,
                            0.021,
                            BRICK,
                        );
                    }
                }
            }
            // A traveler uses the grocery point, never an occupied chair.
            if self
                .places
                .values()
                .any(|(p, _)| !p.seat && p.x > 0. && p.z > 0.)
            {
                return;
            }
            if let Some((profile, _)) = g.city.regional_call(self.site) {
                let at = self.center + self.front * 0.261 + self.side * 0.382;
                figures::guest(m, at, -self.front, profile, g.time());
            }
            return;
        }
        if self.places.values().any(|(p, _)| p.x > 0. && p.z > 0.) {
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
        // Keep staff within reach of the counter even in expanded workrooms.
        let reach = (0.445 - 0.366 / room.scale.x).max(0.119);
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
        let plan = g.city.taproom(site);
        let extended = room.kind == School && g.city.classrooms(site);
        let levels = workplace::storeys(g, site);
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
                let mut desk = pupil(pupils, extended);
                if let Some(s) = desk.as_mut().filter(|_| levels > 1) {
                    s.level = pupils / 4;
                    s.z = 0.22 + 0.164 / room.scale.z;
                }
                pupils += 1;
                desk
            } else if (watched.is_none() && r.leisure)
                || matches!(
                    action,
                    "Shopping" | "Dining out" | "Sharing tea" | "Socializing" | "Dancing"
                )
                || watched.is_some_and(|v| v.checkout)
            {
                if !(arriving || plan.is_some() && r.leisure) {
                    continue;
                }
                let chair = if let Some(plan) = plan {
                    if r.leisure || action == "Socializing" {
                        tap_guest(plan, venue, diners).map(|mut s| {
                            if levels > 1 && s.seat && s.x < 0. && s.z < 0. {
                                s.level = 1;
                                s.x = -0.429 * room.scale.x;
                                s.z = 0.166 * room.scale.z - s.face.z * 0.275;
                            }
                            s
                        })
                    } else {
                        None
                    }
                } else if levels > 1
                    && r.leisure
                    && matches!(venue, "Inn" | "Restaurant" | "Tea house" | "Banquet hall")
                    && diners < g.city.dining_seats(site) as usize
                {
                    let face = if diners.is_multiple_of(2) {
                        -V::Z
                    } else {
                        V::Z
                    };
                    Some(Station {
                        x: if diners < 2 { -0.445 } else { 0.445 },
                        z: 0.248 - face.z * 0.275 / room.scale.z,
                        face,
                        seat: true,
                        level: 1,
                    })
                } else {
                    (room.kind == Commerce
                        && matches!(action, "Dining out" | "Sharing tea" | "Socializing"))
                    .then(|| dining(venue, diners))
                    .flatten()
                };
                if chair.is_some() {
                    diners += 1;
                    chair
                } else if !counter {
                    counter = true;
                    Some(if plan.is_some() {
                        Station::new(0.382, 0.261, -V::Z)
                    } else {
                        Station::new(if levels > 1 { reach } else { 0.12 }, 0.232, V::X)
                    })
                } else {
                    None
                }
            } else {
                // Reserve staff stations while the rest of the shift is on
                // its way so an earlier ID arriving late cannot move a baker.
                if !arriving && r.job != Some(site) {
                    continue;
                }
                let place = if levels > 1 && plan.is_none() {
                    let level = staff % levels;
                    let row = staff / levels;
                    let side = if row.is_multiple_of(2) { -1. } else { 1. };
                    (row < 4).then_some(Station {
                        x: side
                            * if matches!(room.kind, Commerce | Industry) && row < 2 {
                                reach
                            } else {
                                0.119
                            },
                        // Reserve the forward right corner for checkout.
                        z: if level == 0 && room.kind == Commerce && side > 0. {
                            if row == 1 {
                                -0.062
                            } else {
                                0.49
                            }
                        } else if row < 2 {
                            0.248
                        } else {
                            -0.067
                        },
                        face: V::X * side,
                        seat: false,
                        level,
                    })
                } else {
                    plan.map_or_else(|| worker(room.kind, staff), |t| barkeeper(t, staff))
                };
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
        let plan = g.city.taproom(self.site);
        let local = |x: f32, z: f32| {
            if plan.is_some() {
                return self.center + side * x + front * z;
            }
            self.center + self.room.scale.x * x * side + self.room.scale.z * z * front
        };
        let visit = g.visit.filter(|v| v.person == id);
        let u = route::progress(
            g,
            id,
            feet,
            self.places.range(..id).map(|(&other, _)| other),
        );
        let lift = V::Y * (station.level as f32 * workplace::RISE);
        let target = local(station.x, station.z) + lift;
        let access = if plan.is_some() && station.seat {
            let near = station.x - station.x.signum() * 0.127;
            local(near, station.z) + lift
        } else if station.seat {
            // Approach the aisle edge of the chair before turning to face
            // the desk. Stop short of the tabletop and its front legs.
            local(station.x - station.x.signum() * 0.105, station.z - 0.053) + lift
        } else {
            target
        };
        let threshold = plan.map_or(0.61, |t| {
            let depth = social::taproom::half(t).z;
            if station.z > depth {
                depth + 1.018
            } else {
                depth
            }
        });
        let aisle = route::Aisle {
            door: local(0., threshold),
            front,
            access,
            target,
            face: station.face.x * side + station.face.z * front,
        };
        let leaving = visit.is_some_and(|v| v.leaving);
        let sit = if station.level > 0 {
            StairWalk {
                center: self.center,
                side,
                scale: self.room.scale,
                tap: plan.is_some(),
                level: station.level,
            }
            .walk(aisle, feet, dir, u, leaving)
        } else {
            aisle.walk(feet, dir, u, 0.54, leaving)
        };
        let mut p = gesture(
            self.room.kind,
            action,
            g.time() + noise(id as u32),
            u < 1. && sit == 0.,
            0.,
        );
        if plan.is_some() && u >= 1. {
            let t = g.time() + noise(id as u32);
            if station.x == 0. {
                p.prop = None;
                let beat = (t * 2.13).sin();
                p.reach = Some(
                    if self.room.kind == Commerce && g.city.venue_kind(self.site) == "Pub" {
                        V::new(0.322 + 0.253 * beat, 1.345 - 0.165 * beat, 0.074)
                    } else {
                        V::new(0.29, 1.264 + 0.26 * beat, 0.332 + 0.087 * beat)
                    },
                );
            } else if station.seat && (t * 0.77).sin() > 0.38 {
                p = gesture(Commerce, "Dining out", t, false, 0.);
            } else if station.z < 0. && !station.seat {
                p.reach = Some(V::new(0.478 + 0.173 * (t * 2.7).sin(), 0.941, 0.142));
            }
        }
        p.sit = sit;
        p.seat_top = if workplace::storeys(g, self.site) > 1 {
            0.162
        } else {
            0.162 * self.room.scale.y
        };
        Some(p)
    }
}

// Progress includes the real street approach. Each flight begins and
// ends on the cross aisle so the next flight can rise in the same direction.
pub(super) struct StairWalk {
    pub center: V,
    pub side: V,
    pub scale: V,
    pub tap: bool,
    pub level: usize,
}

impl StairWalk {
    pub(super) fn walk(
        &self,
        mut aisle: route::Aisle,
        feet: &mut V,
        dir: &mut V,
        u: f32,
        leaving: bool,
    ) -> f32 {
        let front = aisle.front;
        let sign = if leaving { -1. } else { 1. };
        if u < 0.28 {
            approach_step(feet, aisle.door, front, u / 0.28);
            *dir = -front * sign;
            return 0.;
        }
        let flight = workplace::levels::Flight::new(self.scale, self.tap);
        let world = |p: V| self.center + self.side * p.x + front * p.z + V::Y * p.y;
        let points = flight.points();
        let span = points.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
        let approach = aisle.door.distance(world(points[0]));
        let ascent = approach + span * self.level as f32;
        let final_start = world(flight.landing) + V::Y * (self.level as f32 * workplace::RISE);
        if u < 0.83 {
            let mut distance = ascent * (u - 0.28) / 0.55;
            let mut from = aisle.door;
            for floor in 0..self.level {
                let offset = V::Y * (floor as f32 * workplace::RISE);
                for p in points {
                    let to = world(p) + offset;
                    let delta = to - from;
                    let length = delta.length();
                    if length > 0.0001 && distance <= length {
                        *feet = from.lerp(to, distance / length);
                        *dir = V::new(delta.x, 0., delta.z).normalize_or_zero() * sign;
                        return 0.;
                    }
                    distance -= length;
                    from = to;
                }
            }
            *feet = final_start;
            *dir = front * sign;
            return 0.;
        }
        aisle.door = final_start;
        aisle.front = -front;
        aisle.walk(feet, dir, ((u - 0.83) / 0.17).clamp(0., 1.), 0., leaving)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stairs_are_continuous_and_reversible_through_four_storeys() {
        for (tap, level, scale) in [
            (false, 1, V::ONE),
            (false, 3, V::new(1.722, 1.28, 2.922)),
            (true, 1, V::new(2.01, 1., 2.015)),
        ] {
            let stair = StairWalk {
                center: V::ZERO,
                side: V::X,
                scale,
                tap,
                level,
            };
            let target = V::new(-0.347, workplace::RISE * level as f32, 0.319);
            let start = V::Z * 2.481;
            let mut last = start;
            let mut climbed = 0;
            for i in 0..=480 {
                let step = |leaving| {
                    let mut feet = start;
                    let mut dir = V::ZERO;
                    let aisle = route::Aisle {
                        door: V::Z * (0.61 * scale.z),
                        front: V::Z,
                        access: target + V::X * 0.11,
                        target,
                        face: -V::Z,
                    };
                    let seat = stair.walk(aisle, &mut feet, &mut dir, i as f32 / 480., leaving);
                    assert!(dir.is_finite() && feet.is_finite());
                    (feet, seat)
                };
                let (feet, sit) = step(false);
                assert_eq!((feet, sit), step(true));
                assert!(
                    feet.distance(last) < 0.095 && feet.y + 0.0001 >= last.y,
                    "{i}: {last:?} -> {feet:?}"
                );
                if feet.y > last.y + 0.001 {
                    climbed += 1;
                }
                if i == 480 {
                    assert!(feet.distance(target) < 0.001 && sit > 0.999);
                }
                last = feet;
            }
            assert!(climbed > 20);
        }
    }

    #[test]
    fn taproom_capacity_has_a_unique_place_and_a_clear_checkout() {
        for venue in ["Pub", "Tavern"] {
            for wide in [false, true] {
                for deep in [false, true] {
                    let plan = venues::Taproom { wide, deep };
                    let mut used = vec![V::new(0.382, 0., 0.261)];
                    for i in 0..4 {
                        if let Some(s) = barkeeper(plan, i) {
                            used.push(V::new(s.x, 0., s.z));
                        }
                    }
                    for i in 0..plan.capacity() {
                        let s = tap_guest(plan, venue, i).unwrap();
                        let p = V::new(s.x, 0., s.z);
                        assert!(used.iter().all(|q| q.distance(p) > 0.23), "{plan:?} {p:?}");
                        assert_eq!(s.seat, i != 2);
                        if i == 2 {
                            assert_eq!(s.face, if venue == "Pub" { -V::Z } else { V::Z });
                        }
                        used.push(p);
                    }
                    assert!(tap_guest(plan, venue, plan.capacity()).is_none());
                }
            }
        }
    }

    #[test]
    fn meal_places_match_the_actual_dining_chairs() {
        for (venue, count) in [
            ("Tea house", 2),
            ("Restaurant", 1),
            ("Tavern", 0),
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
