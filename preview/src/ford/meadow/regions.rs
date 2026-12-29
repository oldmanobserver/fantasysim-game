//! Visit either neighbor without moving the editing grid or simulating extra time.
use super::*;
use observer_sim::meadow::neighbors::Reach;

#[derive(Default)]
pub(super) struct Visit {
    pub(super) return_to: Option<(Camera, f32)>,
    pub(super) tracking: bool,
    pub(super) household: Option<(usize, u32)>,
    known: Option<[Reach; 2]>,
    detail: (i8, i32),
}
// A regional household stands for up to five people. One member makes
// the trip to work and the market. The daily route uses local street time.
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
pub(super) fn commute(g: &Meadow, state: Reach, j: u32, k: u32) -> (V, f32, &'static str) {
    let [x, z] = state.village(j);
    let home = doorstep(state, j, k);
    let key = g.city.world.seed.wrapping_add(j * 73 + k * 17);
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
    let (post, role) = if state.isolated {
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
    let stop = V::new(post, 0.56, street.z);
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
    let train = &g.city.world.neighbors.circuit;
    train.origin?;
    let [x, z] = g.city.reaches()[1].capital();
    // Approach the trading post from the valley, continue east after sale.
    let t = f32::from(train.position);
    let x = if t < 144. {
        124. + (x - 124.) * t / 144.
    } else {
        x + 18. * (t - 144.) / 240.
    };
    Some(V::new(x, 0.57, z))
}
impl Meadow {
    pub(super) fn region_action(&mut self, i: u8) {
        if i == 6 {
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
        if i >= 4 {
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
        let target = if i == 2 {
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
        self.act(Button::Tool(Inspect));
        self.change_height(0);
        self.flight.destination = Some(target);
        self.region.tracking = i == 2;
        self.zoom = if i == 2 { 10. } else { 24. };
        self.camera.pitch = 0.73;
        self.message = match i {
            0 => "Haven   /   Foreign land. Open Neighbors for joint works.",
            1 => "Copperdeep   /   Foreign land. Open Neighbors for joint works.",
            _ => "Copper Road   /   Move to stop following.",
        }
        .into();
        self.hud = true;
    }
    pub(super) fn track_region(&mut self) {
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
                self.flight.destination =
                    Some(commute(self, state, n / 10, n % 10).0 + V::Y * 0.72);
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
        let states = self.city.reaches();
        let x = self.camera.target.x;
        let detail = if x.abs() > 85. {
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
