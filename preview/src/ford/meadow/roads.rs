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
        if self.path.mode == 2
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
        k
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
