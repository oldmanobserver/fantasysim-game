//! Walking paths for an occupied cutaway. Obstacles are local x/z rectangles.
//! Inflate each by a pedestrian radius, then connect visible corners. We only
//! solve paths while a resident is changing stations, never across the city.
use super::V;

const RADIUS: f32 = 0.092;
type Rect = [f32; 4];

pub(super) struct Floor {
    extent: V,
    walls: Vec<Rect>,
}
impl Floor {
    pub(super) fn new(half: V, obstacles: &[Rect]) -> Self {
        Self {
            extent: half - V::splat(RADIUS),
            walls: obstacles
                .iter()
                .map(|&[x, z, u, w]| [x - RADIUS, z - RADIUS, u + RADIUS, w + RADIUS])
                .collect(),
        }
    }
    pub(super) fn free(&self, p: V) -> bool {
        p.x.abs() <= self.extent.x
            && p.z.abs() <= self.extent.z
            && self
                .walls
                .iter()
                .all(|&[x, z, u, w]| p.x < x || p.z < z || p.x > u || p.z > w)
    }
    fn clear(&self, a: V, b: V) -> bool {
        !self.walls.iter().any(|&[x, z, u, w]| {
            let (mut near, mut far) = (0.0_f32, 1.0_f32);
            for (start, delta, lo, hi) in [(a.x, b.x - a.x, x, u), (a.z, b.z - a.z, z, w)] {
                if delta.abs() < 1e-6 {
                    if start < lo || start > hi {
                        return false;
                    }
                } else {
                    let (l, h) = ((lo - start) / delta, (hi - start) / delta);
                    near = near.max(l.min(h));
                    far = far.min(l.max(h));
                    if near > far {
                        return false;
                    }
                }
            }
            true
        })
    }

    fn path(&self, start: V, target: V) -> Option<Vec<V>> {
        if !self.free(start) || !self.free(target) {
            return None;
        }
        if self.clear(start, target) {
            return Some(vec![start, target]);
        }
        let mut nodes = vec![start, target];
        for &[x, z, u, w] in &self.walls {
            for i in [x - 0.003, u + 0.003] {
                for j in [z - 0.003, w + 0.003] {
                    let p = V::new(i, 0., j);
                    if self.free(p) {
                        nodes.push(p)
                    }
                }
            }
        }
        // A* with Euclidean distance. Only the active floor is considered.
        let mut cost = vec![f32::INFINITY; nodes.len()];
        let mut closed = vec![false; nodes.len()];
        let mut from = vec![0; nodes.len()];
        cost[0] = 0.;
        loop {
            let estimate = |i: usize| cost[i] + nodes[i].distance(target);
            let next = (0..nodes.len())
                .filter(|&i| !closed[i] && cost[i].is_finite())
                .min_by(|&i, &j| estimate(i).total_cmp(&estimate(j)))?;
            if next == 1 {
                let mut route = vec![target];
                let mut i = next;
                while i != 0 {
                    i = from[i];
                    route.push(nodes[i]);
                }
                route.reverse();
                return Some(route);
            }
            closed[next] = true;
            for (i, &p) in nodes.iter().enumerate() {
                if closed[i] {
                    continue;
                }
                let d = cost[next] + nodes[next].distance(p);
                if d < cost[i] && self.clear(nodes[next], p) {
                    from[i] = next;
                    cost[i] = d;
                }
            }
        }
    }

    pub(super) fn walk(&self, a: V, b: V, t: f32) -> Option<(V, V)> {
        let route = self.path(a, b)?;
        let mut remaining = route
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .sum::<f32>()
            * t.clamp(0., 1.);
        for pair in route.windows(2) {
            let delta = pair[1] - pair[0];
            let length = delta.length();
            if remaining <= length {
                let dir = delta.normalize_or_zero();
                return Some((pair[0] + dir * remaining, dir));
            }
            remaining -= length;
        }
        Some((b, V::ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_round_corners_through_a_door_or_waits() {
        let bounds = V::new(1.5, 0., 1.5);
        let origin = V::new(-0.8, 0., 1.);
        let end = V::new(0.8, 0., 1.);
        let floor = Floor::new(bounds, &[[-0.1, -0.8, 0.1, 1.5], [-0.1, -1.5, 0.1, -1.2]]);
        let path = floor.path(origin, end).unwrap();
        assert!(path.len() >= 4);
        assert!(path.windows(2).all(|pair| floor.clear(pair[0], pair[1])));
        let mut last = origin;
        for i in 0..=100 {
            let (pt, dir) = floor.walk(origin, end, i as f32 / 100.).unwrap();
            assert!(pt.is_finite() && dir.is_finite() && floor.free(pt));
            assert!(pt.distance(last) < 0.06);
            last = pt;
        }
        assert!(last.distance(end) < 1e-5);
        assert!(Floor::new(bounds, &[[-0.1, -1.5, 0.1, 1.5]])
            .walk(origin, end, 0.5)
            .is_none());
    }
}
