//! Visualize the current shift. Never reserve labor or advance the town here.
use super::*;
use crate::actors::rod;
use observer_sim::meadow::{settlers::Duty, works::Project};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Idle,
    Rest,
    Sleep,
    Bucket,
    Crate,
    Log,
    Hammer,
    Pick,
    Axe,
    Sickle,
    Basket,
    Stir,
    Hoe,
    Rod,
    Torch,
    Kneel,
}
use Action::*;

pub(super) struct Activity {
    pub feet: V,
    pub layer: Id,
    pub face: V,
    pub walking: bool,
    action: Action,
    loaded: bool,
}

fn grounded(
    g: &Meadow,
    mut p: V,
    face: V,
    walking: bool,
    action: Action,
    loaded: bool,
) -> Activity {
    p.y += g.relief.rise(p) + 0.04;
    Activity {
        feet: p,
        layer: 0,
        face: face.try_normalize().unwrap_or(V::X),
        walking,
        action,
        loaded,
    }
}

fn shift(g: &Meadow) -> f32 {
    ((g.city.world.ticks % 30) as f32 + g.clock) / 30.
}

pub(super) fn jobs(g: &Meadow) -> impl Iterator<Item = (u64, Activity)> + '_ {
    g.city
        .world
        .works
        .iter()
        .flat_map(|w| &w.sites)
        .filter(|(site, p)| {
            **site < SIZE
                && !p.paused
                && !p.workers.is_empty()
                && g.city
                    .world
                    .lots
                    .get(site)
                    .is_some_and(|l| l.kind == p.kind && !l.built())
        })
        .flat_map(move |(&site, p)| {
            p.workers.iter().enumerate().map(move |(i, &id)| {
                let mut a = job(g, site, p, i);
                a.layer = floor(site);
                if a.layer != 0 {
                    a.feet.y = point(site).y + 0.04;
                }
                (id, a)
            })
        })
}

fn job(g: &Meadow, site: Id, p: &Project, i: usize) -> Activity {
    let side = if i.is_multiple_of(2) { 1. } else { -1. };
    // Between strokes the crew steps to the next strip of roadbed.
    let strip = shift(g) * 3.;
    let step = ((strip.fract() - 0.8) * 5.).clamp(0., 1.);
    let mut direction = None;
    let (center, offset) = if p.kind.road() {
        let axis = if adjacent(site).any(|n| {
            point(n).x != point(site).x && g.city.world.lots.get(&n).is_some_and(|l| l.kind.road())
        }) {
            V::X
        } else {
            V::Z
        };
        if step > 0. {
            direction = Some(axis);
        }
        let across = axis.cross(V::Y);
        (
            roads::center(&g.city, site) + axis * (strip.floor() + step - 1.5) * 0.4,
            match i {
                0 => across * 0.47,
                1 => -across * 0.47,
                _ => axis * 0.45,
            },
        )
    } else if let Some(plot) = g.city.world.plots.get(&site) {
        let cells = plot.cells(site);
        let front = (point(plot.front) - point(site)) * 0.5;
        let middle = (point(cells[0]) + point(*cells.last().unwrap())) * 0.5
            + front * (plot.depth as f32 - 1.);
        let tangent = front.cross(V::Y);
        (
            middle,
            if i < 2 {
                front * 0.88 + tangent * side * 0.67
            } else {
                tangent * side * 0.99
            },
        )
    } else {
        (point(site), V::X * side)
    };
    // Starter kits can arrive in a single load. The first worker delivered
    // them during the opening shift even if a teammate already began framing.
    let opening_delivery =
        i == 0 && p.delivered > 0 && p.opened == Some(g.city.world.ticks / 30 * 30);
    let supply = p.delivered < p.timber || opening_delivery;
    let mut feet = center + offset;
    if supply {
        let t = (shift(g) * 2. + i as f32 * 0.5).fract();
        let distance = (t - 0.5).abs() * 2.;
        // Approach through the gate, never over the side of a narrow deck or tunnel.
        let approach = g
            .city
            .world
            .plots
            .get(&site)
            .map_or(offset.normalize(), |plot| {
                (point(plot.front) - point(site)) * 0.5
            });
        feet += approach * distance * 0.65;
        if i < 2 {
            feet -= approach.cross(V::Y) * side * distance * 0.42;
        }
        return grounded(
            g,
            feet,
            if t < 0.5 { -approach } else { approach },
            true,
            if t < 0.5 { Log } else { Idle },
            false,
        );
    }
    // Stay clear of the rail while facing the roadbed.
    grounded(
        g,
        feet,
        direction.unwrap_or(-offset),
        direction.is_some(),
        if p.kind.road() { Pick } else { Hammer },
        false,
    )
}

pub(super) fn settler(g: &Meadow, id: u64) -> Option<Activity> {
    let camp = g.city.world.camp.as_ref()?;
    let person = camp.people.get(&id)?;
    let index = camp.people.keys().position(|&who| who == id)?;
    let base = point(camp.site);
    let lane = (index % 3) as f32 - 1.;
    let row = (index / 3) as f32;
    let anchor = if person.duty == Duty::Unload {
        base + V::new(1.38 + row * 0.58, 0., 0.11 + lane * 0.25)
    } else {
        base + V::new(lane * 0.92, 0., row * 0.78)
    };
    let hour = shift(g);
    let duty = person.duty;
    if duty == Duty::Build {
        if let Some((_, a)) = jobs(g).find(|(who, _)| *who == id) {
            return Some(a);
        }
    }
    if duty == Duty::Sleep {
        let cabin = index / 3 < camp.cabins() as usize;
        let bed = if index / 3 < (camp.pitched + camp.cabins()) as usize {
            base + V::new(
                (index / 3 - if cabin { 0 } else { camp.cabins() as usize }) as f32 * 2.1 - 1.05
                    + lane * 0.57,
                0.1,
                if cabin { 2.804 } else { -1.904 },
            )
        } else {
            anchor
        };
        return Some(grounded(g, bed, V::X, false, Sleep, false));
    }
    if duty == Duty::Watch {
        let (s, c) = (hour * TAU).sin_cos();
        return Some(grounded(
            g,
            base + V::new(3.3 * c, 0., 3.6 * s),
            V::new(-s, 0., c),
            true,
            Torch,
            false,
        ));
    }
    let action = match duty {
        Duty::Rest => Rest,
        // A road may finish between the hourly duty assignments.
        Duty::Build if g.city.world.works.is_some() => Idle,
        Duty::Water => Bucket,
        Duty::Unload | Duty::CollectAid => Crate,
        Duty::Pitch
        | Duty::Build
        | Duty::Repair
        | Duty::Fence
        | Duty::RaiseBarn
        | Duty::FitBench => Hammer,
        Duty::Timber | Duty::SplitLogs => Axe,
        Duty::Cook => Stir,
        Duty::Reap | Duty::CutHay => Sickle,
        Duty::Sow => Hoe,
        Duty::Fish => Rod,
        Duty::Gather | Duty::Fuel | Duty::Dry | Duty::Share | Duty::Tend => Basket,
        Duty::Care | Duty::MakeNet | Duty::Mend | Duty::Trap => Kneel,
        _ => Idle,
    };
    // An actual recorded path takes precedence over short camp chores.
    let path = camp.field.routes.get(&id).filter(|p| p.len() > 1);
    let mut t = hour;
    let source = match duty {
        Duty::Unload | Duty::Tend => V::new(3.96, 0., lane * 0.68 + row * 0.39),
        Duty::Water => V::new(-2.55 + 0.31 * row, 0., lane * 0.65),
        Duty::Pitch => V::new(
            if index.is_multiple_of(2) { -1.05 } else { 1.05 },
            0.,
            -0.68,
        ),
        Duty::Cook => V::new(2., 0., 1.1),
        Duty::Build | Duty::Repair | Duty::RaiseBarn | Duty::Fence | Duty::FitBench => {
            V::new(lane, 0., 1.63)
        }
        Duty::Sow | Duty::Reap | Duty::CutHay => V::new(-2.6, 0., 1.8 + lane),
        _ => anchor - base,
    };
    if matches!(duty, Duty::Water | Duty::Unload | Duty::Tend) {
        t = (hour * 3. + index as f32 * 0.17).fract();
    }
    let returning = t > 0.65;
    let fraction = (t.min(1. - t) / 0.35).clamp(0., 1.);
    let (pos, dir) = if let Some(route) = path {
        let dist = fraction * (route.len() - 1) as f32;
        let j = (dist as usize).min(route.len() - 2);
        let (a, b) = (point(route[j]), point(route[j + 1]));
        (
            a.lerp(b, dist - j as f32) + (anchor - base) * (1. - fraction * 0.58),
            b - a,
        )
    } else {
        let target = base + source;
        (anchor.lerp(target, fraction), target - anchor)
    };
    let walking = fraction < 1. && dir.length_squared() > 0.01;
    let prop = match action {
        Axe if returning => Log,
        Crate if t < 0.48 => Idle,
        Hammer | Stir | Hoe | Sickle | Kneel if walking => Idle,
        a => a,
    };
    Some(grounded(
        g,
        pos,
        if returning && walking { -dir } else { dir },
        walking,
        prop,
        t > 0.52,
    ))
}

const IRON: Color = [0.28, 0.33, 0.36];
const PINE: Color = [0.61, 0.31, 0.105];
const WATER: Color = [0.07, 0.53, 0.77];

pub(super) fn camp_props(g: &Meadow, m: &mut Mesh) {
    let Some(c) = &g.city.world.camp else { return };
    if c.people.is_empty() {
        return;
    }
    let at = |x, z| {
        let p = point(c.site) + V::new(x, 0., z);
        p + V::Y * (g.relief.rise(p) + 0.04)
    };
    // Group supplies into visible stacks. Inventory remains authoritative.
    let stores = c.stores;
    let crates = (stores.food + stores.seed + stores.tools * 3)
        .div_ceil(22)
        .min(8);
    for i in 0..crates {
        let p = at(
            1.27 + (i % 2) as f32 * 0.44,
            -0.49 - (i / 2 % 2) as f32 * 0.4,
        ) + V::Y * (i / 4) as f32 * 0.33;
        block(m, p, 0.41, 0.32, 0.36, PINE);
        for y in [0.03, 0.26] {
            block(m, p + V::Y * y, 0.43, 0.044, 0.38, WOOD);
        }
        for x in [-0.16, 0.16] {
            block(m, p + V::X * x, 0.039, 0.335, 0.37, WOOD);
        }
    }
    for i in 0..stores.fodder.min(4) {
        let p = at(2.12 + (i % 2) as f32 * 0.36, -0.5 - (i / 2) as f32 * 0.36);
        m.ring(p.to_array(), 0.13, 0.17, 0.22, 7, PLASTER);
        m.ring((p + V::Y * 0.22).to_array(), 0.17, 0.045, 0.11, 7, PLASTER);
        m.ring((p + V::Y * 0.33).to_array(), 0.045, 0.077, 0.058, 7, PINE);
    }
    for i in 0..(stores.timber + stores.fuel.div_ceil(3)).min(9) {
        let p = at(1.78, 0.68 + (i % 3) as f32 * 0.17) + V::Y * (0.09 + (i / 3) as f32 * 0.16);
        rod(m, p - V::X * 0.51, p + V::X * 0.51, 0.086, 0.086, WOOD);
        rod(m, p + V::X * 0.51, p + V::X * 0.52, 0.074, 0.074, PINE);
    }
    for i in 0..stores.water.div_ceil(50).min(4) {
        let p = at(-1.4 - (i % 2) as f32 * 0.52, 0.4 + (i / 2) as f32 * 0.52);
        m.ring(p.to_array(), 0.209, 0.22, 0.44, 10, PINE);
        for y in [0.055, 0.37] {
            m.ring((p + V::Y * y).to_array(), 0.228, 0.228, 0.04, 10, IRON);
        }
        let fill = (stores.water - 50 * i).min(50) as f32 / 50.;
        m.ring((p + V::Y * 0.44).to_array(), 0.22, 0.195, 0.005, 10, WOOD);
        m.ring(
            (p + V::Y * (0.05 + fill * 0.385)).to_array(),
            0.196,
            0.,
            0.005,
            10,
            WATER,
        );
    }
    if c.people
        .iter()
        .any(|(id, p)| p.duty == Duty::Water && !c.field.routes.contains_key(id))
    {
        let p = at(-3.2, 0.);
        m.ring(p.to_array(), 0.72, 0.7, 0.48, 12, WOOD);
        m.ring((p + V::Y * 0.48).to_array(), 0.74, 0.74, 0.07, 12, IRON);
        m.ring((p + V::Y * 0.55).to_array(), 0.65, 0., 0.01, 12, WATER);
    }
    if c.people.values().any(|p| p.duty == Duty::Cook) {
        let p = at(2.5, 1.4);
        m.ring(p.to_array(), 0.39, 0.27, 0.18, 8, BRICK);
        m.ring((p + V::Y * 0.18).to_array(), 0.21, 0.32, 0.32, 9, IRON);
    }
}

impl Activity {
    pub(super) fn draw(&self, g: &Meadow, m: &mut Mesh, id: u64, ancestry: u8, growth: f32) {
        let seed = id as u32;
        let range = figures::distance(g, self.feet);
        let phase = g.time() * (if self.walking { 1.18 } else { 0.27 }) + noise(seed);
        let cycle = (g.time() * 0.71 + noise(seed)).fract();
        let stroke = (cycle * TAU).cos() * 0.5 + 0.5;
        let start = m.0.len();
        let short = figures::visitors::short(ancestry);
        let y = if short { 0.83 } else { 1.06 };
        let reach = if matches!(self.action, Idle | Rest | Sleep) {
            None
        } else {
            Some(self.prop(m, y, stroke))
        };
        let pose = interior::visit::Pose::outdoor(reach, self.action == Rest);
        figures::visitors::resident(
            m,
            phase,
            ancestry,
            g.city.world.seed.wrapping_add(seed),
            if range < 65. && (self.walking || reach.is_some()) {
                settler_detail(range.min(25.))
            } else {
                settler_detail(range)
            },
            self.walking,
            (reach.is_some() || self.action == Rest).then_some(pose),
        );
        let (width, scale) = interior::body_scale(ancestry, seed, growth);
        for v in &mut m.0[start..] {
            if self.action == Sleep {
                let y = v[1];
                v[1] = 0.14 - v[2];
                v[2] = y - 0.32;
            }
            let (x, y) = pose.position(width * v[0], scale * v[1], scale, short);
            let p = self.feet + self.face * x + V::Y * y + self.face.cross(V::Y) * (width * v[2]);
            v[..3].copy_from_slice(&p.to_array());
        }
        if self.action == Rest {
            block(
                m,
                self.feet - V::new(0., 0.035, 0.),
                0.25,
                0.035 + scale * 0.39,
                0.25,
                WOOD,
            );
        }
        // Short ballistic arcs start on contact, frozen by the same clock as the tool.
        if matches!(self.action, Pick | Hammer | Axe | Hoe) && (0.5..0.85).contains(&cycle) {
            let timber = matches!(self.action, Hammer | Axe);
            let t = (cycle - 0.5) / 0.35;
            let origin = self.feet
                + self.face * width * 0.84
                + V::Y * if timber { scale * 0.63 } else { 0. };
            for j in 0..5 {
                let (s, c) = (TAU * (noise(seed) + j as f32 * 0.2)).sin_cos();
                let q = origin
                    + V::new(
                        s * 0.31 * t,
                        t * (0.72 + 0.09 * j as f32 - t * 1.12),
                        c * 0.31 * t,
                    );
                if q.y < self.feet.y {
                    continue;
                }
                let r = 0.04 * (1. - t);
                m.ring(
                    q.to_array(),
                    r,
                    r * 0.4,
                    r * 1.4,
                    4,
                    if timber {
                        [0.94, 0.62, 0.23]
                    } else {
                        [0.78, 0.51, 0.27]
                    },
                );
            }
        }
    }

    // The same grip drives both arms and the prop in the walker's local frame.
    fn prop(&self, m: &mut Mesh, y: f32, lift: f32) -> V {
        let mut hand = V::new(0.41, y, 0.18);
        match self.action {
            Crate | Basket => {
                hand.z = 0.27;
                let p = V::new(0.47, y - 0.22, 0.);
                block(m, p, 0.41, 0.4, 0.52, PINE);
                for h in [0.04, 0.31] {
                    block(m, p + V::Y * h, 0.43, 0.05, 0.54, WOOD);
                }
                if self.action == Basket {
                    m.ring(
                        (p + V::Y * 0.4).to_array(),
                        0.21,
                        0.,
                        0.13,
                        6,
                        [0.39, 0.58, 0.08],
                    );
                }
            }
            Bucket => {
                if !self.walking {
                    hand.y -= 0.27 * (1. - lift);
                }
                hand.z = 0.135;
                let p = V::new(hand.x, hand.y - 0.54, 0.);
                m.ring(p.to_array(), 0.14, 0.19, 0.32, 9, PINE);
                for h in [0.035, 0.28] {
                    m.ring(
                        (p + V::Y * h).to_array(),
                        0.16 + h * 0.14,
                        0.16 + h * 0.14,
                        0.038,
                        9,
                        IRON,
                    );
                }
                for s in [-1., 1.] {
                    rod(
                        m,
                        p + V::new(0., 0.3, s * 0.18),
                        p + V::new(0., 0.54, s * 0.14),
                        0.018,
                        0.018,
                        IRON,
                    );
                }
                rod(m, hand, hand - V::Z * 0.27, 0.025, 0.025, WOOD);
                m.ring(
                    (p + V::Y * 0.315).to_array(),
                    0.18,
                    0.,
                    0.012,
                    9,
                    if self.loaded { WATER } else { WOOD },
                );
            }
            Log => {
                for h in [-0.095, 0.095] {
                    let mid = V::new(hand.x, y + h, 0.);
                    rod(m, mid - V::Z * 0.77, mid + V::Z * 0.77, 0.102, 0.089, PINE);
                }
            }
            Torch | Rod | Stir => {
                let tip = match self.action {
                    Torch => V::new(0.51, 1.87, 0.),
                    Rod => V::new(1.55, 1.8 + lift * 0.3, 0.),
                    _ => V::new(0.52, 0.38, 0.15 * (2. * lift - 1.)),
                };
                hand.z = 0.05;
                rod(m, hand - V::Z * 0.05, tip, 0.036, 0.026, WOOD);
                if self.action == Torch {
                    m.ring(
                        tip.to_array(),
                        0.096,
                        0.,
                        0.2 + lift * 0.08,
                        6,
                        [19., 1., 0.],
                    );
                }
                if self.action == Rod {
                    rod(m, tip, V::new(1.88, 0., 0.), 0.006, 0.006, PLASTER);
                }
            }
            Kneel => {
                hand.y -= 0.18 * lift;
                block(
                    m,
                    V::new(0.43, hand.y - 0.05, 0.),
                    0.22,
                    0.08,
                    0.36,
                    PLASTER,
                );
            }
            _ => {
                let low = matches!(self.action, Pick | Hoe | Sickle);
                let angle = if low {
                    -1.23 + lift * 2.04
                } else {
                    -0.66 + lift * 1.94
                };
                let (s, c) = angle.sin_cos();
                let axis = V::new(c, s, 0.);
                hand = V::new(0.48 - 0.20 * lift, y - 0.16 + lift * 0.51, 0.055);
                let center = hand - V::Z * hand.z;
                let head = center
                    + axis
                        * (if low {
                            (hand.y - 0.07).clamp(0.69, 0.9)
                        } else {
                            0.49
                        });
                rod(m, center - axis * 0.18, head, 0.038, 0.032, PINE);
                let edge = V::new(-s, c, 0.);
                match self.action {
                    Pick => {
                        for sign in [-1., 1.] {
                            rod(
                                m,
                                head,
                                head + edge * sign * 0.36,
                                0.095,
                                0.021,
                                [0.61, 0.65, 0.68],
                            );
                        }
                    }
                    Hammer => rod(
                        m,
                        head - edge * 0.17,
                        head + edge * 0.17,
                        0.105,
                        0.105,
                        WOOD,
                    ),
                    _ => rod(m, head + edge * 0.05, head - edge * 0.24, 0.048, 0.13, IRON),
                }
            }
        }
        hand
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn road_workers_remain_visible_across_speeds() {
        for speed in [1, 4, 12] {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            g.city.start_frontier().unwrap();
            g.city.edit(5747, 5762, Road);
            g.city.edit(5747 + SIDE, 5762 + 3 * SIDE, Homes);
            g.paused = false;
            g.speed = speed;
            let mut frames = 0;
            let mut first = None;
            for _ in 0..(720 * 60 / speed) {
                g.tick(1. / 60.);
                if let Some((_, a)) = jobs(&g).find(|(_, a)| a.action == Pick) {
                    first.get_or_insert(a.feet);
                    frames += 1;
                    if frames * speed >= 24 * 60 {
                        assert!(a.feet.distance(first.unwrap()) > 0.25);
                        break;
                    }
                } else if frames > 0 {
                    break;
                }
            }
            assert!(frames * speed >= 24 * 60, "{frames} frames at {speed}x");
        }
    }

    #[test]
    fn worksite_motion_tracks_live_assignments() {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.city.start_frontier().unwrap();
        g.city.edit(5747, 5762, Road);
        g.city.edit(5747 + SIDE, 5762 + 3 * SIDE, Homes);
        let mut seen = [false; 4];
        for _ in 0..7200 {
            g.city.step();
            if let Some(c) = &g.city.world.camp {
                for (&id, p) in &c.people {
                    let a = settler(&g, id).unwrap();
                    if p.duty == Duty::Water {
                        assert_eq!(a.action, Bucket);
                        seen[0] = true;
                    }
                    if p.duty == Duty::Unload && a.walking {
                        seen[1] = true;
                    }
                }
            }
            for (id, a) in jobs(&g) {
                let (&site, p) = g
                    .city
                    .world
                    .works
                    .as_ref()
                    .unwrap()
                    .sites
                    .iter()
                    .find(|(_, p)| p.workers.contains(&id))
                    .unwrap();
                if let Some(person) = g.city.world.camp.as_ref().and_then(|c| c.people.get(&id)) {
                    assert_eq!(person.duty, Duty::Build);
                    assert_eq!(a.feet, expedition_position(&g, id).unwrap().0);
                }
                if p.kind.road() {
                    assert!(a.feet.distance(point(site)) < 2.);
                    assert_eq!(a.action, Pick);
                    seen[2] = true;
                } else if p.kind == Homes && a.action == Hammer {
                    seen[3] = true;
                }
            }
            if seen.iter().all(|v| *v) {
                break;
            }
        }
        assert_eq!(seen, [true; 4]);
    }

    #[test]
    #[ignore = "requires native GPU"]
    fn capture_activities() -> Result<(), Box<dyn std::error::Error>> {
        let terrain = observer_content::read_terrain(
            &include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
            ))[..],
        )?;
        let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(
            if std::env::var_os("OBSERVER_ACTIVITY_SAVE").is_some() {
                "../target/activity-save-review"
            } else {
                "../target/activity-review"
            },
        );
        std::fs::create_dir_all(&out)?;
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.world.family_plots = true;
        city.start_residential_growth();
        city.start_frontier()?;
        city.edit(5747, 5762, Road);
        city.edit(5747 + SIDE, 5762 + 3 * SIDE, Homes);
        if let Some(path) = std::env::var_os("OBSERVER_ACTIVITY_SAVE") {
            city.restore(&std::fs::read(path)?)?;
        }
        let mut g = Meadow::from_city(city);
        g.size = (1280, 720);
        let color = gpu.texture(1280, 720, false);
        let depth = gpu.texture(1280, 720, true);
        let mut captured = std::collections::BTreeSet::new();
        for _ in 0..7200 {
            g.city.step();
            let mut subjects = Vec::new();
            if let Some(c) = &g.city.world.camp {
                for id in c.people.keys() {
                    let a = settler(&g, *id).unwrap();
                    if a.action == Bucket && a.loaded {
                        subjects.push(("water", a.feet));
                    }
                    if a.action == Crate {
                        subjects.push(("unload", point(c.site) + V::X * 2.));
                    }
                }
            }
            for (_, a) in jobs(&g) {
                let at = a.feet + V::Y * height(a.layer);
                match a.action {
                    Pick if g.city.world.ticks % 30 == 2 => subjects.push(("road", at)),
                    Hammer
                        if g.city
                            .world
                            .lots
                            .values()
                            .any(|l| l.kind == Homes && l.progress >= 2 && !l.built()) =>
                    {
                        subjects.push((
                            match a.layer {
                                1 => "mine",
                                2 => "canopy",
                                _ => "house",
                            },
                            at,
                        ))
                    }
                    Log => subjects.push(("timber", at)),
                    _ => {}
                }
            }
            for (name, pos) in subjects {
                if !captured.insert(name) {
                    continue;
                }
                g.layer = if pos.y < -4. {
                    1
                } else if pos.y > 4. {
                    2
                } else {
                    0
                };
                g.flight.y = height(g.layer);
                g.flight.goal = g.flight.y;
                g.camera.target = V::new(pos.x, 1.1, pos.z);
                g.camera.radius = if name == "water" || name == "unload" {
                    8.
                } else {
                    5.
                };
                g.camera.yaw = if name == "house" { 2.6 } else { 0.48 };
                g.camera.pitch = if g.layer == 1 { 1.18 } else { 0.59 };
                g.refresh();
                g.render(&mut gpu, 1280, 720);
                gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
                gpu.save_frame(&color, &out, name)?;
            }
            if captured.len() >= 5
                && (captured.contains("house")
                    || captured.contains("mine") && captured.contains("canopy"))
            {
                break;
            }
        }
        println!("{captured:?}");
        assert!(captured.len() >= 5);
        Ok(())
    }
}
