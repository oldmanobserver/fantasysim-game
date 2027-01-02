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
    /// Rear bedroom bays. Older narrow sites have built-in bunks. Family
    /// frontages keep a wider foot aisle. Deep plots can fit a second bunk.
    pub(super) fn sleeping_bays(self, family_plots: bool) -> u32 {
        let width = u32::from(self.width);
        let depth = u32::from(self.depth);
        if width == 1 {
            1 + depth.min(3) + u32::from(!family_plots)
        } else {
            2 * width + u32::from(width == 2 && depth >= 3)
        }
    }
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
    /// Preserve a connected corner click. Otherwise search nearby entrance
    /// corners, keeping the cursor inside the proposed footprint.
    pub fn civic_site(&self, click: Id, k: Use) -> Option<(Id, Plot)> {
        if !k.special() || click >= SIZE {
            return None;
        }
        let fallback = self.placement(click, k);
        if fallback.is_some_and(|p| self.network[p.front as usize] != SIZE) {
            return fallback.map(|p| (click, p));
        }
        let &(w, d) = k.sizes(&self.civic).first()?;
        let radius = i32::from(w.max(d)) - 1;
        let x = i32::from(click % SIDE);
        let z = i32::from(click % PLANE / SIDE);
        let mut best = None;
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let distance = dx.abs() + dz.abs();
                if distance == 0 || best.is_some_and(|(n, _, _)| n <= distance) {
                    continue;
                }
                let Some(i) = tile(x + dx, z + dz) else {
                    continue;
                };
                let root = i + floor(click) * PLANE;
                if let Some(p) = self.placement_covering(root, k, click) {
                    best = Some((distance, root, p));
                }
            }
        }
        best.map(|(_, root, p)| (root, p))
            .or_else(|| fallback.map(|p| (click, p)))
    }
    pub fn placement(&self, id: Id, k: Use) -> Option<Plot> {
        self.placement_covering(id, k, id)
    }
    fn placement_covering(&self, id: Id, k: Use, click: Id) -> Option<Plot> {
        self.find_plot(id, k, click, None)
    }
    // Preview one proposed gate without opening it to traffic or claiming land.
    pub(super) fn founding_plot(&self, id: Id, front: Id) -> Option<Plot> {
        self.find_plot(id, Homes, id, Some(front))
    }
    fn find_plot(&self, id: Id, k: Use, click: Id, gate: Option<Id>) -> Option<Plot> {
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
                    0 if gate.is_some()
                        || self.world.settlement_source.is_some()
                            && self
                                .world
                                .camp
                                .as_ref()
                                .is_some_and(|c| !c.people.is_empty()) =>
                    {
                        (1, 3)
                    }
                    0 if self.world.family_plots && floor(id) == 0 => (2, 3),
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
                if gate.is_some_and(|road| road != front) {
                    continue;
                }
                let connected = gate.is_some() || self.network[front as usize] != SIZE;
                if !connected
                    && (click != id
                        || !k.special()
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
                        && (click == id || cells.contains(&click))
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
    // A reservation from an earlier save may have its gate on the far side.
    // Only move the entrance of unstarted sites, never the occupied cells.
    pub(super) fn reconnect_reservations(&mut self) {
        let mut changes = Vec::new();
        for (&old, &plot) in &self.world.plots {
            let lot = &self.world.lots[&old];
            if !lot.kind.special() || lot.progress != 1 || self.network[plot.front as usize] != SIZE
            {
                continue;
            }
            let cells = plot.cells(old);
            'found: for &root in &cells {
                for front in adjacent(root).filter(|&i| self.network[i as usize] != SIZE) {
                    for (width, depth) in [(plot.width, plot.depth), (plot.depth, plot.width)] {
                        for reverse in [false, true] {
                            let candidate = Plot {
                                front,
                                width,
                                depth,
                                reverse,
                            };
                            if candidate.cells(root) == cells {
                                changes.push((old, root, candidate));
                                break 'found;
                            }
                        }
                    }
                }
            }
        }
        for (old, root, plot) in changes {
            self.world.plots.remove(&old);
            self.world.lots.get_mut(&old).unwrap().progress = 0;
            self.world.lots.get_mut(&root).unwrap().progress = 1;
            self.world.civics.relocate(old, root);
            self.world.journals.move_favorite_place(old, root);
            self.claim(root, plot);
        }
    }
    pub(super) fn claim(&mut self, id: Id, p: Plot) {
        let owners = Arc::make_mut(&mut self.owners);
        for cell in p.cells(id) {
            owners[cell as usize] = id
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
                || !(l.kind.sizes(civic).contains(&(p.width, p.depth))
                    || l.kind == Farms
                        && matches!(
                            (p.width, p.depth),
                            (5, 5) | (6, 6) | (8, 8) | (4, 6) | (5, 8) | (6, 8)
                        )
                    || l.kind == Homes && matches!((p.width, p.depth), (5, 5) | (4, 5) | (1, 5))
                    || l.kind.special() && l.kind.sizes(civic).contains(&(p.depth, p.width)))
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
impl City {
    pub(super) fn vacant_ground(&self, i: Id, kind: Use) -> bool {
        i < PLANE
            && self.root(i) == i
            && !self.world.lots.contains_key(&i)
            && !self.world.crises.recovery.sites.contains_key(&i)
            && self.can_zone(i, kind)
            && self.vertical_clear(i)
            && self.zone_rule(i) == ZoneRule::default()
    }
    pub(super) fn extend_property(&mut self, id: Id, p: Plot, kind: Use) {
        for i in p.cells(id) {
            self.world
                .lots
                .entry(i)
                .or_insert(Lot { kind, progress: 0 });
        }
        self.claim(id, p);
    }

    pub(super) fn property_extension(
        &self,
        id: Id,
        kind: Use,
        (w, d): (u8, u8),
        allow_bare: bool,
        protect_frontage: bool,
    ) -> Option<Plot> {
        let old = self.world.plots[&id];
        let rule = self.zone_rule(id);
        let protect = protect_frontage;
        for reverse in [old.reverse, !old.reverse] {
            let p = Plot {
                width: w.max(old.width),
                depth: d.max(old.depth),
                reverse,
                ..old
            };
            let cells = p.cells(id);
            if !cells.is_empty()
                && old.cells(id).iter().all(|i| cells.contains(i))
                && cells.iter().all(|&i| {
                    self.root(i) == id
                        || (allow_bare
                            && rule == ZoneRule::default()
                            && self.vacant_ground(i, kind))
                        || (self.root(i) == i
                            && self
                                .world
                                .lots
                                .get(&i)
                                .is_some_and(|l| l.kind == kind && l.progress == 0)
                            && !(protect && self.district(i).is_some())
                            && !self.world.plots.contains_key(&i)
                            && self.zone_rule(i) == rule
                            && self.can_zone(i, kind)
                            && self.permits_vertical(i, rule))
                })
            {
                return Some(p);
            }
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn city() -> City {
        City::new(42, [36, 12, 16, 30, 24])
    }
    #[test]
    fn rear_click_faces_existing_street() {
        let center = tile(48, 48).unwrap();
        for k in [School, Clinic] {
            for direction in [1, -1, SIDE as i32, -(SIDE as i32)] {
                let mut c = city();
                let road = (i32::from(center) + direction * 2) as Id;
                c.edit(road, road, Road);
                let (root, p) = c.civic_site(center, k).unwrap();
                assert_eq!(p.front, road);
                assert!(p.cells(root).contains(&center));
                let plan = CivicPlan {
                    style: 2,
                    access: 1,
                };
                assert!(c.place_civic(center, k, plan) > 0);
                assert_eq!(c.root(center), root);
                assert_eq!(c.world.civics.get(root), plan);
                assert_eq!(c.door(center), Some(road));
                assert_eq!(c.total.pending[k.service().unwrap()], 1);
                c.restore(&c.encode().unwrap()).unwrap();
                for _ in 0..6 {
                    c.step();
                }
                assert!(c.world.lots[&root].built());
            }
        }
    }
    #[test]
    fn saved_reservation_reconnects_without_rebuying_land() {
        let mut c = city();
        let id = tile(48, 48).unwrap();
        let plan = CivicPlan {
            style: 3,
            access: 2,
        };
        c.place_civic(id, School, plan);
        let cells = c.property(id);
        let road = cells
            .iter()
            .flat_map(|&i| adjacent(i))
            .find(|&i| !cells.contains(&i) && !adjacent(id).any(|j| i == j))
            .unwrap();
        // Recreate an old save without running the new road edit handling.
        c.world.lots.insert(
            road,
            Lot {
                kind: Road,
                progress: 6,
            },
        );
        let cash = c.world.finance.cash;
        c.restore(&c.encode().unwrap()).unwrap();
        let root = c.root(id);
        assert_eq!(c.door(id), Some(road));
        assert_eq!(c.property(id), cells);
        assert_eq!(c.world.finance.cash, cash);
        assert_eq!(c.world.civics.get(root), plan);
        assert_eq!(c.total.pending[4], 1);
        c.restore(&c.encode().unwrap()).unwrap();
        for _ in 0..6 {
            c.step();
        }
        assert!(c.world.lots[&root].built());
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
