//! Observation follows a real arrival. Poses and furniture never advance the economy.
use super::*;
mod civic;
pub(in crate::ford::meadow::view) use civic::Civic;
mod household;
mod route;
mod stations;
pub(in crate::ford::meadow::view) use stations::Stations;
#[cfg(test)]
pub(super) fn can_walk(half: V, obstacles: &[[f32; 4]], from: V, to: V) -> bool {
    route::Floor::new(half, obstacles)
        .walk(from, to, 0.5)
        .is_some()
}
pub(in crate::ford::meadow::view) use household::Household;
#[derive(Clone, Copy)]
pub(in crate::ford::meadow) struct Visit {
    pub person: u64,
    pub site: Id,
    pub progress: f32,
    pub leaving: bool,
    pub action: &'static str,
    checkout: bool,
    guest_slot: Option<usize>,
}

impl Meadow {
    pub(in crate::ford::meadow) fn update_visit(&mut self, id: u64, dt: f32) {
        let Some(r) = self.city.world.economy.residents.get(&id) else {
            self.visit = None;
            return;
        };
        let checkout = self.checkout.filter(|&(_, pid)| pid == id);
        let site = if let Some((shop, _)) = checkout {
            Some(shop)
        } else if r.at == r.next
            && !r.blocked
            && !self.city.evacuating(id)
            && !self.city.is_guard(id)
        {
            r.target.or(Some(r.home))
        } else {
            None
        };
        let site = site.filter(|&site| {
            if let Some(service) = self.city.world.services.sites.get(&site) {
                return !service.kind.is_sport()
                    && service.progress == 6
                    && (service.crew().contains(&id) || self.city.civic_guest(id, site))
                    && self.city.service_road(site) == Some(r.at);
            }
            self.city
                .world
                .plots
                .get(&site)
                .is_some_and(|p| p.front == r.at)
                && self
                    .city
                    .world
                    .lots
                    .get(&site)
                    .is_some_and(|l| l.built() && !l.kind.road())
                && (self.city.world.lots[&site].kind == Homes
                    || !rooms(self, V::ZERO, site).is_empty())
                && self.city.sport_at(site).is_none()
                && self.city.disaster_work(site).is_none()
        });
        let step = if self.paused {
            0.
        } else {
            dt * self.speed as f32
        };
        if let Some(old) = &mut self.visit {
            if old.person != id
                || (!self.city.world.plots.contains_key(&old.site)
                    && !self.city.world.services.sites.contains_key(&old.site))
                || floor(r.at) != floor(old.site)
            {
                self.visit = None;
            } else if Some(old.site) != site {
                old.leaving = true;
                old.progress = (old.progress - step * 1.6).max(0.);
                self.actors = true;
                if old.progress > 0. {
                    return;
                }
                self.visit = None;
            }
        }
        let Some(site) = site else { return };
        let action = if checkout.is_some() {
            "Shopping"
        } else {
            self.city.daily_action(id)
        };
        let v = self.visit.get_or_insert(Visit {
            person: id,
            site,
            action,
            leaving: false,
            progress: if self.paused || self.approach.get(&id).is_none_or(|&(a, b)| a == b) {
                1.
            } else {
                0.
            },
            checkout: checkout.is_some(),
            guest_slot: self
                .city
                .civic_guests(site)
                .find_map(|(who, slot)| (who == id).then_some(slot)),
        });
        v.action = action;
        v.leaving = false;
        v.checkout = checkout.is_some();
        if v.checkout {
            v.progress = (self.clock.min(1. - self.clock) * 2.8).clamp(0., 1.);
            v.leaving = self.clock > 0.5;
        } else {
            v.progress = (v.progress + step * 0.85).min(1.);
        }
    }
}

pub(in crate::ford::meadow) fn room_for(g: &Meadow) -> Option<Id> {
    g.visit
        .filter(|v| g.observing() && g.observation.selected == Some(v.person))
        .map(|v| v.site)
}

pub(super) fn layout(g: &Meadow, site: Id) -> Option<(Room, V, V, V)> {
    let plot = g.city.world.plots.get(&site)?;
    let cells = plot.cells(site);
    let front = (point(plot.front) - point(site)) * 0.5;
    let p = (point(cells[0]) + point(*cells.last()?)) * 0.5 + front * (plot.depth as f32 - 1.);
    let side = V::new(front.z, 0., -front.x);
    let side = if (point(site) - p).dot(side) > 0. {
        -side
    } else {
        side
    };
    let room = rooms(g, p, site).into_iter().next()?;
    let offset = room.origin - p;
    let level = if site < PLANE {
        homestead::level(g, &cells)
    } else {
        0.
    };
    let center = p + side * offset.x + front * offset.z + V::Y * (offset.y + level + 0.012);
    Some((room, center, front, side))
}

#[derive(Clone, Copy, Default)]
pub(in crate::ford::meadow::view) struct Pose {
    pub sleep: f32,
    sit: f32,
    seat_top: f32,
    pub reach: Option<V>,
    pub moving: bool,
    prop: Option<Use>,
    eating: bool,
    task: &'static str,
}

fn smooth(x: f32) -> f32 {
    let a = x.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

// Align with the threshold before crossing its plane even on broad lots.
fn approach_step(feet: &mut V, door: V, front: V, t: f32) {
    let road = *feet;
    let step = door + front * 0.29;
    let d = road.distance(step);
    let walked = (d + 0.29) * smooth(t);
    if walked < d {
        *feet = road.lerp(step, walked / d);
        feet.y = road.y + (door.y - road.y) * smooth(walked / d * 1.45);
    } else {
        *feet = step - front * (walked - d);
    }
}

fn gesture(kind: Use, task: &'static str, time: f32, moving: bool, sleep: f32) -> Pose {
    if moving || sleep > 0. || task == "Waiting" {
        return Pose {
            moving,
            sleep,
            ..Pose::default()
        };
    }
    let cycle = (time * 3.1).sin();
    let eating = matches!(task, "Dining out" | "Sharing tea") || task.starts_with("Eating");
    let (reach, prop) = match task {
        _ if eating => (
            V::new(0.28 + 0.21 * cycle, 1.24 - 0.27 * cycle, 0.135),
            true,
        ),
        "Cooking" | "Baking bread" | "Preparing meals" | "Kneading dough" | "Preparing trays"
        | "Cooling loaves" => (
            V::new(0.43 + 0.08 * cycle, 0.94, 0.12 + 0.055 * cycle),
            true,
        ),
        "Practicing hammer strokes" | "Working the forge" | "Cutting stone" | "Mining ore" => (
            V::new(0.41 - 0.13 * cycle, 1.16 + 0.38 * cycle, 0.095),
            true,
        ),
        "Joining a vigil" | "Remembering loved ones" => (V::new(0.19, 1.13, 0.07), false),
        "Teaching"
        | "Preparing lessons"
        | "Presenting a petition"
        | "Discussing local stories"
        | "Sharing family stories"
        | "Comparing craft techniques" => (V::new(0.5, 1.28 + 0.13 * cycle, 0.22), false),
        "Feeding a child"
        | "Helping a child wash"
        | "Playing with a child"
        | "Settling a child" => (
            V::new(0.49 + 0.06 * cycle, 0.77 + 0.07 * cycle, 0.091),
            false,
        ),
        "Listening to petitions"
        | "Watching a forge demonstration"
        | "Learning about seedlings" => (V::new(0.23, 0.93, 0.18), false),
        "Getting ready for bed" => (V::new(0.32, 1.05, 0.11), false),
        "Washing" | "Washing with help" => (
            V::new(0.32 - 0.14 * cycle, 1.23 + 0.27 * cycle, 0.09),
            false,
        ),
        "Talking" | "Visiting neighbors" | "Socializing" => {
            (V::new(0.37, 1.18 + 0.16 * cycle, 0.26), false)
        }
        "Playing" | "Playing together" => (V::new(0.34, 1.07 + 0.26 * cycle, 0.16), true),
        "Tidying up" => (V::new(0.5, 0.93, 0.14 + 0.11 * cycle), false),
        _ => (V::new(0.49, 0.98 + 0.13 * cycle, 0.16), true),
    };
    Pose {
        reach: Some(reach),
        prop: prop.then_some(kind),
        eating,
        task,
        ..Pose::default()
    }
}

impl Pose {
    pub(in crate::ford::meadow::view) fn outdoor(reach: Option<V>, rest: bool) -> Self {
        Self {
            reach,
            sit: if rest { 1. } else { 0. },
            seat_top: 0.10,
            ..Self::default()
        }
    }
    // Hip and knee pivots correspond to the standing rig in figures::boot.
    pub(in crate::ford::meadow::view) fn seated_drop(self, dwarf: bool, height: f32) -> f32 {
        let hip = if dwarf { 0.61 } else { 0.914 };
        self.sit * ((hip - 0.09) * height - self.seat_top)
    }
    pub(in crate::ford::meadow::view) fn position(
        self,
        x: f32,
        y: f32,
        height: f32,
        dwarf: bool,
    ) -> (f32, f32) {
        if self.sleep > 0. {
            // Rotate after applying the actual body proportions. A sleeping
            // adult has the same stature as when standing beside the bed.
            let (sin, cos) = (self.sleep * std::f32::consts::FRAC_PI_2).sin_cos();
            return (x * cos - y * sin, x * sin + y * cos + sin * height * 0.16);
        }
        if self.sit > 0. {
            let hip = if dwarf { 0.61 } else { 0.914 };
            let leg = if dwarf { 0.308 } else { 0.442 };
            let along = ((hip - y / height) / leg).clamp(0., 1.);
            let floor_adjust = (self.seat_top - leg * height).max(0.);
            let y = y - self.seated_drop(dwarf, height) * (1. - along)
                + along * self.sit * floor_adjust;
            return (x + along * leg * height * self.sit, y);
        }
        (x, y)
    }

    pub(in crate::ford::meadow::view) fn prop(self, m: &mut Mesh) {
        let (Some(kind), Some(hand)) = (self.prop, self.reach) else {
            return;
        };
        let grip = V::new(hand.x, hand.y, 0.);
        if matches!(self.task, "Playing" | "Playing together") {
            m.ring(
                (grip - V::Y * 0.074).to_array(),
                0.06,
                0.135,
                0.104,
                12,
                BRICK,
            );
            m.ring(
                (grip + V::Y * 0.03).to_array(),
                0.135,
                0.06,
                0.084,
                12,
                BRASS,
            );
        } else if matches!(
            self.task,
            "Cooking"
                | "Baking bread"
                | "Preparing meals"
                | "Kneading dough"
                | "Preparing trays"
                | "Cooling loaves"
        ) {
            m.ring((grip - V::Y * 0.064).to_array(), 0.09, 0.18, 0.096, 12, OAK);
            m.ring(
                (grip + V::Y * 0.031).to_array(),
                0.148,
                0.116,
                0.038,
                12,
                LINEN,
            );
        } else if self.eating {
            m.ring(
                (grip - V::Y * 0.06).to_array(),
                0.07,
                0.145,
                0.104,
                12,
                LINEN,
            );
            m.ring(
                (grip + V::Y * 0.045).to_array(),
                0.115,
                0.055,
                0.025,
                12,
                BRASS,
            );
        } else {
            match kind {
                Industry => {
                    block(m, grip - V::Y * 0.14, 0.065, 0.51, 0.063, OAK);
                    block(m, grip + V::Y * 0.27, 0.32, 0.12, 0.126, INK);
                }
                Clinic => bottle(m, grip - V::Y * 0.05, JADE),
                Homes | School => {
                    block(m, grip - V::Y * 0.04, 0.19, 0.035, 0.39, BRICK);
                    for sign in [-1., 1.] {
                        block(m, grip + V::Z * 0.091 * sign, 0.18, 0.022, 0.17, LINEN);
                    }
                }
                _ => {
                    m.ring((grip - V::Y * 0.065).to_array(), 0.11, 0.14, 0.135, 9, OAK);
                    for z in [-0.06, 0.06] {
                        m.ring(
                            (grip + V::new(0., 0.056, z)).to_array(),
                            0.062,
                            0.023,
                            0.072,
                            8,
                            BRASS,
                        );
                    }
                }
            }
        }
    }
}
