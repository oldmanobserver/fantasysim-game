//! Observation follows a real arrival. Poses and furniture never advance the economy.
use super::*;
#[derive(Clone, Copy)]
pub(in crate::ford::meadow) struct Visit {
    pub person: u64,
    pub site: Id,
    pub progress: f32,
    pub leaving: bool,
    pub action: &'static str,
    pub companion: Option<u64>,
    checkout: bool,
    rest: f32,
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
            self.city.activity(id)
        };
        let at_home = self.city.world.lots[&site].kind == Homes;
        let companion = if at_home && action != "Sleeping" {
            self.city
                .world
                .economy
                .residents
                .iter()
                .find_map(|(&key, other)| {
                    (key != id
                        && other.home == site
                        && other.at == r.at
                        && other.next == r.at
                        && self.city.activity(key) == "At home"
                        && self.city.institution_job(key).is_none())
                    .then_some(key)
                })
        } else {
            None
        };
        let v = self.visit.get_or_insert(Visit {
            person: id,
            site,
            action,
            companion,
            leaving: false,
            progress: if self.paused || !self.approach.contains_key(&id) {
                1.
            } else {
                0.
            },
            checkout: checkout.is_some(),
            rest: if action == "Sleeping" { 1. } else { 0. },
        });
        v.companion = companion;
        v.action = action;
        v.rest = (v.rest + if action == "Sleeping" { step } else { -step }).clamp(0., 1.);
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
    pub scale: f32,
    pub sleep: f32,
    pub reach: Option<V>,
    pub moving: bool,
    prop: Option<Use>,
    eating: bool,
}

pub(in crate::ford::meadow::view) fn pose(
    g: &Meadow,
    id: u64,
    feet: &mut V,
    dir: &mut V,
) -> Option<Pose> {
    let v = g.visit.filter(|v| v.person == id)?;
    let (room, center, front, side) = layout(g, v.site)?;
    let u = v.progress;
    let local = |x: f32, z: f32| center + room.scale.x * x * side + room.scale.z * z * front;
    let door = local(0., 0.61);
    let time = g.time();
    let cycle = (time * 3.1).sin();
    let sleeping = v.rest > 0. && room.kind == Homes;
    let eating = matches!(v.action, "Dining out" | "Sharing tea")
        || room.kind == Homes
            && (matches!(g.city.minute(),420..=455|720..=759|1080..=1139))
            && !g.city.hungry(v.site);
    let customer =
        v.checkout || v.action == "Shopping" || g.city.world.economy.residents[&id].leisure;
    let (spot, look) = match room.kind {
        Homes if sleeping => (
            local(0., 0.08).lerp(local(-0.412, 0.15) + V::Y * 0.255 * room.scale.y, v.rest),
            front,
        ),
        Homes if v.companion.is_some() && !eating => (local(0., 0.21), -front),
        Homes => (local(0., 0.08), side),
        Commerce | Farms if customer => (local(0., 0.49), -front),
        Commerce | Farms => (local(0., -0.02), front),
        School => (local(0., -0.15), -front),
        Clinic => (local(0., 0.12), -side),
        _ => (local(0., 0.08), side),
    };
    let smooth = |x: f32| {
        let a = x.clamp(0., 1.);
        a * a * (3. - 2. * a)
    };
    let inside = smooth((u - 0.62) / 0.38);
    let approach = smooth(u / 0.62);
    let road = *feet;
    let mut p = road.lerp(door, approach);
    // The road enters the raised foundation at the front step.
    p.y = road.y + (door.y - road.y) * smooth(approach * 1.8);
    *feet = p.lerp(spot, inside);
    let toward = if v.leaving { front } else { -front };
    let wave = if v.companion.is_some() {
        0.07 * cycle
    } else {
        0.
    };
    let goal = look + side * wave;
    let angle = goal.z.atan2(goal.x) - toward.z.atan2(toward.x);
    let (s, c) = (toward.z.atan2(toward.x) + angle.sin().atan2(angle.cos()) * inside).sin_cos();
    *dir = V::new(c, 0., s);
    let reach = if inside < 0.98 || sleeping {
        None
    } else if eating {
        Some(V::new(0.28 + 0.21 * cycle, 1.24 - 0.27 * cycle, 0.135))
    } else if v.companion.is_some() {
        Some(V::new(0.37, 1.18 + 0.16 * cycle, 0.26))
    } else {
        Some(V::new(0.49, 0.98 + 0.13 * cycle, 0.16))
    };
    Some(Pose {
        scale: 1.,
        sleep: if sleeping { inside * v.rest } else { 0. },
        eating,
        prop: if v.companion.is_some() && !eating {
            None
        } else {
            Some(room.kind)
        },
        reach,
        moving: u < 1.,
    })
}

// Only show a housemate actually at home. The street pass omits their outdoor pose.
pub(in crate::ford::meadow::view) fn companion(g: &Meadow, m: &mut Mesh, layer: Id) -> Option<u64> {
    let v = g.visit.filter(|v| floor(v.site) == layer)?;
    let id = v.companion?;
    let r = g.city.world.economy.residents.get(&id)?;
    if r.home != v.site || r.at != r.next || g.city.activity(id) != "At home" {
        return None;
    }
    let (room, p, front, _) = layout(g, v.site)?;
    let at = p - front * room.scale.z * 0.21;
    let first = m.0.len();
    let dwarf = r.ancestry & 2 != 0;
    let growth = g.city.life_scale(id);
    let width = 0.308 * growth;
    let scale = (if dwarf && r.ancestry != 2 {
        (height_scale(true) + height_scale(false)) * 0.5
    } else {
        height_scale(dwarf)
    }) * growth
        * (0.94 + 0.12 * noise((id as u32).rotate_left(3)));
    let phase = g.time() * 0.4;
    figures::draw_walker(
        m,
        phase,
        (dwarf, r.ancestry & 4 != 0),
        g.city.world.seed.wrapping_add(id as u32),
        2.,
        false,
        Some(V::new(0.41, 1.16 + 0.16 * phase.sin(), 0.24)),
    );
    for vertex in &mut m.0[first..] {
        smooth::turn(vertex, front.z, front.x, 1., scale / width);
        let pt = at
            + width * (front * vertex[0] + V::new(-front.z, 0., front.x) * vertex[2])
            + scale * V::Y * vertex[1];
        vertex[..3].copy_from_slice(&pt.to_array());
    }
    Some(id)
}

impl Pose {
    pub(in crate::ford::meadow::view) fn prop(self, m: &mut Mesh) {
        let (Some(kind), Some(hand)) = (self.prop, self.reach) else {
            return;
        };
        let grip = V::new(hand.x, hand.y, 0.);
        if self.eating {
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
