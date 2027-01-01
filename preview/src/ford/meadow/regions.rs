//! Visit either neighbor without moving the editing grid or simulating extra time.
use super::*;
mod road;
use observer_sim::meadow::neighbors::Reach;
pub(super) use road::freight_pose;

#[derive(Default)]
pub(super) struct Visit {
    pub(super) return_to: Option<(Camera, f32)>,
    pub(super) tracking: bool,
    pub(super) freight: Option<bool>,
    dispatched: bool,
    pub(super) household: Option<(usize, u32)>,
    pub(super) member: usize,
    known: Option<[Reach; 2]>,
    detail: (i8, i32),
}
// Permanent addresses. Household members keep separate schedules on the street clock.
pub(super) fn doorstep(state: Reach, j: u32, k: u32) -> V {
    let [x, z] = state.village(j);
    let sign = if k.is_multiple_of(2) { 1. } else { -1. };
    let col = if k < 6 { k / 2 } else { (k - 6) / 2 };
    V::new(
        x + sign * (4. + col as f32 * 3.3),
        0.56,
        z + if k < 6 { -1.42 } else { 1.42 },
    )
}
#[cfg(test)]
pub(super) fn commute(g: &Meadow, state: Reach, j: u32, k: u32) -> (V, f32, &'static str) {
    member_route(g, state, j, k, 0)
}
pub(super) fn member_route(
    g: &Meadow,
    state: Reach,
    j: u32,
    k: u32,
    slot: usize,
) -> (V, f32, &'static str) {
    use observer_sim::meadow::neighbors::Job;
    let town = g.city.settlement(state.east);
    let family = town.families.get((j * 10 + k) as usize);
    let resident = family.and_then(|f| f.members.get(slot));
    let [x, z] = state.village(j);
    let home = doorstep(state, j, k) + V::X * ([0., -0.4, 0.4, -0.8, 0.8][slot]);
    let child = resident.is_some_and(|r| r.age(g.city.day()) < if state.east { 20 } else { 18 });
    let key = g
        .city
        .world
        .seed
        .wrapping_add(j * 73 + k * 17 + slot as u32 * 23);
    let now = ((g.city.world.ticks % 720) as f32 + 240. + g.clock).rem_euclid(720.);
    let start = 206. + (key % 54) as f32;
    let end = start + 238.;
    let shift = if now < start || now > end + 62. {
        return (home, 0., "At home");
    } else if now < end {
        (now - start) / 62.
    } else {
        1. - (now - end) / 62.
    };
    let street = V::new(
        home.x,
        0.56,
        z + if k.is_multiple_of(2) { 0.33 } else { -0.33 },
    );
    let (post, role) = if child {
        (x, "At play")
    } else if let Some(f) = family {
        match f.job {
            Job::Merchant if state.isolated => (x, "Guarding stores"),
            Job::Merchant => (x - 1.94, "Trading"),
            Job::Miller => (x + 10.42, "Milling grain"),
            Job::Smith if state.works && j == 0 && k == 0 => (x + 10.42, "Forging tools"),
            Job::Smith => (x - 13.4, "Forging tools"),
            Job::Grower => (x + 13.4, "Harvesting"),
        }
    } else if state.isolated {
        (x, "Guarding stores")
    } else if j == 0 && state.works && k.is_multiple_of(3) {
        (
            x + 10.42,
            if state.east {
                "Forging tools"
            } else {
                "Milling grain"
            },
        )
    } else if k % 3 == 1 {
        (x - 1.94, "Trading")
    } else {
        (
            x + if k.is_multiple_of(2) { 13.4 } else { -13.4 },
            if state.east {
                "Sorting ore"
            } else {
                "Harvesting"
            },
        )
    };
    // Use the central spine to reach a workshop in another ward.
    let ward = match family.map(|f| f.job) {
        Some(Job::Grower) if !child => j % town.farms.max(1),
        Some(Job::Smith) if !child => j % town.smithies.max(1),
        _ => j,
    };
    // Walk down the street first, then turn into the rows of the assigned field.
    let grower = !child && family.is_some_and(|f| f.job == Job::Grower);
    let place = (j * 50 + k * 5 + slot as u32) % 49;
    let row = (place * 3) % 7;
    let shift = if grower {
        let path = x + 12.2 + row as f32 * 0.5;
        if shift >= 0.82 {
            let t = if shift >= 1. {
                1.
            } else {
                (shift - 0.82) / 0.18
            };
            let dist = 1.35 + (place / 7) as f32 * 0.46 + (key % 13) as f32 * 0.012;
            let pos = V::new(path, 0.56 + 0.17 * t, state.village(ward)[1] + dist * t);
            if t >= 1. {
                return (pos, 0., role);
            }
            return (
                pos,
                if now < end { 1. } else { -1. },
                if now < end {
                    "Going to work"
                } else {
                    "Going home"
                },
            );
        }
        shift / 0.82
    } else {
        shift
    };
    // Spread the crews along the frontage instead of stacking everyone at the entrance.
    let place = (j * 50 + k * 5 + slot as u32) % 35;
    let stop = if grower {
        V::new(x + 12.2 + row as f32 * 0.5, 0.56, state.village(ward)[1])
    } else {
        V::new(
            post + (place % 7) as f32 * 0.38 - 1.14,
            0.56,
            state.village(ward)[1] + (place / 7) as f32 * 0.34 - 0.68,
        )
    };
    if ward != j && shift < 1. {
        let cross = V::new(x, street.y, street.z);
        let turn = V::new(x, street.y, stop.z);
        let (a, b, t) = if shift < 0.1 {
            (home, street, shift * 10.)
        } else if shift < 0.35 {
            (street, cross, (shift - 0.1) / 0.25)
        } else if shift < 0.75 {
            (cross, turn, (shift - 0.35) / 0.4)
        } else {
            (turn, stop, (shift - 0.75) * 4.)
        };
        let outward = now < end;
        return (
            a.lerp(b, t),
            if (a.x < b.x) == outward { 1. } else { -1. },
            if outward {
                "Going to work"
            } else {
                "Going home"
            },
        );
    }
    if shift >= 1. {
        return (stop, 0., role);
    }
    let p = if shift < 0.14 {
        home.lerp(street, shift / 0.14)
    } else {
        street.lerp(stop, (shift - 0.14) / 0.86)
    };
    let direction = if now < end { 1. } else { -1. };
    (
        p,
        direction * if post < street.x { -1. } else { 1. },
        if now < end {
            "Going to work"
        } else {
            "Going home"
        },
    )
}
pub(super) fn caravan(g: &Meadow) -> Option<V> {
    caravan_pose(g).map(|(p, _)| p)
}
pub(super) fn realm_cart(
    g: &Meadow,
    line: &observer_sim::meadow::connected::Line,
) -> Option<(V, V, f32, bool)> {
    let book = &g.realm.as_ref()?.book;
    let load = line.load.as_ref()?;
    let (path, t) = load.road(line.key, book.members[book.active].id)?;
    let moving = line.status == "In transit";
    let frac = if moving { g.clock.clamp(0., 0.999) } else { 0. };
    let along = (t + frac / 180.) * (path.len() - 1) as f32;
    let i = (along as usize).min(path.len() - 1);
    let a = path[i];
    let b = path.get(i + 1).copied().unwrap_or(a);
    let pos = view::travel(g, a, b, along.fract(), true);
    let dir = if a == b {
        V::X
    } else {
        view::travel(g, b, b, 0., true) - view::travel(g, a, a, 0., true)
    };
    Some((pos, dir, load.elapsed as f32 + frac, moving))
}
pub(super) fn caravan_pose(g: &Meadow) -> Option<(V, V)> {
    let train = &g.city.world.neighbors.circuit;
    train.origin?;
    let [x, z] = g.city.reaches()[1].capital();
    let held = g.city.circuit_held();
    let t = f32::from(train.position) + if held { 0. } else { g.clock };
    let outbound = t < 144.;
    let sign = if outbound { 1. } else { -1. };
    let path = &train.approach;
    let market = V::new(x, 0.57, z);
    let boundary = V::new(124., 0.57, z);
    if path.is_empty() {
        let travel = if outbound {
            t / 144.
        } else {
            (384. - t) / 240.
        };
        return Some((boundary.lerp(market, travel), V::X * sign));
    }
    let leg = if outbound { t } else { 384. - t };
    if leg < 64. {
        let along = leg * path.len() as f32 / 64.;
        let i = (along as usize).min(path.len() - 1);
        let a = path[i];
        let b = path.get(i + 1).copied();
        let start = view::travel(g, a, a, 0., true);
        let end = b.map_or(boundary, |id| view::travel(g, id, id, 0., true));
        let pos = if let Some(b) = b {
            view::travel(g, a, b, along.fract(), true)
        } else {
            start.lerp(end, along.fract())
        };
        return Some((pos, (end - start) * sign));
    }
    let fraction = (leg - 64.) / if outbound { 80. } else { 176. };
    Some((boundary.lerp(market, fraction), V::X * sign))
}
impl Meadow {
    pub(super) fn region_action(&mut self, i: u8) {
        if self.city.region_independent() {
            self.region_map_action(region_map::Op::Open);
            return;
        }
        if i == 7 {
            if let Some((side, k)) = self.region.household {
                if let Some(f) = self.city.settlement(side == 1).families.get(k as usize) {
                    self.region.member = (self.region.member + 1) % f.members.len();
                    self.track_region();
                    self.hud = true;
                }
            }
            return;
        }
        if i == 6 {
            self.region.member = 0;
            let side = usize::from(self.camera.target.x > 0.);
            let state = self.city.reaches()[side];
            let mut k = self
                .region
                .household
                .filter(|(s, _)| *s == side)
                .map_or(0, |(_, n)| n + 1);
            if k / 10 >= state.towns || k % 10 >= state.homes(k / 10) {
                k = 0;
            }
            self.release_focus();
            self.region.household = Some((side, k));
            self.zoom = 9.;
            self.track_region();
            self.hud = true;
            return;
        }
        if (4..=5).contains(&i) {
            self.message = self.city.partner_works(usize::from(i - 4)).into();
            self.hud = true;
            return;
        }
        if i == 3 {
            if let Some((cam, h)) = self.region.return_to.take() {
                self.release_focus();
                self.zoom = cam.radius;
                self.camera.yaw = cam.yaw;
                self.camera.pitch = cam.pitch;
                self.flight.destination = Some(cam.target);
                self.flight.goal = h;
                self.message.clear();
            }
            self.hud = true;
            return;
        }
        let target = if i == 11 {
            point(self.city.east_exit())
        } else if matches!(i, 8 | 9) {
            freight_pose(self, i == 9).0
        } else if i == 10 {
            V::new(observer_sim::meadow::river_reach(-130.).0, 2.3, -130.)
        } else if i == 2 {
            let Some(cart) = caravan(self) else {
                self.message = self.city.circuit_state().into();
                self.hud = true;
                return;
            };
            cart
        } else {
            let [x, z] = self.city.reaches()[usize::from(i)].capital();
            V::new(x, 0.7, z)
        };
        let h = self.elevation();
        self.region.return_to.get_or_insert((self.camera, h));
        self.release_focus();
        self.act(Button::Tool(Inspect));
        self.change_height(0);
        self.flight.destination = Some(target);
        self.region.tracking = i == 2;
        self.region.dispatched = self.city.world.neighbors.freight.moving();
        self.region.freight = matches!(i, 8 | 9).then_some(i == 9);
        if i == 11 {
            self.selected = Some(self.city.east_exit());
            self.mark = true;
        }
        self.zoom = if matches!(i, 8 | 9 | 11) {
            9.
        } else if i == 2 {
            10.
        } else {
            24.
        };
        self.camera.pitch = 0.73;
        self.message = match i {
            0 => "Haven   /   Foreign land. Open Neighbors for joint works.",
            1 => "Copperdeep   /   Foreign land. Open Neighbors for joint works.",
            8 | 9 => "North Road   /   Follow freight. Move to stop following.",
            11 => "East exit   /   Connect this square to the market gate with a surface road.",
            10 => "North Bridge   /   Follow the road west to Haven or east to Copperdeep.",
            _ => "Copper Road   /   Move to stop following.",
        }
        .into();
        self.hud = true;
    }
    pub(super) fn track_region(&mut self) {
        if let Some(key) = self.watching {
            let pose = self
                .realm
                .as_ref()
                .and_then(|w| w.book.lines.iter().find(|l| l.key == key))
                .and_then(|l| realm_cart(self, l));
            if self.pan || self.in_district || self.follow.is_some() || self.ride.is_some() {
                self.watching = None;
            } else if let Some((pos, ..)) = pose {
                self.camera.target = pos;
                self.actors = true;
                self.mark = true;
                return;
            } else {
                self.watching = None;
                self.message = "Road leg complete. Check World Atlas for delivery.".into();
                self.hud = true;
            }
        }
        if let Some((i, n)) = self.region.household {
            let state = self.city.reaches()[i];
            if self.pan
                || self.follow.is_some()
                || self.ride.is_some()
                || self.in_district
                || n / 10 >= state.towns
                || n % 10 >= state.homes(n / 10)
            {
                self.region.household = None;
            } else {
                let size = self
                    .city
                    .settlement(state.east)
                    .families
                    .get(n as usize)
                    .map_or(1, |f| f.members.len());
                if self.region.member >= size {
                    self.region.member = 0;
                }
                self.flight.destination = Some(
                    member_route(self, state, n / 10, n % 10, self.region.member).0 + V::Y * 0.72,
                );
            }
        }
        if let Some(tools) = self.region.freight {
            if self.pan || self.follow.is_some() || self.ride.is_some() || self.in_district {
                self.region.freight = None;
            } else {
                let active = self.city.world.neighbors.freight.moving();
                if self.region.dispatched && !active {
                    self.region.freight = None;
                    self.flight.destination = Some(road::road_pose(self, tools, 1.).0);
                    let lots = self.city.settlement(tools).exchange;
                    self.message = if tools {
                        format!("Delivered {lots} tools to Haven.")
                    } else {
                        format!("Delivered {} grain to Copperdeep.", 4 * lots)
                    };
                    self.hud = true;
                } else {
                    self.region.dispatched = active;
                    self.flight.destination = Some(freight_pose(self, tools).0 + V::Y * 0.4);
                }
            }
        }
        if self.region.tracking {
            if self.pan || self.follow.is_some() || self.ride.is_some() || self.in_district {
                self.region.tracking = false;
                return;
            }
            if let Some(p) = caravan(self) {
                self.flight.destination = Some(p);
            } else {
                self.region.tracking = false;
                self.message = "Caravan completed the circuit.".into();
                self.hud = true;
            }
        }
    }
    pub(super) fn region_refresh(&mut self) {
        if self.city.region_independent() {
            return;
        }
        let states = self.city.reaches();
        let x = self.camera.target.x;
        let detail = if x.abs() > 174. {
            (
                x.signum() as i8,
                (self.camera.target.z / 12.).round() as i32,
            )
        } else {
            (0, 0)
        };
        if self.region.known != Some(states) || self.region.detail != detail {
            self.region.detail = detail;
            self.region.known = Some(states);
            self.world = true;
            self.actors = true;
            self.hud = true;
        }
    }
}

#[test]
fn touring_foreign_land_preserves_the_city() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let city = g.city.world.clone();
    let start = g.camera.target;
    for i in [0, 1] {
        g.act(Button::Region(i));
        g.fly(1.);
        assert!(g.camera.target.x.abs() > 124.);
        g.act(Button::Region(3));
        g.fly(1.);
        assert!(g.camera.target.distance(start) < 0.02);
        assert!(g.city.world == city);
    }
}

#[test]
fn household_route_obeys_the_live_clock_and_border() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let mut s = g.city.reaches()[0];
    g.city.world.ticks = 500;
    assert_eq!(commute(&g, s, 0, 0).2, "At home");
    g.city.world.ticks = 160;
    s.works = true;
    assert_eq!(commute(&g, s, 0, 0).2, "Milling grain");
    s.isolated = true;
    assert_eq!(commute(&g, s, 0, 0).2, "Guarding stores");
    g.region_action(0);
    g.fly(1.);
    g.region_action(6);
    assert_eq!(g.region.household, Some((0, 0)));
    g.region_action(3);
    assert!(g.region.household.is_none());
}
