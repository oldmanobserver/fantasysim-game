//! Street paths are visual only. Adjacent ticks share an edge position and
//! velocity, so both the model and eye camera turn without switching lanes.
use super::*;

pub(super) const STEP_RUN: f32 = 0.54;
const CLEARANCE: f32 = 0.17;

// Protect only the frontages with steps. Leave the remaining road width
// available to walkers, with room at the kerb for the stone lamp bases.
fn clear_fronts(city: &City, street: &Street, p: V) -> V {
    let coord = |x: f32| ((x + SIDE as f32) * 0.5).floor() as i32;
    let (x, z) = (coord(p.x), coord(p.z));
    let Some(i) = tile(x, z) else { return flat(p) };
    let center = flat(point(i));
    let d = flat(p) - center;
    let limit = |across: f32, along: f32, axis: V, neighbor: Option<Id>| {
        if across.abs() < 0.29 {
            return across;
        }
        let steps = street
            .steps
            .get(&i)
            .is_some_and(|s| s.contains(&(axis * across.signum())));
        if !steps
            && neighbor.is_some_and(|n| city.world.lots.get(&n).is_some_and(|l| l.kind.road()))
        {
            return across;
        }
        let safe = if steps {
            1. - STEP_RUN - CLEARANCE
        } else {
            0.51
        };
        let t = ((along.abs() - 0.56) / 0.44).clamp(0., 1.);
        let cap = safe + (0.78 - safe) * t * t * (3. - 2. * t);
        across.clamp(-cap, cap)
    };
    center
        + V::new(
            limit(d.x, d.z, V::X, tile(x + d.x.signum() as i32, z)),
            0.,
            limit(d.z, d.x, V::Z, tile(x, z + d.z.signum() as i32)),
        )
}
pub(super) fn sample(
    city: &City,
    seed: u32,
    previous: Option<Id>,
    at: Id,
    next: Id,
    t: f32,
) -> (V, V) {
    let center = roads::center(city, at);
    let key = hash(seed);
    let lag = 0.22 + 0.26 * noise(key);
    let lane = 0.06 + 0.40 * noise(key.rotate_left(7));
    // A shared edge gets the same lateral preference in both ticks.
    let drift = |tile: Id| 0.32 * (noise(key ^ hash(u32::from(tile))) - 0.5);
    let side = |dir: V, i| left(dir).normalize_or_zero() * (lane + drift(i));
    let rest = center
        + V::new(
            noise(key.rotate_left(11)) - 0.5,
            0.,
            noise(key.rotate_left(18)) - 0.5,
        ) * 1.32;
    let outgoing = roads::center(city, next) - center;
    let incoming = match previous {
        Some(i) if i < PLANE => center - roads::center(city, i),
        Some(_) => V::ZERO,
        None => outgoing,
    };
    let start = if previous.is_some_and(|i| i >= PLANE) {
        center
    } else if incoming == V::ZERO {
        rest
    } else {
        center - incoming * lag + side(incoming, at)
    };
    let end = if next == at {
        rest
    } else {
        center + outgoing * (1. - lag) + side(outgoing, next)
    };
    // Never project beyond the last confirmed edge on a paused or delayed frame.
    let t = t.clamp(0., 1.);
    let v = 1. - t;
    let p = start.lerp(end, t * t * (3. - 2. * t)) + t * v * (incoming * v - outgoing * t);
    // Hermite derivative. Consecutive edges share an exact endpoint tangent.
    let tangent = (end - start) * (6. * t * v)
        + incoming * (v * (1. - 3. * t))
        + outgoing * (t * (3. * t - 2.));
    let facing = if tangent.length_squared() > 1e-5 {
        tangent
    } else {
        center - rest
    };
    (p, facing)
}
// Local avoidance for surface walkers. A long vehicle can register a chain
// of discs with a common velocity. Velocities are world units per city tick.
use std::collections::HashMap;

const RADIUS: f32 = 0.15;
const HORIZON: f32 = 0.32;
fn flat(v: V) -> V {
    V::new(v.x, 0., v.z)
}
fn left(v: V) -> V {
    V::new(-v.z, 0., v.x)
}
fn cell(p: V) -> (i32, i32) {
    ((p.x * 0.5).floor() as i32, (p.z * 0.5).floor() as i32)
}

#[derive(Clone, Copy)]
struct Body {
    p: V,
    velocity: V,
    radius: f32,
    walker: Option<usize>,
}
#[derive(Default)]
pub(in crate::ford::meadow) struct Grid {
    bins: HashMap<(i32, i32), Vec<Body>>,
}
impl Grid {
    pub(in crate::ford::meadow) fn obstacle(&mut self, p: V, velocity: V, radius: f32) {
        self.insert(Body {
            p: flat(p),
            velocity: flat(velocity),
            radius,
            walker: None,
        })
    }
    fn insert(&mut self, b: Body) {
        self.bins.entry(cell(b.p)).or_default().push(b);
    }
    fn nearby(&self, p: V) -> impl Iterator<Item = &Body> {
        let (x, z) = cell(p);
        (x - 1..=x + 1)
            .flat_map(move |a| (z - 1..=z + 1).filter_map(move |b| self.bins.get(&(a, b))))
            .flatten()
    }
}
#[derive(Default)]
pub(in crate::ford::meadow) struct Street {
    pub fixtures: Grid,
    pub steps: HashMap<Id, Vec<V>>,
}
pub(super) struct Pedestrian {
    pub id: u64,
    pub position: V,
    pub velocity: V,
}
#[derive(Default)]
pub(in crate::ford::meadow) struct Memory {
    time: f32,
    offsets: HashMap<u64, (V, V)>,
    headings: HashMap<u64, V>,
}

// Bias the route before contact. Parallel paths and crossing paths use
// the perpendicular to relative travel, so opposing walkers yield opposite ways.
fn sidestep(a: V, velocity: V, b: Body) -> V {
    let delta = a - b.p;
    let dv = velocity - b.velocity;
    let speed = dv.length_squared();
    if speed < 0.001 {
        return V::ZERO;
    }
    let time = -delta.dot(dv) / speed;
    if !(-0.10..HORIZON).contains(&time) {
        return V::ZERO;
    }
    let normal = left(dv) / speed.sqrt();
    let miss = delta.dot(normal);
    let space = RADIUS + b.radius + 0.055;
    let weight = 1. - (time.abs() / HORIZON).powi(2);
    normal * (space - miss.abs()).max(0.) * if miss < -0.001 { -weight } else { weight }
}

pub(super) fn resolve(
    city: &City,
    street: &Street,
    mut traffic: Grid,
    walkers: &mut [Pedestrian],
    history: Option<&mut Memory>,
    now: f32,
) {
    let dt = history
        .as_ref()
        .map_or(1., |h| (now - h.time).clamp(0., 1.));
    let constrain = |i: usize, p: V| {
        let p = if let Some(&(_, last)) =
            history.as_ref().and_then(|h| h.offsets.get(&walkers[i].id))
        {
            last + (p - last).clamp_length_max(3.8 * dt)
        } else {
            p
        };
        clear_fronts(city, street, p)
    };
    // Route targets can be several tiles ahead during congestion. Broad-phase
    // queries must use this frame's reachable feet, including the speed limit.
    for (i, a) in walkers.iter().enumerate() {
        traffic.insert(Body {
            p: constrain(i, flat(a.position)),
            velocity: a.velocity,
            radius: RADIUS,
            walker: Some(i),
        });
    }
    let mut points = Vec::with_capacity(walkers.len());
    let mut pairs = Vec::new();
    for (i, a) in walkers.iter().enumerate() {
        let origin = constrain(i, flat(a.position));
        let mut steer = V::ZERO;
        for &b in traffic.nearby(origin).chain(street.fixtures.nearby(origin)) {
            if b.walker == Some(i) || origin.distance_squared(b.p) > 4. {
                continue;
            }
            if b.walker.is_none_or(|j| j > i) && origin.distance_squared(b.p) < 2.56 {
                pairs.push((i, b));
            }
            if a.velocity != V::ZERO {
                let share = if b.walker.is_some() && b.velocity != V::ZERO {
                    0.5
                } else {
                    1.
                };
                steer += share * sidestep(origin, a.velocity, b);
            }
        }
        steer = steer.clamp_length_max(0.55);
        if let Some((last, _)) = history.as_ref().and_then(|h| h.offsets.get(&a.id)) {
            steer = last.lerp(steer, 1. - (-12. * dt).exp());
        }
        points.push(constrain(i, flat(a.position) + steer));
    }
    // Project contacts apart together. Reapply street limits after each
    // pass so a passing wagon never pushes a pedestrian into a staircase.
    // At a narrow doorway a fixture projection can undo the preceding pair
    // correction. Resolve pedestrian pairs last and transfer an obstructed
    // walker's unused displacement to the other person.
    pairs.sort_by_key(|(_, body)| body.walker.is_some());
    for _ in 0..16 {
        let mut touched = false;
        for &(i, b) in &pairs {
            let d = points[i] - b.walker.map_or(b.p, |j| points[j]);
            let gap = RADIUS + b.radius;
            if d.length_squared() >= gap * gap - 0.00001 {
                continue;
            }
            let old = b.walker.and_then(|j| {
                let offsets = &history.as_ref()?.offsets;
                Some(offsets.get(&walkers[i].id)?.1 - offsets.get(&walkers[j].id)?.1)
            });
            // Never let walkers step through each other in a single frame.
            let normal = old
                .filter(|v| v.dot(d) < 0.)
                .unwrap_or(d)
                .try_normalize()
                .unwrap_or(V::X);
            let push = normal * (gap - d.dot(normal));
            let share = match b.walker {
                None => 1.,
                Some(j) => match (
                    walkers[i].velocity == V::ZERO,
                    walkers[j].velocity == V::ZERO,
                ) {
                    (true, false) => 0.12,
                    (false, true) => 0.88,
                    _ => 0.5,
                },
            };
            let start = points[i];
            points[i] = constrain(i, start + push * share);
            if let Some(j) = b.walker {
                let missing = push - (points[i] - start);
                points[j] = constrain(j, points[j] - missing);
                let need = gap - (points[i] - points[j]).dot(normal);
                if need > 0. {
                    points[i] = constrain(i, points[i] + normal * need);
                }
            }
            touched = true;
        }
        if !touched {
            break;
        }
    }
    if let Some(h) = history {
        h.time = now;
        // Turn toward the resolved path, damping small avoidance corrections
        // so the eye camera doesn't swivel with every sideways step.
        for (a, p) in walkers.iter_mut().zip(&points) {
            if a.velocity == V::ZERO {
                continue;
            }
            if let Some(&(_, last)) = h.offsets.get(&a.id) {
                let direction = a.velocity.normalize_or_zero();
                let movement = (*p - last).normalize_or_zero();
                let target = (direction + movement * 0.6).normalize_or_zero();
                let old = h.headings.get(&a.id).copied().unwrap_or(direction);
                a.velocity = old.lerp(target, 1. - (-17. * dt).exp()).normalize_or_zero();
            }
        }
        h.headings.clear();
        h.offsets.clear();
        for (a, p) in walkers.iter().zip(&points) {
            if a.velocity != V::ZERO {
                h.headings.insert(a.id, a.velocity.normalize_or_zero());
            }
            h.offsets.insert(a.id, (*p - flat(a.position), *p));
        }
    }
    for (a, p) in walkers.iter_mut().zip(points) {
        a.position = p;
    }
}

#[cfg(test)]
mod tests;
