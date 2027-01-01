//! Observation follows a real arrival. Poses and furniture never advance the economy.
use super::*;
mod household;
mod route;
pub(in crate::ford::meadow::view) use household::Household;
#[derive(Clone, Copy)]
pub(in crate::ford::meadow) struct Visit {
    pub person: u64,
    pub site: Id,
    pub progress: f32,
    pub leaving: bool,
    pub action: &'static str,
    checkout: bool,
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
                || !self.city.world.plots.contains_key(&old.site)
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
        "Cooking" | "Baking bread" => (
            V::new(0.43 + 0.08 * cycle, 0.94, 0.12 + 0.055 * cycle),
            true,
        ),
        "Washing" => (
            V::new(0.32 - 0.14 * cycle, 1.23 + 0.27 * cycle, 0.09),
            false,
        ),
        "Talking" | "Visiting neighbors" | "Socializing" => {
            (V::new(0.37, 1.18 + 0.16 * cycle, 0.26), false)
        }
        "Playing" => (V::new(0.34, 1.07 + 0.26 * cycle, 0.16), true),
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

// Workplace aisles run from the threshold to the back row of stations.
// Stop at the serving side for a customer, and turn toward the bench for work.
pub(in crate::ford::meadow::view) fn pose(
    g: &Meadow,
    id: u64,
    feet: &mut V,
    dir: &mut V,
) -> Option<Pose> {
    let v = g.visit.filter(|v| v.person == id)?;
    let (room, center, front, side) = layout(g, v.site)?;
    let local = |x: f32, z: f32| center + room.scale.x * x * side + room.scale.z * z * front;
    let customer =
        v.checkout || v.action == "Shopping" || g.city.world.economy.residents[&id].leisure;
    let (x, z, look) = match room.kind {
        Homes => return None,
        Commerce | Farms | Industry if customer => (0.12, 0.232, side),
        Commerce | Farms | Industry => (-0.12, -0.235, -side),
        School => (0., -0.15, -front),
        Clinic => (0., 0.12, -side),
        _ => (0., 0.08, side),
    };
    let u = v.progress;
    let toward = if v.leaving { front } else { -front };
    let door = local(0., 0.61);
    let t = ((u - 0.62) / 0.38).clamp(0., 1.);
    if u < 0.62 {
        approach_step(feet, door, front, u / 0.62);
    } else {
        let station = local(x, z);
        let aisle = local(0., z);
        let along = door.distance(aisle);
        let distance = (along + aisle.distance(station)) * smooth(t);
        *feet = if distance <= along {
            door - front * distance
        } else {
            aisle + side * x.signum() * (distance - along)
        };
    }
    let angle = look.z.atan2(look.x) - toward.z.atan2(toward.x);
    let (s, c) = (toward.z.atan2(toward.x) + angle.sin().atan2(angle.cos()) * smooth(t)).sin_cos();
    *dir = V::new(c, 0., s);
    Some(gesture(room.kind, v.action, g.time(), u < 1., 0.))
}
impl Pose {
    pub(in crate::ford::meadow::view) fn prop(self, m: &mut Mesh) {
        let (Some(kind), Some(hand)) = (self.prop, self.reach) else {
            return;
        };
        let grip = V::new(hand.x, hand.y, 0.);
        if self.task == "Playing" {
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
        } else if matches!(self.task, "Cooking" | "Baking bread") {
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

