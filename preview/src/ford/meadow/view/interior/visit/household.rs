//! Resolve the actual occupants of one exposed property together. A place is
//! claimed once in stable resident order. Refocusing the camera cannot reshuffle
//! the family and there are no reservations to leak into another day or save.
use super::*;
use route::Floor;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Place {
    access: V,
    at: V,
    facing: V,
    activity: &'static str,
    seated: bool,
}
impl Place {
    fn standing(at: V, facing: V, activity: &'static str) -> Self {
        Self {
            access: at,
            at,
            facing,
            activity,
            seated: false,
        }
    }
    fn sleep(self) -> bool {
        self.at != self.access
    }
}

#[derive(Clone, Copy)]
struct Occupant {
    id: u64,
    bed: Option<usize>,
    action: &'static str,
    previous: &'static str,
}

// Reserve a pair together before allocating general household activity.
// Keep the adult beside the dependent, including near the child's own bed.
fn reserve_care(
    plan: &home::Plan,
    floor: &Floor,
    people: &[Occupant],
    previous: bool,
    taken: &mut BTreeMap<u64, Place>,
) {
    let task = |p: &Occupant| if previous { p.previous } else { p.action };
    let Some(adult) = people.iter().find(|p| {
        matches!(
            task(p),
            "Feeding a child"
                | "Helping a child wash"
                | "Playing with a child"
                | "Settling a child"
        )
    }) else {
        return;
    };
    let Some(child) = people.iter().find(|p| {
        matches!(
            task(p),
            "Eating with help" | "Washing with help" | "Playing together" | "Getting ready for bed"
        )
    }) else {
        return;
    };
    let first = match task(child) {
        "Washing with help" => plan.wash,
        "Eating with help" => plan.table,
        "Getting ready for bed" => child
            .bed
            .and_then(|b| plan.bed_approach.get(b))
            .copied()
            .unwrap_or(plan.idle),
        _ => plan.companion,
    };
    let passable = |pos: V| {
        if plan.stairs.is_some() && pos.y > 0.5 {
            pos.x.abs() < plan.half.x - 0.147 && (pos.z + plan.half.z - 0.992).abs() < 0.01
        } else {
            floor.free(pos)
        }
    };
    let free =
        |pos: V| passable(pos) && taken.values().all(|other| other.at.distance(pos) >= 0.225);
    for at in [first, plan.idle, plan.table] {
        if !free(at) {
            continue;
        }
        let nearby = if at == plan.table {
            plan.table2
        } else {
            at + V::X * 0.27
        };
        for helper in [nearby, at - V::X * 0.27, at + V::Z * 0.27, at - V::Z * 0.27] {
            if free(helper) && passable(at.lerp(helper, 0.5)) {
                let face = (helper - at).normalize();
                taken.insert(child.id, Place::standing(at, face, task(child)));
                taken.insert(adult.id, Place::standing(helper, -face, task(adult)));
                return;
            }
        }
    }
}

fn assign(
    plan: &home::Plan,
    floor: &Floor,
    people: &[Occupant],
    previous: bool,
) -> BTreeMap<u64, Place> {
    let mut taken = BTreeMap::<u64, Place>::new();
    for person in people {
        let action = if previous {
            person.previous
        } else {
            person.action
        };
        let Some(slot) = person
            .bed
            .filter(|_| matches!(action, "Sleeping" | "Recovering"))
        else {
            continue;
        };
        if let Some((&at, &access)) = plan.beds.get(slot).zip(plan.bed_approach.get(slot)) {
            taken.insert(
                person.id,
                Place {
                    access,
                    at,
                    facing: V::Z,
                    activity: action,
                    seated: false,
                },
            );
        }
    }
    reserve_care(plan, floor, people, previous, &mut taken);
    for person in people {
        if taken.contains_key(&person.id) {
            continue;
        }
        let action = if previous {
            person.previous
        } else {
            person.action
        };
        if action == "Fetching supplies" {
            if let Some(at) = plan
                .supplies()
                .filter(|&p| taken.values().all(|other| other.at.distance(p) >= 0.225))
            {
                taken.insert(person.id, Place::standing(at, V::X, action));
                continue;
            }
        }
        if plan.storeys > 1 {
            let upper = plan.storeys - 1;
            let preferred = match action {
                "Reading" => upper,
                "Tidying up" => upper.div_ceil(2),
                _ => person
                    .bed
                    .filter(|&slot| slot < plan.beds.len())
                    .map_or(1, |slot| plan.bed_level(slot)),
            };
            // Reserve the nearest spare station when siblings wash together.
            let station = (0..upper)
                .filter_map(|offset| plan.upstairs(1 + (preferred - 1 + offset) % upper, action))
                .find(|(p, _)| taken.values().all(|other| other.at.distance(*p) >= 0.225));
            if let Some((at, face)) = station {
                let mut place = Place::standing(at, face, action);
                place.seated = action == "Reading";
                taken.insert(person.id, place);
                continue;
            }
        }
        let (wanted, look) = match action {
            "Cooking" => (plan.hearth, V::Z),
            "Washing" => (plan.wash, V::Z),
            "Eating breakfast" | "Eating lunch" | "Eating supper" => (plan.table, V::Z),
            "Reading" => (
                plan.chair,
                if plan.chair == plan.table { V::Z } else { V::X },
            ),
            "Tidying up" if plan.stairs.is_some() => {
                (V::new(plan.half.x - 0.373, 0., 0.434 - plan.half.z), -V::Z)
            }
            "Tidying up" => (plan.idle, V::X),
            "Visiting neighbors" | "Talking" => (
                plan.companion,
                if plan.half.x >= 2. && plan.half.z >= 2. {
                    V::X
                } else {
                    -V::X
                },
            ),
            _ => (plan.idle, V::X),
        };
        let available =
            |&p: &V| floor.free(p) && taken.values().all(|other| other.at.distance(p) >= 0.225);
        let alternate = if wanted == plan.table {
            plan.table2
        } else {
            plan.idle
        };
        let dining = action.starts_with("Eating");
        if let Some(at) = plan
            .seats()
            .filter(|_| dining)
            .chain([
                wanted,
                alternate,
                plan.companion,
                plan.idle,
                plan.chair,
                plan.table2,
                plan.table,
                plan.hearth,
                plan.wash,
                plan.door - V::Z * 0.15,
            ])
            .chain(plan.bed_approach.iter().copied().filter(|p| p.y == 0.))
            .find(available)
        {
            let face = if at == wanted {
                look
            } else if at == plan.table2 || at == plan.table {
                V::Z
            } else {
                (wanted - at).normalize_or_zero()
            };
            let activity = if at == wanted || action.starts_with("Eating") || action == "Talking" {
                action
            } else {
                "Waiting"
            };
            let activity = if dining && !plan.seats().any(|p| p == at) {
                "Waiting"
            } else {
                activity
            };
            taken.insert(person.id, Place::standing(at, face, activity));
        } else if let Some(at) = waiting_place(plan, floor, &taken) {
            taken.insert(
                person.id,
                Place::standing(at, (wanted - at).normalize_or_zero(), "Waiting"),
            );
        }
    }
    for place in taken.values_mut() {
        if plan.seats().any(|seat| seat == place.at) {
            place.seated = true;
            if !matches!(place.activity, "Eating with help" | "Feeding a child") {
                place.facing = if place.at.z > plan.table.z + 0.3 {
                    -V::Z
                } else {
                    V::Z
                };
            }
        }
    }
    taken
}
// The kitchen cannot seat every large family in one sitting. Keep anyone
// waiting visible on a free patch of floor, including on the upper landings.
fn waiting_place(plan: &home::Plan, floor: &Floor, taken: &BTreeMap<u64, Place>) -> Option<V> {
    let free = |p: V| taken.values().all(|other| other.at.distance(p) >= 0.235);
    let (w, d) = (plan.half.x, plan.half.z);
    for row in 0..(2. * d / 0.27) as usize {
        let z = d - 0.37 - 0.27 * row as f32;
        for col in 0..(2. * w / 0.27) as usize {
            let x = (w - 0.22 - 0.27 * (col / 2) as f32) * if col % 2 == 0 { 1. } else { -1. };
            let p = V::new(x, 0., z);
            if x.abs() > 0.23 && floor.free(p) && free(p) {
                return Some(p);
            }
        }
    }
    plan.bed_approach
        .iter()
        .copied()
        .find(|&p| p.y > 0. && free(p))
}

fn sitting_order(occupants: &mut [Occupant], minute: u16, previous: bool, plan: &home::Plan) {
    let seats = plan.seats().count();
    // Rotate a whole sitting at a time so large households can all eat.
    let label = |p: &Occupant| if previous { p.previous } else { p.action };
    occupants.sort_by_key(|p| match label(p) {
        s if s.starts_with("Eating") => 0,
        "Cooking" => 1,
        "Washing" => 2,
        "Fetching supplies" => 3,
        "Reading" => 4,
        _ => 5,
    });
    let diners = occupants
        .iter()
        .take_while(|p| label(p).starts_with("Eating"))
        .count();
    if diners > seats {
        occupants[..diners].rotate_left(usize::from(minute / 12) * seats % diners);
    }
    // Equipment turns use the town clock. Reloading a game or leaving a
    // room never resets the order, and absent workers release their slot.
    for queue in occupants[diners..].chunk_by_mut(|a, b| label(a) == label(b)) {
        // Each storey provides its own wash station and study desk.
        // Preserve stable places unless somebody actually needs a turn.
        let stations = match label(&queue[0]) {
            "Washing" | "Reading" => plan.storeys.max(1),
            "Cooking" | "Fetching supplies" => 1,
            _ => continue,
        };
        if queue.len() > stations {
            queue.sort_unstable_by_key(|p| p.id);
            let next = usize::from(minute / 6) * stations % queue.len();
            queue.rotate_left(next);
        }
    }
}

// Ground routes still use the obstacle solver. The upper landing and
// foot aisle are straight, and the descent retraces the ascent.
fn walk_between(
    floor: &Floor,
    stairs: Option<gallery::Stairs>,
    a: V,
    b: V,
    t: f32,
) -> Option<(V, V)> {
    let Some(stair) = stairs else {
        return floor.walk(a, b, t);
    };
    if a.y > b.y {
        return walk_between(floor, stairs, b, a, 1. - t).map(|(p, d)| (p, -d));
    }
    if a.y < -0.5 {
        if b.y < -0.5 {
            return Some((a.lerp(b, t), (b - a).normalize_or_zero()));
        }
        // Approach the flight along the clear central cellar aisle. Once on
        // the landing the ordinary floor solver takes over, including any
        // further climbs to a bedroom or wash station.
        let rise = gallery::Stairs::RISE;
        let landing = stair.top() - V::Y * rise;
        let run = a.x;
        let climb = 1f32.hypot(rise);
        let lip = -1. - landing.x;
        let below = run + climb + lip;
        let above = landing.distance(b) + b.y * 3.;
        let travel = t * (below + above);
        if travel < run {
            return Some((a - V::X * travel, -V::X));
        }
        if travel < run + climb {
            let f = (travel - run) / climb;
            return Some((V::new(-f, (f - 1.) * rise, a.z), -V::X));
        }
        if travel < below || above < 0.0001 {
            return Some((landing + V::X * (below - travel), -V::X));
        }
        return walk_between(
            floor,
            stairs,
            landing,
            b,
            ((travel - below) / above).clamp(0., 1.),
        );
    }
    if b.y < 0.5 {
        return floor.walk(a, b, t);
    }
    let rise = gallery::Stairs::RISE;
    let first = (a.y / rise).round() as usize;
    let last = (b.y / rise).round() as usize;
    let spine = 0.32;
    let aisle = stair.passage().z;
    // Each upper floor has an unobstructed north-south passage to the
    // right of the stairwell. Stay on that side until the cross aisle.
    let corner = |p: V| V::new(spine, p.y, p.z);
    let mut path = Vec::with_capacity(24);
    let mut approach = 0.;
    if first == 0 {
        approach = a.distance(stair.bottom());
    } else if first == last && (a.z - b.z).abs() < 0.001 {
        path.push(a);
    } else {
        path.extend([a, corner(a)]);
    }
    for level in first..last {
        let offset = V::Y * (level as f32 * rise);
        let start = stair.bottom() + offset;
        let top = stair.top() + offset;
        if level > 0 {
            path.push(corner(start));
        }
        path.extend([
            start,
            V::new(0., start.y, start.z),
            V::new(-1., top.y, top.z),
            top,
            stair.passage() + offset,
        ]);
        if level + 1 < last {
            path.push(V::new(spine, top.y, aisle));
        }
    }
    if first != last && (b.z - aisle).abs() > 0.001 {
        path.push(V::new(spine, b.y, aisle));
    }
    if (first == last && (a.z - b.z).abs() > 0.001)
        || (first != last && (b.z - aisle).abs() > 0.001)
    {
        path.push(corner(b));
    }
    path.push(b);
    let length = path.windows(2).map(|v| v[0].distance(v[1])).sum::<f32>();
    let mut travel = (length + approach) * t;
    if travel < approach {
        return floor.walk(a, stair.bottom(), travel / approach);
    }
    travel -= approach;
    let mut face = V::Z;
    for pair in path.windows(2) {
        let delta = pair[1] - pair[0];
        let len = delta.length();
        if len < 0.00001 {
            continue;
        }
        face = V::new(delta.x, 0., delta.z).normalize_or_zero();
        if travel <= len {
            return Some((pair[0].lerp(pair[1], travel / len), face));
        }
        travel -= len;
    }
    Some((b, face))
}

pub(in crate::ford::meadow::view) struct Household {
    center: V,
    front: V,
    side: V,
    entry: V,
    stairs: Option<gallery::Stairs>,
    floor: Floor,
    now: BTreeMap<u64, Place>,
    before: BTreeMap<u64, Place>,
}
impl Household {
    pub(in crate::ford::meadow::view) fn new(g: &Meadow, layer: Id) -> Option<Self> {
        let (site, _) = interior_key(g)?;
        if floor(site) != layer || g.city.world.lots.get(&site)?.kind != Homes {
            return None;
        }
        let (_, center, front, side) = layout(g, site)?;
        let plan = home::plan(g, site);
        let floor = Floor::new(plan.half, &plan.obstacles);
        let door = g.city.door(site)?;
        let mut residents = Vec::new();
        let order = g.city.sleeping_order(site);
        let minute = (g.city.minute() + 1438) % 1440;
        for (&id, r) in &g.city.world.economy.residents {
            let bed = if r.home == site {
                order.iter().position(|&key| key == id)
            } else {
                None
            };
            let watched = g.visit.filter(|v| v.person == id && v.site == site);
            if watched.is_none()
                && (r.at != door
                    || r.next != door
                    || r.blocked
                    || g.city.evacuating(id)
                    || r.target.unwrap_or(r.home) != site
                    || g.city.is_guard(id)
                    || !matches!(
                        g.city.activity(id),
                        "At home" | "Sleeping" | "Visiting neighbors" | "Recovering"
                    ))
            {
                continue;
            }
            let action = watched.map_or_else(|| g.city.daily_action(id), |v| v.action);
            let previous = if bed.is_some() && matches!(g.city.activity(id), "At home" | "Sleeping")
            {
                g.city.daily_action_at(id, minute)
            } else {
                action
            };
            // Quiet crafts share the reading desk and its reservation queue.
            let station = |action| match action {
                "Sketching a town map"
                | "Tracing stone inlays"
                | "Pressing leaves"
                | "Drawing clockwork"
                | "Exchanging recipes"
                | "Charting constellations"
                | "Drawing knot patterns"
                | "Folding paper lanterns" => "Reading",
                _ => action,
            };
            residents.push(Occupant {
                id,
                bed,
                action: station(action),
                previous: station(previous),
            });
        }
        let current = g.city.minute();
        let mut preceding = residents.clone();
        let (first, last) = (current, minute);
        sitting_order(&mut residents, first, false, &plan);
        let now = assign(&plan, &floor, &residents, false);
        let before = if residents.iter().any(|x| x.action != x.previous) || first / 6 != last / 6 {
            sitting_order(&mut preceding, last, true, &plan);
            assign(&plan, &floor, &preceding, true)
        } else {
            BTreeMap::new()
        };
        Some(Self {
            center,
            front,
            side,
            entry: plan.door - V::Z * 0.15,
            stairs: plan.stairs,
            floor,
            now,
            before,
        })
    }
    pub(in crate::ford::meadow::view) fn contains(&self, id: u64) -> bool {
        self.now.contains_key(&id)
    }
    fn rotate(&self, p: V) -> V {
        self.side * p.x + self.front * p.z + V::Y * p.y
    }
    pub(in crate::ford::meadow::view) fn pose(
        &self,
        g: &Meadow,
        id: u64,
        feet: &mut V,
        dir: &mut V,
    ) -> Option<Pose> {
        let &target = self.now.get(&id)?;
        let visitor = g.visit.filter(|v| v.person == id);
        let progress = visitor.map_or(1., |v| v.progress);
        let leaving = visitor.is_some_and(|v| v.leaving);
        let approach = (progress / 0.46).clamp(0., 1.);
        if approach < 1. {
            *dir = if leaving { self.front } else { -self.front };
            approach_step(
                feet,
                self.center + self.rotate(self.entry),
                self.front,
                approach,
            );
            return Some(Pose {
                moving: true,
                ..Pose::default()
            });
        }
        let (prior, t) = if progress < 1. {
            (
                Place::standing(self.entry, -V::Z, "Entering"),
                (progress - 0.46) / 0.54,
            )
        } else {
            (
                self.before.get(&id).copied().unwrap_or(target),
                g.clock.clamp(0., 1.),
            )
        };
        let mut at = target.at;
        let mut look = target.facing;
        let mut sleep = if target.sleep() { 1. } else { 0. };
        let mut sit = if target.seated { 1. } else { 0. };
        let mut moving = false;
        let mut action = target.activity;
        if prior.at != target.at && t < 1. {
            sit = 0.;
            let start = if prior.sleep() || prior.seated {
                0.2
            } else {
                0.
            };
            let finish = if target.sleep() || target.seated {
                0.8
            } else {
                1.
            };
            if t < start {
                let blend = 1. - smooth(t / start);
                if prior.seated {
                    sit = blend;
                    sleep = 0.;
                } else {
                    sleep = blend;
                }
                action = prior.activity;
                at = prior.access.lerp(prior.at, blend);
                look = prior.facing;
            } else if t >= finish {
                let blend = smooth((t - finish) / (1. - finish));
                if target.seated {
                    sit = blend;
                    sleep = 0.;
                } else {
                    sleep = blend;
                }
                at = target.access.lerp(target.at, blend);
            } else {
                sleep = 0.;
                let fraction = (t - start) / (finish - start);
                if let Some((position, direction)) = walk_between(
                    &self.floor,
                    self.stairs,
                    prior.access,
                    target.access,
                    fraction,
                ) {
                    at = position;
                    moving = true;
                    look = if leaving { -direction } else { direction };
                } else {
                    at = prior.access;
                    action = "Waiting";
                }
            }
        }
        *feet = self.center + self.rotate(at);
        *dir = self.rotate(look);
        let mut pose = gesture(Homes, action, g.time() + noise(id as u32), moving, sleep);
        pose.sit = sit;
        pose.seat_top = 0.16;
        Some(pose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetch_supplies_climbs_from_cellar_to_kitchen_and_back() {
        for width in 2..=5 {
            for depth in 2..=5 {
                let mut plan = home::Plan::new(home::footprint(width as f32, depth as f32).half, 6);
                plan.cellar = true;
                plan.add_gallery();
                plan.arrange_storeys(4);
                let floor = Floor::new(plan.half, &plan.obstacles);
                let resident = Occupant {
                    id: 1,
                    bed: Some(2),
                    action: "Fetching supplies",
                    previous: "Cooking",
                };
                let bench = assign(&plan, &floor, &[resident], false)[&1];
                assert_eq!(bench.at, plan.supplies().unwrap());
                assert!(bench.at.y < -0.8);
                let stove = assign(&plan, &floor, &[resident], true)[&1].at;
                assert_eq!(stove, plan.hearth);
                for target in [stove, plan.bed_approach[2], plan.door - V::Z * 0.15] {
                    let mut prev = bench.at;
                    for i in 0..=400 {
                        let t = i as f32 / 400.;
                        let (p, _) =
                            walk_between(&floor, plan.stairs, bench.at, target, t).unwrap();
                        let (q, _) =
                            walk_between(&floor, plan.stairs, target, bench.at, 1. - t).unwrap();
                        assert!(p.distance(q) < 0.001 && p.distance(prev) < 0.15);
                        if p.y < -0.001 && p.y > bench.at.y + 0.001 {
                            assert!((p.z - bench.at.z).abs() < 0.001);
                            assert!((p.y - bench.at.y * (1. + p.x)).abs() < 0.001);
                        }
                        prev = p;
                    }
                    assert!(prev.distance(target) < 0.001);
                }
            }
        }
    }

    #[test]
    fn equipment_turns_are_exclusive_and_interruptible() {
        let plan = home::Plan::new(V::new(1.38, 0., 1.49), 4);
        let floor = Floor::new(plan.half, &plan.obstacles);
        let mut people = [1, 2, 3].map(|id| Occupant {
            id,
            bed: None,
            action: "Washing",
            previous: "Washing",
        });
        for turn in 0..3 {
            sitting_order(&mut people, turn * 6, false, &plan);
            let slots = assign(&plan, &floor, &people, false);
            assert_eq!(slots[&(u64::from(turn) + 1)].at, plan.wash);
            assert_eq!(
                slots.values().filter(|p| p.activity == "Washing").count(),
                1
            );
        }
        let mut present = [people[1], people[2]];
        sitting_order(&mut present, 12, false, &plan);
        let slots = assign(&plan, &floor, &present, false);
        assert_eq!(slots[&1].at, plan.wash);
        assert!(!slots.contains_key(&3));
    }

    #[test]
    fn full_storeys_link_every_station_and_keep_walkers_out_of_the_void() {
        for size in [2., 3., 4., 5.] {
            for levels in 2..=4 {
                let mut s = home::Plan::new(home::footprint(size, size).half, 6);
                s.add_gallery();
                s.arrange_storeys(levels);
                let stair = s.stairs.unwrap();
                let floor = Floor::new(s.half, &s.obstacles);
                let mut start = s.door - V::Z * 0.15;
                for action in ["Reading", "Washing", "Tidying up"] {
                    let person = Occupant {
                        id: 1,
                        bed: Some(0),
                        action,
                        previous: "Sleeping",
                    };
                    let target = assign(&s, &floor, &[person], false)[&1];
                    assert_eq!(target.activity, action);
                    assert_eq!(target.seated, action == "Reading");
                    assert!(target.at.y > 0.5);
                    let mut prev = start;
                    for i in 0..=320 {
                        let t = i as f32 / 320.;
                        let (p, _) = walk_between(&floor, s.stairs, start, target.at, t).unwrap();
                        let (q, _) =
                            walk_between(&floor, s.stairs, target.at, start, 1. - t).unwrap();
                        assert!(p.distance(q) < 0.001 && p.distance(prev) < 0.14);
                        let y = p.y / gallery::Stairs::RISE;
                        if (y - y.round()).abs() > 0.001 {
                            assert!((p.z - stair.bottom().z).abs() < 0.001);
                            assert!((y.fract() + p.x).abs() < 0.001);
                        } else if y > 0.5 && (p.z - stair.bottom().z).abs() < 0.2 {
                            assert!(p.x <= -0.998 || p.x >= -0.002);
                        }
                        prev = p;
                    }
                    assert!(prev.distance(target.at) < 0.001);
                    start = target.at;
                }
            }
        }
    }

    #[test]
    fn gallery_stairs_connect_every_bed_both_ways() {
        for w in [2., 3., 4., 5.] {
            for d in [2., 3., 4., 5.] {
                let mut plan = home::Plan::new(home::footprint(w, d).half, 6);
                plan.add_gallery();
                let floor = Floor::new(plan.half, &plan.obstacles);
                let stair = plan.stairs.unwrap();
                let mut mesh = Mesh::default();
                let room = Room::new(V::ZERO, V::ONE, Homes, 0);
                home::furnish(&mut mesh, room, V::ZERO, 23, &plan);
                assert!(mesh.0.iter().any(|v| v[1] > 1. && v[2] < 0.));
                assert!(mesh.0.iter().all(|v| v.iter().all(|f| f.is_finite())));
                for (i, &bed) in plan.bed_approach.iter().enumerate() {
                    assert!((plan.beds[i].y - bed.y - 0.255).abs() < 0.001);
                    let start = plan.door - V::Z * 0.15;
                    let mut previous = start;
                    for tick in 0..=120 {
                        let t = tick as f32 / 120.;
                        let (p, dir) = walk_between(&floor, plan.stairs, start, bed, t).unwrap();
                        let (back, _) =
                            walk_between(&floor, plan.stairs, bed, start, 1. - t).unwrap();
                        assert!(p.distance(back) < 0.001 && dir.is_finite());
                        assert!(p.y >= previous.y - 0.0001 && p.distance(previous) < 0.12);
                        if p.y > 0.001 && p.y < 0.835 {
                            assert!((p.z - stair.bottom().z).abs() < 0.001);
                            assert!((-1.0..0.).contains(&p.x));
                        }
                        previous = p;
                    }
                    assert!(previous.distance(bed) < 0.001);
                }
                for at in plan
                    .seats()
                    .chain([plan.hearth, plan.wash, plan.idle, plan.companion])
                {
                    assert!(
                        floor.walk(at, stair.bottom(), 0.5).is_some(),
                        "{w}x{d} {at:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn expanded_households_keep_every_sleeper_and_rotate_whole_sittings() {
        for (side, levels, n) in [(2., 4, 23), (3., 3, 15), (4., 4, 30), (5., 4, 38)] {
            let mut plan = home::Plan::new(home::footprint(side, side).half, n);
            plan.add_gallery();
            plan.arrange_storeys(levels);
            let floor = Floor::new(plan.half, &plan.obstacles);
            let seats = plan.seats().count();
            let mut seated = std::collections::BTreeSet::new();
            let mut people = (0..n)
                .map(|i| Occupant {
                    id: i as u64,
                    bed: Some(i),
                    action: "Eating supper",
                    previous: "Sleeping",
                })
                .collect::<Vec<_>>();
            let beds = assign(&plan, &floor, &people, true);
            assert_eq!(beds.len(), n);
            for (i, place) in beds.values().enumerate() {
                assert!(place.sleep());
                assert!(beds
                    .values()
                    .take(i)
                    .all(|other| place.at.distance(other.at) > 0.35));
                assert!(walk_between(&floor, plan.stairs, plan.table, place.access, 0.6).is_some());
            }
            for round in 0..n.div_ceil(seats) {
                people.sort_by_key(|p| p.id);
                sitting_order(&mut people, round as u16 * 12, false, &plan);
                let meal = assign(&plan, &floor, &people, false);
                assert_eq!(meal.len(), n, "{side}x{side}");
                assert_eq!(meal.values().filter(|p| p.seated).count(), seats);
                for (&key, place) in &meal {
                    if place.seated {
                        seated.insert(key);
                    } else {
                        assert_eq!(place.activity, "Waiting");
                    }
                    assert!(
                        walk_between(&floor, plan.stairs, place.access, beds[&key].access, 0.5)
                            .is_some(),
                        "{side} {place_at:?}",
                        place_at = place.at
                    );
                }
            }
            assert_eq!(seated.len(), n);
        }
    }
    #[test]
    fn family_diners_rotate_through_both_stools() {
        let mut seated = std::collections::BTreeSet::new();
        let plan = home::Plan::new(home::footprint(1., 2.).half, 6);
        let floor = Floor::new(plan.half, &plan.obstacles);
        for minute in [732, 744, 756] {
            let mut people: Vec<_> = (0..6)
                .map(|i| Occupant {
                    id: i,
                    bed: Some(i as usize),
                    action: "Eating lunch",
                    previous: "Reading",
                })
                .collect();
            sitting_order(&mut people, minute, false, &plan);
            let places = assign(&plan, &floor, &people, false);
            let at_table = places.iter().filter(|(_, p)| p.seated).collect::<Vec<_>>();
            assert_eq!(at_table.len(), 2);
            for (&id, place) in at_table {
                assert_eq!(place.facing, V::Z);
                seated.insert(id);
            }
            let readers = assign(&plan, &floor, &people, true);
            assert!(readers
                .values()
                .any(|p| p.seated && p.activity == "Reading" && p.facing == V::Z));
        }
        assert_eq!(seated.len(), 6);
    }
    #[test]
    fn a_real_pair_uses_adjacent_places() {
        for w in 1..=3 {
            for d in 1..=3 {
                let plan = home::Plan::new(home::footprint(w as f32, d as f32).half, 6);
                let floor = Floor::new(plan.half, &plan.obstacles);
                for (adult, child) in [
                    ("Feeding a child", "Eating with help"),
                    ("Settling a child", "Getting ready for bed"),
                    ("Helping a child wash", "Washing with help"),
                    ("Playing with a child", "Playing together"),
                ] {
                    let people = [
                        Occupant {
                            id: 1,
                            bed: Some(0),
                            action: "Reading",
                            previous: "Talking",
                        },
                        Occupant {
                            id: 2,
                            bed: Some(1),
                            action: adult,
                            previous: "Reading",
                        },
                        Occupant {
                            id: 3,
                            bed: Some(2),
                            action: child,
                            previous: "Playing",
                        },
                    ];
                    let places = assign(&plan, &floor, &people, false);
                    let a = places[&2];
                    let b = places[&3];
                    assert_eq!((a.activity, b.activity), (adult, child));
                    assert!((0.22..0.32).contains(&a.at.distance(b.at)));
                    assert!(a.facing.dot(b.facing) < -0.99);
                    assert!(floor.walk(a.at, b.at, 0.5).is_some());
                }
            }
        }
    }

    #[test]
    fn every_bed_and_station_reachable_for_all_home_sizes() {
        for w in 1..=4 {
            for d in 1..=5 {
                for n in 1..=6 {
                    let plan = home::Plan::new(home::footprint(w as f32, d as f32).half, n);
                    let floor = Floor::new(plan.half, &plan.obstacles);
                    let entry = plan.door - V::Z * 0.15;
                    for target in plan.bed_approach.iter().copied().chain([
                        plan.hearth,
                        plan.wash,
                        plan.idle,
                        plan.table,
                        plan.table2,
                        plan.chair,
                        plan.companion,
                    ]) {
                        assert!(
                            can_walk(plan.half, &plan.obstacles, entry, target),
                            "blocked {w}×{d}, {n}, {target:?}"
                        );
                    }
                    let mut people: Vec<_> = (0..n)
                        .map(|i| Occupant {
                            id: i as u64,
                            bed: Some(i),
                            action: "Sleeping",
                            previous: "Eating supper",
                        })
                        .collect();
                    let beds = assign(&plan, &floor, &people, false);
                    assert_eq!(beds.len(), n);
                    let dinner = assign(&plan, &floor, &people, true);
                    assert_eq!(dinner.len(), n, "{w}×{d}, {n}");
                    for (&id, p) in &dinner {
                        if w >= 2 && d >= 2 {
                            assert!(p.seated, "{w}x{d}, {n}");
                        }
                        assert!(dinner
                            .iter()
                            .all(|(&other, q)| id == other || p.at.distance(q.at) >= 0.225));
                        assert!(floor.walk(p.access, beds[&id].access, 0.5).is_some());
                    }
                    people.remove(0);
                    let later = assign(&plan, &floor, &people, false);
                    assert!(later.iter().all(|(id, p)| p.at == beds[id].at));
                }
            }
        }
    }

    #[test]
    fn household_shares_one_room_without_duplicate_walkers() {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        let road = tile(42, 44).unwrap();
        g.city.edit(road, road + 16, Road);
        g.city.edit(road + SIDE, road + 3 * SIDE + 16, Homes);
        for _ in 0..80 {
            g.city.step();
        }
        let residents = &mut g.city.world.economy.residents;
        let (&first, subject) = residents.iter().next().unwrap();
        let site = subject.home;
        let door = g.city.world.plots[&site].front;
        let ids: Vec<_> = residents.keys().take(3).copied().collect();
        assert!(ids.len() >= 2);
        for id in &ids {
            let r = residents.get_mut(id).unwrap();
            r.home = site;
            r.at = door;
            r.next = door;
            r.target = None;
            r.blocked = false;
            r.leisure = false;
            r.shopping = false;
            r.basket = 0;
        }
        g.city.world.ticks = 480;
        g.paused = true;
        g.start_observing(first);
        g.update_visit(first, 0.);
        let occupied = Household::new(&g, 0).unwrap();
        for id in &ids {
            assert!(occupied.now[id].sleep());
        }
        world_people(&mut g);
        for id in &ids {
            assert_eq!(
                g.observation
                    .walkers
                    .borrow()
                    .iter()
                    .filter(|w| w.id == *id)
                    .count(),
                1
            );
        }
        let second = ids[1];
        g.start_observing(second);
        g.update_visit(second, 0.);
        let switched = Household::new(&g, 0).unwrap();
        assert!(ids
            .iter()
            .all(|id| occupied.now[id].at == switched.now[id].at));
    }
}
