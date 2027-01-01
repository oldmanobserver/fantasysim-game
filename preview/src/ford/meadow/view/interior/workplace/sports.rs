//! Open grounds use existing sport scenes. Grandstands get a balcony with
//! real additional places rather than repeating the original ticket indices.
use super::*;
mod audience;
mod forecourt;
mod stadium;
pub(in crate::ford::meadow::view) fn stadium_shell(m: &mut Mesh) {
    stadium::draw(m);
}
mod plaza;
pub(in crate::ford::meadow::view) use audience::coach_bay;
pub(in crate::ford::meadow) use audience::Audience;

pub(in crate::ford::meadow::view) fn frame(m: &mut Mesh, start: usize, k: Kind) {
    for v in &mut m.0[start..] {
        let p = audience::court(k, V::new(v[0], v[1], v[2]));
        v[..3].copy_from_slice(&p.to_array());
    }
}

pub(in crate::ford::meadow::view) fn finish(m: &mut Mesh, k: Kind, expanded: bool) {
    let start = m.0.len();
    if k == Kind::Stadium {
        forecourt::draw(m);
        return;
    }
    equipment(m, k, expanded);
    frame(m, start, k);
    plaza::draw(m, k, expanded);
}

use Kind::{Archery, Arena, Pavilion, RaceTrack, RuneField};

#[derive(Clone, Copy)]
struct Gallery {
    span: f32,
    outer: f32,
    rows: u32,
    height: f32,
}
impl Gallery {
    fn new(k: Kind) -> Self {
        Self {
            span: if k == Archery { 3.28 } else { 5.12 },
            outer: k.size() as f32 - 0.216,
            rows: if k == RaceTrack { 2 } else { 1 },
            height: if k == Arena { 2.11 } else { 1.57 },
        }
    }
    fn seat(self, k: Kind, n: u32) -> V {
        let per_row = k.capacity() / (4 * self.rows);
        let row = (n / 2) / per_row;
        let side = if n.is_multiple_of(2) { -1. } else { 1. };
        let u = (((n / 2) % per_row) as f32 + 0.5) / per_row as f32;
        let p = V::new(
            (u - 0.5) * self.span,
            self.height - row as f32 * 0.16,
            side * (self.outer - 0.34 * row as f32),
        );
        if k == Archery {
            V::new(p.z, p.y, -p.x)
        } else {
            p
        }
    }
    fn draw(self, m: &mut Mesh, k: Kind) {
        let start = m.0.len();
        for sign in [-1., 1.] {
            for row in 0..self.rows {
                let deck = V::new(
                    0.,
                    self.height - 0.16 * row as f32,
                    sign * (self.outer - 0.34 * row as f32),
                );
                block(m, deck - V::Y * 0.112, self.span, 0.112, 0.355, OAK);
                block(
                    m,
                    deck - V::Y * 0.039,
                    self.span + 0.03,
                    0.029,
                    0.366,
                    BRASS,
                );
            }
            let c = if sign < 0. { BRICK } else { JADE };
            for x in [-1., 1.] {
                let foot = V::new(x * (self.span * 0.5 + 0.102), 0.08, sign * self.outer);
                block(m, foot, 0.119, self.height + 0.23, 0.119, WOOD);
                block(m, foot + V::Y * (self.height - 0.35), 0.265, 0.18, 0.165, c);
                m.ring(
                    (foot + V::Y * (self.height + 0.23)).to_array(),
                    0.111,
                    0.,
                    0.22,
                    6,
                    BRASS,
                );
            }
            block(
                m,
                V::new(0., self.height - 0.167, self.outer * sign),
                self.span + 0.306,
                0.066,
                0.226,
                WOOD,
            );
            block(
                m,
                V::new(
                    if k == Archery { -0.181 } else { 0. },
                    self.height,
                    sign * (self.outer + 0.176),
                ),
                self.span - if k == Archery { 0.362 } else { 0. },
                0.29,
                0.036,
                c,
            );
        }
        if k == Archery {
            for v in &mut m.0[start..] {
                v.swap(0, 2);
                v[2] = -v[2];
            }
        }
    }
}
pub(in crate::ford::meadow::view) fn ticket(k: Kind, n: u32, expanded: bool) -> Option<V> {
    if k == Kind::Stadium {
        return stadium::seat(n);
    }
    if n >= k.capacity() {
        return (expanded && n < k.capacity() * 3 / 2)
            .then(|| Gallery::new(k).seat(k, n - k.capacity()));
    }
    if k == Arena {
        let row = n % 2;
        let a =
            std::f32::consts::TAU * ((n / 2) as f32 + 0.5 * row as f32) / (k.capacity() / 2) as f32;
        let (x, z) = a.sin_cos();
        let r = 2.397 + row as f32 * 0.216;
        return Some(V::new(x * r, 1.101 + row as f32 * 0.05, z * r));
    }
    Some(institutions::sports_grounds::seat(k, n))
}

pub(in crate::ford::meadow::view) fn equipment(m: &mut Mesh, k: Kind, expanded: bool) {
    if expanded {
        Gallery::new(k).draw(m, k);
    }
    for side in [-1., 1.] {
        match k {
            Arena => {
                // Preparation benches with game balls in the corners outside the ring.
                let p = V::new(side * 2.31, 0.08, -2.32);
                let q = bench(m, p);
                m.ring(q.to_array(), 0., 0.091, 0.092, 9, IVORY);
                m.ring((q + V::Y * 0.092).to_array(), 0.091, 0., 0.091, 9, COPPER);
            }
            Archery => {
                let p = V::new(side * 1.086, 0.116, 1.762);
                m.ring(p.to_array(), 0.065, 0.099, 0.234, 9, WOOD);
                for i in -1..=1 {
                    let q = p + V::X * (i as f32 * 0.049);
                    block(m, q, 0.016, 0.493, 0.017, IVORY);
                    block(m, q + V::Y * 0.421, 0.032, 0.11, 0.033, JADE);
                }
            }
            RaceTrack => {
                // Water tubs under the two existing paddock roofs.
                pot(m, V::new(side * 0.81, 0.093, 0.), WOOD, WATER);
            }
            RuneField => {
                let q = V::new(2.708 * side, 0.13, 1.245 * side);
                block(m, q, 0.364, 0.244, 0.328, WOOD);
                for i in -1..=1 {
                    gem(
                        m,
                        q + V::new(i as f32 * 0.108, 0.244, 0.),
                        if side > 0. { JADE } else { WATER },
                    );
                }
            }
            Pavilion => {
                let p = V::new(2.71 * side, 0.08, 0.);
                let q = bench(m, p);
                hammer(m, q, ROCK);
            }
            _ => return,
        }
    }
}

#[test]
fn extra_tickets_have_a_unique_supported_place_in_each_ground() {
    for k in services::SPORTS {
        for expanded in [true, false] {
            let mut mesh = Mesh::default();
            equipment(&mut mesh, k, expanded);
            assert!(!mesh.0.is_empty());
            assert!(mesh
                .0
                .iter()
                .all(|v| v[0].abs().max(v[2].abs()) <= k.size() as f32
                    && v.iter().all(|x| x.is_finite())));
            let limit = k.capacity() * if expanded { 3 } else { 2 } / 2;
            let mut seats = Vec::<V>::new();
            for i in 0..limit {
                let p = ticket(k, i, expanded).unwrap();
                assert!(p.x.abs().max(p.z.abs()) < k.size() as f32);
                assert!(seats.iter().all(|q| p.distance(*q) > 0.23), "{k:?} {i}");
                if i >= k.capacity() {
                    assert!(mesh.0.as_chunks::<3>().0.iter().any(|t| {
                        t.iter().all(|v| (v[1] - p.y).abs() < 0.001)
                            && [(0, p.x), (2, p.z)].iter().all(|&(a, value)| {
                                t.iter().any(|v| v[a] <= value) && t.iter().any(|v| v[a] >= value)
                            })
                    }));
                }
                seats.push(p);
            }
            assert_eq!(ticket(k, limit, expanded), None);
        }
    }
}

pub(in crate::ford::meadow::view) fn watch(
    g: &Meadow,
    site: Id,
    id: u64,
    moving: bool,
) -> interior::visit::Pose {
    let mut pose = interior::visit::Pose::default();
    pose.moving = moving;
    if !moving && g.city.fixture_live(site) {
        let cheer = (g.time() * 1.91 + noise(id as u32) * 2.4).sin();
        if cheer > 0. {
            pose.reach = Some(V::new(0.37, 1. + 0.757 * cheer, 0.23));
        }
    }
    pose
}
