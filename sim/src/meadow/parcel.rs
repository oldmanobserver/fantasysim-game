use super::*;
impl Use {
    pub fn special(self) -> bool {
        matches!(self, Clinic | School)
    }
    fn sizes(self) -> &'static [(u8, u8)] {
        match self {
            Clinic => &[(2, 2)],
            School => &[(3, 2)],
            Farms => &[(4, 4), (4, 3), (3, 4), (3, 3), (3, 2), (2, 3)],
            Homes => &[(1, 3), (1, 2), (1, 1)],
            Commerce | Industry => &[(2, 3), (2, 2), (1, 2), (2, 1), (1, 1)],
            _ => &[],
        }
    }
}
/// The roadside corner owns all progress. Other cells retain their original zoning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plot {
    pub front: Id,
    pub width: u8,
    pub depth: u8,
    reverse: bool,
}
impl Plot {
    pub fn cells(self, id: Id) -> Vec<Id> {
        if id >= SIZE || !adjacent(id).any(|n| n == self.front) {
            return vec![];
        }
        let (x, z) = ((id % SIDE) as i32, (id / SIDE) as i32);
        let dx = x - (self.front % SIDE) as i32;
        let dz = z - (self.front / SIDE) as i32;
        let w = (self.width as i32 - 1) * if self.reverse { -1 } else { 1 };
        let d = self.depth as i32 - 1;
        tile(x + dx * d + dz.abs() * w, z + dz * d + dx.abs() * w)
            .map_or_else(Vec::new, |b| area(id, b, Inspect))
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
    pub fn placement(&self, id: Id, k: Use) -> Option<Plot> {
        if id >= SIZE {
            return None;
        }
        for &(width, depth) in k.sizes() {
            for front in adjacent(id).filter(|&n| self.network[n as usize] != SIZE) {
                for reverse in [false, true] {
                    let p = Plot {
                        front,
                        width,
                        depth,
                        reverse,
                    };
                    let cells = p.cells(id);
                    if !cells.is_empty()
                        && cells.iter().all(|&i| match self.world.lots.get(&i) {
                            None => k.special(),
                            Some(l) => {
                                !k.special()
                                    && l.kind == k
                                    && l.progress == 0
                                    && self.root(i) == i
                                    && !self.world.plots.contains_key(&i)
                            }
                        })
                    {
                        return Some(p);
                    }
                }
            }
        }
        None
    }
    pub(super) fn claim(&mut self, id: Id, p: Plot) {
        for cell in p.cells(id) {
            self.owners[cell as usize] = id
        }
        self.world.plots.insert(id, p);
    }
}
impl World {
    pub(super) fn valid_plots(&self) -> bool {
        let mut used = std::collections::BTreeSet::new();
        for (&id, &p) in &self.plots {
            let Some(l) = self.lots.get(&id) else {
                return false;
            };
            let cells = p.cells(id);
            if cells.is_empty()
                || l.progress == 0
                || !l.kind.sizes().contains(&(p.width, p.depth))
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
        self.lots
            .iter()
            .all(|(&id, l)| !l.kind.special() || l.progress > 0 || used.contains(&id))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn city() -> City {
        City::new(42, [36, 12, 16, 30, 24])
    }
    #[test]
    fn garden_is_part_of_home() {
        let mut c = city();
        c.edit(0, 5, Road);
        c.edit(96, 288, Homes);
        c.step();
        assert_eq!(c.edit(288, 288, Industry), 0);
        for _ in 0..6 {
            c.step();
        }
        assert_eq!(c.total.households, 1);
        assert_eq!(c.edit(288, 288, Erase), 3);
        assert_eq!(c.total.households, 0);
        assert!(c.undo(false));
        assert_eq!(c.root(288), 96);
        assert_eq!(c.total.households, 1);
        assert!(c.undo(true));
        assert_eq!(c.total.households, 0);
    }
    #[test]
    fn compact_farm_and_civic_limits() {
        let mut c = city();
        c.edit(85, 95, Road);
        c.edit(181, 181, Homes);
        c.edit(182, 183, Farms);
        for _ in 0..19 {
            c.step();
        }
        assert_eq!(c.total.open[0], 0);
        c.edit(278, 375, Farms);
        assert_eq!(c.edit(191, 181, School), 6);
        assert_eq!(c.edit(190, 190, Clinic), 0);
        assert_eq!(c.edit(400, 400, School), 0);
        for _ in 0..10 {
            c.step();
        }
        assert_eq!(c.total.open, [1, 0, 0, 0, 1]);
        assert_eq!(c.property(375).len(), 6);
        c.edit(95, 95, Erase);
        assert_eq!(c.total.open[4], 0);
        c.edit(95, 95, Stone);
        assert_eq!(c.total.open[4], 1);
        let mut broken = c.clone();
        broken.world.lots.remove(&375);
        assert!(c.restore(&broken.encode().unwrap()).is_err());
        assert_eq!(c.property(375).len(), 6);
    }
    #[test]
    fn land_one_loads() {
        let mut c = city();
        let body=br#"{"seed":42,"ticks":91,"lots":{"0":{"kind":"School","progress":0},"1":{"kind":"Homes","progress":6}}}"#;
        let mut data = b"FO-LAND1".to_vec();
        data.extend(crc32fast::hash(body).to_le_bytes());
        data.extend(body);
        c.restore(&data).unwrap();
        assert_eq!(c.total.households, 1);
        assert!(!c.world.lots.contains_key(&0));
        c.restore(&c.encode().unwrap()).unwrap();
    }
}
