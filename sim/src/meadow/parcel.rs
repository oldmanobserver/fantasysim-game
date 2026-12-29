use super::*;
impl Use {
    pub fn special(self) -> bool {
        matches!(self, Clinic | School)
    }
    fn sizes(self, civic: &[(u8, u8); 2]) -> &[(u8, u8)] {
        match self {
            Clinic => &civic[..1],
            School => &civic[1..],
            Farms => &[(4, 4), (4, 3), (3, 4), (3, 3), (3, 2), (2, 3)],
            Homes => &[(4, 4), (3, 3), (2, 3), (2, 2), (1, 3), (1, 2), (1, 1)],
            Commerce | Industry => &[
                (5, 5),
                (4, 4),
                (3, 3),
                (2, 3),
                (2, 2),
                (1, 2),
                (2, 1),
                (1, 1),
            ],
            _ => &[],
        }
    }
}
/// The entrance corner owns all progress. A civic claim replaces paint inside its footprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plot {
    pub front: Id,
    pub width: u8,
    pub depth: u8,
    pub(super) reverse: bool,
}
impl Plot {
    pub fn cells(self, id: Id) -> Vec<Id> {
        if id >= SIZE || !adjacent(id).any(|n| n == self.front) {
            return vec![];
        }
        let (x, z) = ((id % SIDE) as i32, (id % PLANE / SIDE) as i32);
        let dx = x - (self.front % SIDE) as i32;
        let dz = z - (self.front % PLANE / SIDE) as i32;
        let w = (self.width as i32 - 1) * if self.reverse { -1 } else { 1 };
        let d = self.depth as i32 - 1;
        tile(x + dx * d + dz.abs() * w, z + dz * d + dx.abs() * w)
            .map_or_else(Vec::new, |b| area(id, b + floor(id) * PLANE, Inspect))
    }
}
impl City {
    pub fn root(&self, id: Id) -> Id {
        self.owners[id as usize]
    }
    pub fn property(&self, id: Id) -> Vec<Id> {
        let r = self.root(id);
        self.world
            .plots
            .get(&r)
            .map_or_else(|| vec![r], |p| p.cells(r))
    }
    pub fn preview_site(&self, id: Id, k: Use) -> Option<Plot> {
        if id >= SIZE || !k.special() {
            return None;
        }
        let &(width, depth) = k.sizes(&self.civic).first()?;
        self.placement(id, k).or_else(|| {
            adjacent(id)
                .flat_map(|front| {
                    [false, true].map(|reverse| Plot {
                        front,
                        width,
                        depth,
                        reverse,
                    })
                })
                .filter(|p| !p.cells(id).is_empty())
                .min_by_key(|p| self.network[p.front as usize] == SIZE)
        })
    }
    pub fn placement(&self, id: Id, k: Use) -> Option<Plot> {
        if id >= SIZE {
            return None;
        }
        let mut future = None;
        let rule = self.zone_rule(id);
        for &(width, depth) in k.sizes(&self.civic) {
            let tier = rule.density.max(1);
            let limit = match (k, floor(id), rule.vertical) {
                (Homes, 1, 0) => (tier + 1, tier + 1),
                (Homes, 2, 0) => (tier + 1, (tier + 1).max(3)),
                (Homes, _, _) => match rule.density {
                    0 => (1, 3),
                    1 => (1, 2),
                    2 => (2, 2),
                    _ => (2, 3),
                },
                (Commerce, _, _) if self.operator(id) == 2 => (tier + 1, tier + 1),
                (Industry, _, _) if self.operator(id) == 1 => (tier + 2, tier + 2),
                (Commerce | Industry, _, _) => (2, (4 - tier).min(3)),
                (Farms, _, _) => (4, 5 - tier),
                _ => (width, depth),
            };
            if width > limit.0 || depth > limit.1 || (rule.density == 3 && k == Farms && width < 3)
            {
                continue;
            }
            for front in adjacent(id) {
                let connected = self.network[front as usize] != SIZE;
                if !connected
                    && (!k.special()
                        || self.root(front) != front
                        || self.world.lots.get(&front).is_some_and(|l| l.progress > 0))
                {
                    continue;
                }
                for reverse in [false, true] {
                    let p = Plot {
                        front,
                        width,
                        depth,
                        reverse,
                    };
                    let cells = p.cells(id);
                    if !cells.is_empty()
                        && cells.iter().all(|&i| {
                            self.can_zone(i, k) && (!k.special() || self.vertical_clear(i))
                        })
                        && cells.iter().all(|&i| match self.world.lots.get(&i) {
                            None => k.special(),
                            Some(l) => {
                                (k.special()
                                    || l.kind == k
                                        && (self.zone_rule(i) == rule
                                            || (!self.custom_rule(i)
                                                && !self.custom_rule(id)
                                                && self.door(i).is_none()
                                                && self.zone_rule(i).density == rule.density
                                                && self.zone_rule(i).habitat == rule.habitat
                                                && self.extraction(i) == rule.extraction)))
                                    && l.progress == 0
                                    && self.root(i) == i
                                    && !self.world.plots.contains_key(&i)
                            }
                        })
                    {
                        if connected {
                            return Some(p);
                        }
                        future.get_or_insert(p);
                    }
                }
            }
        }
        future
    }
    pub(super) fn claim(&mut self, id: Id, p: Plot) {
        for cell in p.cells(id) {
            self.owners[cell as usize] = id
        }
        self.world.plots.insert(id, p);
    }
}
impl World {
    pub(super) fn valid_plots(&self, civic: &[(u8, u8); 2]) -> bool {
        let mut used = std::collections::BTreeSet::new();
        for (&id, &p) in &self.plots {
            let Some(l) = self.lots.get(&id) else {
                return false;
            };
            let cells = p.cells(id);
            if cells.is_empty()
                || l.progress == 0
                || !l.kind.sizes(civic).contains(&(p.width, p.depth))
                || !cells.into_iter().all(|i| {
                    used.insert(i)
                        && self
                            .lots
                            .get(&i)
                            .is_some_and(|c| c.kind == l.kind && (i == id || c.progress == 0))
                })
            {
                return false;
            }
        }
        self.lots.iter().all(|(&id, l)| {
            l.kind.road() || (l.progress == 0 && !l.kind.special()) || used.contains(&id)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn city() -> City {
        City::new(42, [36, 12, 16, 30, 24])
    }
    #[test]
    fn civic_overpaint_is_atomic() {
        for (kind, size) in [(Clinic, 4), (School, 6)] {
            let mut c = city();
            c.edit(0, 8, Road);
            c.edit(124, 256, Homes);
            c.edit(125, 125, Commerce);
            c.edit(248, 248, Industry);
            c.edit(249, 249, Farms);
            let before = c.world.clone();
            let plot = c.placement(124, kind).unwrap();
            assert_eq!(plot.front, 0);
            assert_eq!(c.edit(124, 256, kind), size);
            assert_eq!(c.property(124), plot.cells(124));
            assert_eq!(c.world.lots[&132].kind, Homes);
            let after = c.world.clone();
            assert_eq!(c.edit(249, 249, School), 0);
            assert_eq!(c.edit(0, 0, Clinic), 0);
            assert_eq!(c.world, after);
            assert!(c.undo(false));
            assert_eq!(c.world, before);
            assert!(c.undo(true));
            assert_eq!(c.world, after);
            for _ in 0..8 {
                c.step();
            }
            assert!(c.world.lots[&124].built());
            assert_eq!(c.edit(249, 249, Clinic), 0);
        }
    }
    #[test]
    fn civic_plan_waits_for_its_gate() {
        let mut c = city();
        let school = tile(48, 48).unwrap();
        c.edit(school - SIDE, school + 3 * SIDE + 4, Homes);
        let gate = c.placement(school, School).unwrap().front;
        assert_eq!(c.edit(school, school, School), 6);
        for _ in 0..10 {
            c.step();
        }
        assert_eq!(c.world.lots[&school].progress, 1);
        c.restore(&c.encode().unwrap()).unwrap();
        c.edit(gate, gate, Road);
        for _ in 0..6 {
            c.step();
        }
        assert!(c.world.lots[&school].built());
    }
    #[test]
    fn garden_is_part_of_home() {
        let mut c = city();
        c.edit(0, 5, Road);
        c.edit(124, 372, Homes);
        c.step();
        assert_eq!(c.edit(372, 372, Industry), 0);
        for _ in 0..6 {
            c.step();
        }
        assert_eq!(c.total.households, 1);
        assert_eq!(c.edit(372, 372, Erase), 3);
        assert_eq!(c.total.households, 0);
        assert!(c.undo(false));
        assert_eq!(c.root(372), 124);
        assert_eq!(c.total.households, 1);
        assert!(c.undo(true));
        assert_eq!(c.total.households, 0);
    }
    #[test]
    fn compact_farm_and_civic_limits() {
        let mut c = city();
        let edge = SIDE - 1;
        c.edit(85, edge, Road);
        c.edit(209, 209, Homes);
        c.edit(210, 211, Farms);
        for _ in 0..19 {
            c.step();
        }
        assert_eq!(c.total.open[0], 0);
        c.edit(334, 459, Farms);
        assert_eq!(c.edit(edge + SIDE, edge + SIDE, School), 6);
        assert_eq!(c.edit(edge + SIDE - 1, edge + SIDE - 1, Clinic), 0);
        assert_eq!(c.edit(420, 420, School), 6);
        assert!(c.undo(false));
        for _ in 0..10 {
            c.step();
        }
        assert_eq!(c.total.open, [1, 0, 0, 0, 1]);
        assert_eq!(c.property(459).len(), 6);
        c.edit(edge, edge, Erase);
        assert_eq!(c.total.open[4], 0);
        c.edit(edge, edge, Stone);
        assert_eq!(c.total.open[4], 1);
        let mut broken = c.clone();
        broken.world.lots.remove(&459);
        assert!(c.restore(&broken.encode().unwrap()).is_err());
        assert_eq!(c.property(459).len(), 6);
    }
    #[test]
    fn reject_without_mutation() {
        let mut c = city();
        c.edit(0, 2, Road);
        c.edit(124, 124, Homes);
        c.step();
        let bytes = c.encode().unwrap();
        for i in [0, 7, 9, 12, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[i] ^= 1;
            assert!(c.restore(&bad).is_err());
        }
        let mut bad = c.clone();
        bad.world.plots.clear();
        assert!(c.restore(&bad.encode().unwrap()).is_err());
        assert_eq!(c.encode().unwrap(), bytes);
        assert_eq!(c.edit(SIZE, SIZE, School), 0);
        assert!(c.undo(false));
        assert_eq!(c.world.ticks, 0);
        assert!(c.undo(true));
        assert_eq!(c.encode().unwrap(), bytes);
    }
}
