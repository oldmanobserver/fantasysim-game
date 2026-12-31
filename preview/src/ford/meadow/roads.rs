use super::*;

#[derive(Default)]
pub(super) struct Stroke {
    pub(super) mode: u8,
    knots: Vec<[i32; 2]>,
}
impl Stroke {
    pub(super) fn clear(&mut self) {
        self.knots.clear();
    }
}
impl Meadow {
    pub(super) fn shaped(&self) -> bool {
        self.path.mode != 0
            && self.layer == 0
            && self.tool.road()
            && (!self.guided() || self.training.number == 4 || self.practice_road())
            && !self.in_district
            && ribbon::standard(self)
    }
    fn knot(&self, id: Id) -> [i32; 2] {
        let p = self
            .pointer_ray()
            .filter(|(_, r)| r.y < -0.001)
            .map_or(point(id), |(eye, r)| self.relief.pick(eye, r));
        let cm = |v: f32, i: Id| {
            ((v + f32::from(SIDE)) * 100.)
                .round()
                .clamp(f32::from(i) * 200., f32::from(i) * 200. + 199.) as i32
        };
        [cm(p.x, id % SIDE), cm(p.z, id / SIDE)]
    }
    pub(super) fn road_start(&mut self) {
        self.path.knots.clear();
        if let Some(i) = self.stroke.filter(|_| self.shaped()) {
            self.path.knots.push(self.knot(i));
        }
    }
    pub(super) fn road_sample(&mut self, id: Id) {
        if self.stroke.is_none() || !self.shaped() {
            return;
        }
        let knot = self.knot(id);
        if self.path.mode >= 2
            && self.path.knots.len() < 4095
            && self
                .path
                .knots
                .last()
                .is_none_or(|p| p[0].abs_diff(knot[0]) + p[1].abs_diff(knot[1]) >= 32)
        {
            self.path.knots.push(knot);
        }
        self.hud = true;
        self.mark = true;
    }
    pub(super) fn knots(&self, b: Id) -> Vec<[i32; 2]> {
        let mut k = self.path.knots.clone();
        k.push(self.knot(b));
        shape(k, self.path.mode)
    }
    pub(super) fn paving(&self, b: Id) -> RoadPlan {
        if self.stroke.is_none() {
            return self.city.road_plan(&[self.knot(b)], self.tool);
        }
        self.city.road_plan(&self.knots(b), self.tool)
    }
}
pub(super) fn center(c: &City, id: Id) -> V {
    let [x, z] = c.world.bends.get(&id).copied().unwrap_or_default();
    point(id) + V::new(f32::from(x) * 0.01, 0., f32::from(z) * 0.01)
}

fn shape(mut k: Vec<[i32; 2]>, mode: u8) -> Vec<[i32; 2]> {
    k.dedup();
    if k.len() < 3 || mode < 2 {
        return k;
    }
    let first = k[0];
    let last = k[k.len() - 1];
    if mode == 3 {
        // Drag through the desired midpoint to set a single quadratic bend.
        let mid = k[k.len() / 2];
        return (0..=64)
            .map(|i| {
                let t = i as f64 / 64.;
                let u = 1. - t;
                std::array::from_fn(|j| {
                    let a = f64::from(first[j]);
                    let b = f64::from(last[j]);
                    let control = 2. * f64::from(mid[j]) - (a + b) * 0.5;
                    (u * u * a + 2. * t * u * control + t * t * b)
                        .round()
                        .clamp(0., f64::from(SIDE) * 200. - 1.) as i32
                })
            })
            .collect();
    }
    // Symmetric filter preserves both junctions and suppresses pointer shake.
    let raw = k.clone();
    for _ in 0..3 {
        let old = k.clone();
        for i in 1..k.len() - 1 {
            let radius = 4.min(i).min(k.len() - 1 - i);
            k[i] = std::array::from_fn(|j| {
                let avg = old[i - radius..=i + radius]
                    .iter()
                    .map(|p| p[j])
                    .sum::<i32>()
                    / (2 * radius + 1) as i32;
                avg.clamp(raw[i][j] - 45, raw[i][j] + 45)
            });
        }
    }
    k.dedup();
    k
}
#[test]
fn bends_hold_junctions() {
    let path = vec![[100, 100], [200, 350], [300, 100]];
    for mode in [2, 3] {
        let k = shape(path.clone(), mode);
        assert_eq!(k.first(), path.first());
        assert_eq!(k.last(), path.last());
        if mode == 3 {
            assert_eq!(k[32], path[1]);
        } else {
            assert!(k[1][1] < 350);
        }
    }
}
