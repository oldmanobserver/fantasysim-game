//! Shared measurements for the permanent ground, athletes and admissions.
//! Free a strip inside the existing lot, without scaling spectators or changing
//! the city's seating capacity. The street always faces local +Z.
use super::*;
use std::collections::BTreeMap;

pub(in crate::ford::meadow::view) fn court(k: Kind, p: V) -> V {
    if k == Kind::Stadium {
        return p;
    }
    if k == Arena {
        V::new(p.x * 0.945, p.y, p.z * 0.8 - 0.54)
    } else if k == Archery {
        V::new(p.x * 0.9, p.y, p.z * 0.75 - 0.45)
    } else {
        V::new(p.x * 0.89, p.y, p.z * 0.78 - 0.54)
    }
}

#[derive(Clone, Copy)]
struct Frame {
    center: V,
    front: V,
    right: V,
    kind: Kind,
}
pub(in crate::ford::meadow::view) fn coach_bay(g: &Meadow, site: Id) -> Option<(V, V)> {
    let frame = Frame::new(g, site)?;
    let bay = if frame.kind == Kind::Stadium {
        V::new(3.714, 0.094, 8.438)
    } else {
        V::new(1.01, 0.096, frame.kind.size() as f32 - 0.346)
    };
    Some((frame.world(bay), frame.right))
}
impl Frame {
    fn new(g: &Meadow, id: Id) -> Option<Self> {
        let site = g.city.world.services.sites.get(&id)?;
        let kind = site.kind;
        let mut center = point(id) + (V::X + V::Z) * (kind.size() as f32 - 1.);
        let delta = point(site.road?) - center;
        let front = if delta.x.abs() > delta.z.abs() {
            V::X * delta.x.signum()
        } else {
            V::Z * delta.z.signum()
        };
        center.y += homestead::level(g, &kind.cells(id)?);
        Some(Self {
            center,
            front,
            right: V::new(front.z, 0., -front.x),
            kind,
        })
    }
    fn world(self, p: V) -> V {
        self.center + self.right * p.x + V::Y * p.y + self.front * p.z
    }
    fn local(self, p: V) -> V {
        let d = p - self.center;
        V::new(d.dot(self.right), d.y, d.dot(self.front))
    }
    fn live(self, g: &Meadow, id: Id, m: &mut Mesh) {
        if self.kind == Kind::Stadium {
            let first = m.0.len();
            social::pro_match(m, g.time());
            for v in &mut m.0[first..] {
                let p = self.world(V::new(v[0], v[1], v[2]));
                v[..3].copy_from_slice(&p.to_array());
            }
            return;
        }
        let start = m.0.len();
        // Draw the fixture once, even when the first ticket holder is away.
        social::spectator(g, id, 0, Some(m));
        for vertex in &mut m.0[start..] {
            let p = V::new(vertex[0], vertex[1], vertex[2]);
            let local = if self.kind == Arena {
                p - self.center
            } else {
                self.local(p)
            };
            vertex[..3].copy_from_slice(&self.world(court(self.kind, local)).to_array());
        }
    }
}

#[derive(Clone, Copy)]
struct Pass {
    site: Id,
    seat: u32,
    arrival: Option<(u64, Id, f32)>,
}

#[derive(Default)]
pub(in crate::ford::meadow) struct Audience {
    passes: BTreeMap<u64, Pass>,
    frames: BTreeMap<Id, Frame>,
    tick: u64,
}

impl Audience {
    pub(in crate::ford::meadow) fn player(&self, site: Id, t: f32, slot: usize) -> Option<(V, V)> {
        let frame = self.frames.get(&site)?;
        let p = frame.world(court(
            frame.kind,
            social::athlete_position(frame.kind, t, slot)?,
        ));
        Some((
            p,
            ((frame.center - p) * V::new(1., 0., 1.)).normalize_or_zero(),
        ))
    }
    pub(in crate::ford::meadow::view) fn prepare(&mut self, g: &Meadow, m: Option<&mut Mesh>) {
        let now = g.city.world.ticks;
        if now < self.tick {
            self.passes.clear();
        }
        self.tick = now;
        self.frames.clear();
        let mut mesh = m;
        let players = g.city.active_players();
        for (&id, site) in &g.city.world.services.sites {
            if !site.kind.is_sport() || site.progress < 6 || floor(id) != 0 {
                continue;
            }
            if let Some(frame) = Frame::new(g, id) {
                if let Some(mesh) = mesh.as_deref_mut() {
                    let first = mesh.0.len();
                    let open = g.city.concessions_open(id);
                    if frame.kind == Kind::Stadium {
                        forecourt::market(mesh, open);
                        for &(ground, slot) in players.values() {
                            if ground == id {
                                forecourt::locker(mesh, slot);
                            }
                        }
                    } else {
                        plaza::counter_stock(mesh, frame.kind.size() as f32, open);
                    }
                    for v in &mut mesh.0[first..] {
                        let p = frame.world(V::new(v[0], v[1], v[2]));
                        v[..3].copy_from_slice(&p.to_array());
                    }
                    if g.city.fixture_live(id) {
                        frame.live(g, id, mesh);
                    }
                }
                self.frames.insert(id, frame);
            }
        }
        // Retain occupied tickets when a visitor with a lower ID arrives.
        self.passes.retain(|id, p| {
            if players.contains_key(id) {
                return false;
            }
            let Some(site) = g.city.world.services.sites.get(&p.site) else {
                return false;
            };
            self.frames.contains_key(&p.site)
                && ticket(site.kind, p.seat, site.grandstand).is_some()
                && g.city.world.economy.residents.get(id).is_some_and(|r| {
                    !r.blocked
                        && !g.city.riding(*id)
                        && r.leisure
                        && r.target == Some(p.site)
                        && r.at == r.next
                        && Some(r.at) == site.road
                })
        });
    }
    pub(in crate::ford::meadow::view) fn place(
        &mut self,
        g: &Meadow,
        site: Id,
        id: u64,
    ) -> Option<(V, V, bool)> {
        let resident = g.city.world.economy.residents.get(&id)?;
        if resident.blocked
            || g.city.riding(id)
            || !resident.leisure
            || resident.target != Some(site)
            || resident.at != resident.next
            || Some(resident.at) != g.city.door(site)
        {
            return None;
        }
        let frame = *self.frames.get(&site)?;
        let expanded = g.city.world.services.sites.get(&site)?.grandstand;
        let k = frame.kind;
        let pass = if let Some(p) = self.passes.get(&id) {
            *p
        } else {
            let seat = (0..k.capacity() * 3 / 2)
                .find(|&n| !self.passes.values().any(|p| p.site == site && p.seat == n))?;
            ticket(k, seat, expanded)?;
            let arrival = g.approach.get(&id).and_then(|&(from, to)| {
                (from != to && from < PLANE && Some(to) == g.city.door(site)).then(|| {
                    // Pace real arrivals through this gate in ticket order. A later
                    // frame may still have people waiting from the previous tick.
                    let delay = self
                        .passes
                        .values()
                        .filter(|p| p.site == site)
                        .filter_map(|p| p.arrival)
                        .map(|(tick, _, delay)| {
                            delay + 0.16 - self.tick.saturating_sub(tick) as f32
                        })
                        .fold(0.0, f32::max);
                    (self.tick, from, delay)
                })
            });
            let p = Pass {
                site,
                seat,
                arrival,
            };
            self.passes.insert(id, p);
            p
        };
        let target = court(k, ticket(k, pass.seat, expanded)?);
        if let Some((tick, from, delay)) = pass.arrival {
            let elapsed = self.tick.saturating_sub(tick) as f32 + g.clock;
            if elapsed - delay < if k == Kind::Stadium { 25. } else { 10. } {
                let at = g.city.door(site)?;
                let mut street = walking::sample(&g.city, id as u32, Some(from), at, at, 0.).0;
                street.y = point(at).y + g.relief.rise(street) + 0.016;
                let path = path(k, pass.seat, frame.local(street), target);
                if let Some((p, dir)) = sample(&path, (elapsed - delay).max(0.) * 2.24) {
                    return Some((
                        frame.world(p),
                        frame.right * dir.x + frame.front * dir.z,
                        true,
                    ));
                }
            }
            self.passes.get_mut(&id)?.arrival = None;
        }
        let focus = if k == Kind::Stadium {
            -V::Z * 2.
        } else {
            court(k, V::ZERO)
        };
        let delta = focus - target;
        Some((
            frame.world(target),
            frame.right * delta.x + frame.front * delta.z,
            false,
        ))
    }
}

fn sample(path: &[V], mut distance: f32) -> Option<(V, V)> {
    for segment in path.windows(2) {
        let d = segment[1] - segment[0];
        let length = d.length();
        if distance < length {
            return Some((
                segment[0] + d * (distance / length),
                V::new(d.x, 0., d.z).normalize_or_zero(),
            ));
        }
        distance -= length;
    }
    None
}

fn path(k: Kind, n: u32, start: V, target: V) -> Vec<V> {
    let r = k.size() as f32;
    let cross = r - 0.84;
    let side = if target.x < 0. { -1. } else { 1. };
    if k == Kind::Stadium {
        let mut route = vec![start, V::new(0., 0.08, r + 0.14)];
        route.extend(super::stadium::approach(n).expect("valid stadium ticket"));
        return route;
    }
    let mut route = vec![start, V::new(0., 0.08, r + 0.14), V::new(0., 0.099, cross)];
    if k == Archery {
        if n >= k.capacity() {
            route.push(V::new(side * 1.864, 0.099, cross));
            route.push(V::new(side * 1.864, target.y, -1.559));
            route.push(V::new(target.x, target.y, -1.559));
        } else {
            route.push(V::new(side * 1.32, 0.099, cross));
            route.push(V::new(side * 1.32, 0.34, 0.803));
            route.push(V::new(target.x, target.y, 0.803));
        }
    } else if k == Arena && n < k.capacity() {
        route.push(V::new(side * 2.56, 0.099, cross));
        route.push(V::new(side * 2.56, 0.1, 1.791));
        route.push(V::new(side * 2.56, 1.135, -0.54));
        let p = ticket(k, n, false).unwrap();
        let angle = p.z.atan2(p.x.abs());
        for i in 0..=10 {
            let (s, c) = (angle * i as f32 / 10.).sin_cos();
            let radius = p.x.hypot(p.z);
            route.push(court(k, V::new(side * c * radius, p.y, s * radius)));
        }
    } else {
        let z = if target.z > -0.54 { 1. } else { -1. };
        let upper = n >= k.capacity();
        let x = side * if upper { 2.727 } else { 2.485 };
        route.push(V::new(side * 2.91, 0.099, cross));
        route.push(V::new(side * 2.91, 0.099, -0.54));
        route.push(V::new(x, 0.099, -0.54));
        if upper {
            route.push(V::new(x, Gallery::new(k).height, -0.54 + z * 2.008));
        } else {
            route.push(V::new(x, 0.34, -0.54 + z * 1.47));
        }
        route.push(V::new(x, target.y, target.z));
    }
    route.push(target);
    route
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_and_grandstand_paths_fit_all_ticketed_places() {
        for k in services::SPORTS {
            let radius = k.size() as f32;
            for expanded in [false, true] {
                let mut mesh = Mesh::default();
                finish(&mut mesh, k, expanded);
                for v in &mesh.0 {
                    assert!(
                        v[0].abs().max(v[2].abs()) <= radius && v.iter().all(|c| c.is_finite()),
                        "{k:?} {v:?}"
                    );
                }
                let mut occupied = Vec::<V>::new();
                for n in 0..k.capacity() * if expanded { 3 } else { 2 } / 2 {
                    let target = court(k, ticket(k, n, expanded).unwrap());
                    assert!(
                        occupied.iter().all(|p| p.distance(target) > 0.23),
                        "{k:?} {n}"
                    );
                    occupied.push(target);
                    let start = V::new(0.61, 0., radius + 1.);
                    let track = path(k, n, start, target);
                    assert_eq!(track[0], start);
                    assert_eq!(*track.last().unwrap(), target);
                    assert!(track[2..]
                        .iter()
                        .all(|p| p.x.abs().max(p.z.abs()) <= radius));
                    let length = track.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
                    assert!(length < 21.);
                    let mut prev = start;
                    for i in 0..=150 {
                        let d = length * (i as f32 / 150.);
                        let p = sample(&track, d).map_or(target, |q| q.0);
                        assert!(p.is_finite() && prev.distance(p) <= length / 150. + 0.001);
                        prev = p;
                    }
                }
            }
        }
    }

    #[test]
    fn live_audience_keeps_tickets_on_reentry_and_a_clean_save() -> Result<(), String> {
        for name in [
            "vale_skyball",
            "vale_drake",
            "vale_moonbow",
            "vale_craft",
            "vale_rune",
        ] {
            let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
            let mut g = Meadow::new(&t);
            g.capture(name);
            let before = g.city.encode()?;
            let site = g.selected.unwrap();
            let mut audience = Audience::default();
            let mut mesh = Mesh::default();
            audience.prepare(&g, Some(&mut mesh));
            assert!(!mesh.0.is_empty(), "{name}");
            let frame = audience.frames[&site];
            let level = point(site).y + homestead::level(&g, &frame.kind.cells(site).unwrap());
            assert!((frame.center.y - level).abs() < 0.001);
            assert!(
                mesh.0.iter().all(|v| v[1] >= level),
                "{name}: athlete below foundation"
            );
            let door = g.city.door(site).unwrap();
            let players = g.city.active_players();
            let ids = g
                .city
                .world
                .economy
                .residents
                .iter()
                .filter_map(|(&id, r)| {
                    (!players.contains_key(&id)
                        && r.leisure
                        && r.target == Some(site)
                        && r.at == door
                        && r.next == door)
                        .then_some(id)
                })
                .collect::<Vec<_>>();
            assert!(!ids.is_empty());
            let mut positions = Vec::new();
            for &id in ids.iter().rev() {
                let (p, _, moving) = audience.place(&g, site, id).unwrap();
                assert!(!moving);
                let seat = audience.passes[&id].seat;
                let expected = ticket(
                    frame.kind,
                    seat,
                    g.city.world.services.sites[&site].grandstand,
                )
                .unwrap();
                assert!((p.y - level - expected.y).abs() < 0.001);
                positions.push(p);
            }
            audience.prepare(&g, None);
            for (&id, &expected) in ids.iter().zip(positions.iter().rev()) {
                assert_eq!(audience.place(&g, site, id).unwrap().0, expected);
            }
            let id = ids[0];
            audience.passes.remove(&id);
            let from = adjacent(door)
                .find(|i| g.city.world.lots.get(i).is_some_and(|l| l.kind.road()))
                .unwrap();
            g.approach.insert(id, (from, door));
            g.clock = 0.;
            let (street, _, moving) = audience.place(&g, site, id).unwrap();
            assert!(moving && street.distance(*positions.last().unwrap()) > 0.1);
            g.clock = 0.5;
            let (partway, _, moving) = audience.place(&g, site, id).unwrap();
            assert!(moving && partway.distance(street) > 0.2);
            audience.tick += 10;
            assert_eq!(
                audience.place(&g, site, id).unwrap().0,
                *positions.last().unwrap()
            );
            assert_eq!(before, g.city.encode()?);
        }
        Ok(())
    }
}

#[test]
fn match_day_places_the_actual_crowd_on_the_raised_arena() -> Result<(), String> {
    let mut g = Meadow::from_city(City::festival([36, 12, 16, 30, 24])?);
    g.city.open_province(province::Extent::Kingdom);
    g.paused = true;
    g.size = (1280, 720);
    g.frame_match();
    g.refresh();
    let arena = g.city.next_arena(None).unwrap();
    let base = point(arena).y + homestead::level(&g, &Kind::Stadium.cells(arena).unwrap());
    world_people(&mut g);
    let audience = g.audience.borrow();
    let walkers = g.observation.walkers.borrow();
    let mut seated = 0;
    for (id, pass) in audience.passes.iter().filter(|(_, p)| p.site == arena) {
        let walker = walkers.iter().find(|w| w.id == *id).unwrap();
        let seat = ticket(Kind::Stadium, pass.seat, false).unwrap();
        assert!((walker.feet.y - base - seat.y).abs() < 0.001);
        seated += 1;
    }
    for (id, (site, slot)) in g.city.active_players() {
        if site == arena {
            let position = audience.player(site, g.time(), slot).unwrap().0;
            let mut found = walkers.iter().filter(|w| w.id == id);
            assert_eq!(found.next().unwrap().feet, position);
            assert!(found.next().is_none());
            assert!(!audience.passes.contains_key(&id));
        }
    }
    assert!(seated > 0);
    assert_eq!(g.city.venue_attendance(arena), seated);
    let ids: Vec<_> = audience
        .passes
        .iter()
        .filter(|(_, p)| p.site == arena)
        .map(|(&id, _)| id)
        .take(6)
        .collect();
    drop(walkers);
    drop(audience);
    let gate = g.city.door(arena).unwrap();
    let from = adjacent(gate)
        .find(|i| g.city.world.lots.get(i).is_some_and(|l| l.kind.road()))
        .unwrap();
    let mut line = Audience::default();
    line.prepare(&g, None);
    assert!(ids.len() > 4);
    let mut last = -1.;
    for id in ids {
        g.approach.insert(id, (from, gate));
        assert!(line.place(&g, arena, id).unwrap().2);
        let delay = line.passes[&id].arrival.unwrap().2;
        assert!(delay > last);
        last = delay;
    }
    g.city.edit(gate, gate, Erase);
    for _ in 0..4 {
        g.city.step();
    }
    line.prepare(&g, None);
    assert!(line.passes.is_empty());
    g.audience.borrow_mut().prepare(&g, None);
    assert!(!g.audience.borrow().passes.values().any(|p| p.site == arena));
    Ok(())
}
