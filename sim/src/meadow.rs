// A free-building map. All edits are immediate. Only development consumes time.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
pub const SIDE: u16 = 96;
pub const SIZE: u16 = SIDE * SIDE;
pub type Id = u16;
pub fn tile(x: i32, z: i32) -> Option<Id> {
    ((0..96).contains(&x) && (0..96).contains(&z)).then(|| z as Id * SIDE + x as Id)
}
pub fn adjacent(id: Id) -> impl Iterator<Item = Id> {
    let (x, z) = ((id % SIDE) as i32, (id / SIDE) as i32);
    [
        tile(x, z + 1),
        tile(x, z - 1),
        tile(x + 1, z),
        tile(x - 1, z),
    ]
    .into_iter()
    .flatten()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    Road,
    Stone,
    Homes,
    Farms,
    Commerce,
    Industry,
    Clinic,
    School,
    Erase,
    Inspect,
}
use Use::*;
pub const SERVICES: [Use; 5] = [Farms, Commerce, Industry, Clinic, School];
impl Use {
    pub fn label(self) -> &'static str {
        match self {
            Road => "Dirt road",
            Stone => "Stone road",
            Homes => "Homes",
            Farms => "Farms",
            Commerce => "Commerce",
            Industry => "Industry",
            Clinic => "Clinic",
            School => "School",
            Erase => "Erase",
            Inspect => "Inspect",
        }
    }
    pub fn road(self) -> bool {
        matches!(self, Road | Stone)
    }
    pub fn service(self) -> Option<usize> {
        SERVICES.iter().position(|k| *k == self)
    }
}
pub fn area(a: Id, b: Id, k: Use) -> Vec<Id> {
    if a >= SIZE || b >= SIZE {
        return vec![];
    }
    let (x, y, u, v) = (a % SIDE, a / SIDE, b % SIDE, b / SIDE);
    let mut out = vec![];
    for j in y.min(v)..=y.max(v) {
        for i in x.min(u)..=x.max(u) {
            if !k.road() || j == y || i == u {
                out.push(j * SIDE + i)
            }
        }
    }
    out
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lot {
    pub kind: Use,
    pub progress: u8,
}
impl Lot {
    pub fn built(self) -> bool {
        self.progress == 6
    }
}
#[derive(Default, Debug, Clone)]
pub struct District {
    pub people: u32,
    pub households: u32,
    pub dwarves: u32,
    pub open: [u32; 5],
    pub pending: [u32; 5],
    pub needs: [u32; 5],
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct World {
    pub seed: u32,
    pub ticks: u64,
    pub lots: BTreeMap<Id, Lot>,
}
#[derive(Clone)]
pub struct City {
    pub world: World,
    pub network: Vec<Id>,
    pub districts: BTreeMap<Id, District>,
    pub total: District,
    pub capacity: [u32; 5],
    undo: VecDeque<World>,
    redo: Vec<World>,
}
impl City {
    pub fn new(seed: u32, capacity: [u32; 5]) -> Self {
        Self {
            world: World {
                seed,
                ticks: 0,
                lots: BTreeMap::new(),
            },
            network: vec![SIZE; SIZE as usize],
            districts: BTreeMap::new(),
            total: District::default(),
            capacity,
            undo: VecDeque::new(),
            redo: vec![],
        }
    }
    pub fn family(&self, id: Id) -> (u32, bool) {
        let mut n = (id as u32 ^ self.world.seed).wrapping_mul(0x9e3779b9);
        n ^= n >> 16;
        (1 + n % 6, (n >> 8) % 5 < 2)
    }
    pub fn door(&self, id: Id) -> Option<Id> {
        adjacent(id).find(|&n| self.network[n as usize] != SIZE)
    }
    pub fn district(&self, id: Id) -> Option<Id> {
        self.door(id).map(|d| self.network[d as usize])
    }
    pub fn edit(&mut self, a: Id, b: Id, k: Use) -> usize {
        if k == Inspect {
            return 0;
        }
        let ids: Vec<_> = area(a, b, k)
            .into_iter()
            .filter(|id| match self.world.lots.get(id) {
                None => k != Erase,
                Some(l) => {
                    k == Erase
                        || l.kind != k
                            && (if l.kind.road() {
                                k.road()
                            } else {
                                l.progress == 0
                            })
                }
            })
            .collect();
        if ids.is_empty() {
            return 0;
        }
        if self.undo.len() >= 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(self.world.clone());
        self.redo.clear();
        for &id in &ids {
            if k == Erase {
                self.world.lots.remove(&id);
            } else {
                self.world.lots.insert(
                    id,
                    Lot {
                        kind: k,
                        progress: if k.road() { 6 } else { 0 },
                    },
                );
            }
        }
        self.rebuild();
        ids.len()
    }
    pub fn undo(&mut self, redo: bool) -> bool {
        if redo {
            let Some(s) = self.redo.pop() else {
                return false;
            };
            self.undo.push_back(std::mem::replace(&mut self.world, s));
        } else {
            let Some(s) = self.undo.pop_back() else {
                return false;
            };
            self.redo.push(std::mem::replace(&mut self.world, s));
        }
        self.rebuild();
        true
    }
    pub fn counts(&self) -> (usize, usize) {
        (self.undo.len(), self.redo.len())
    }
    fn rebuild(&mut self) {
        self.network.fill(SIZE);
        self.districts.clear();
        for (&start, l) in &self.world.lots {
            if !l.kind.road() || self.network[start as usize] != SIZE {
                continue;
            }
            self.districts.insert(start, District::default());
            self.network[start as usize] = start;
            let mut q = VecDeque::from([start]);
            while let Some(p) = q.pop_front() {
                for n in adjacent(p) {
                    if self.network[n as usize] == SIZE
                        && self.world.lots.get(&n).is_some_and(|l| l.kind.road())
                    {
                        self.network[n as usize] = start;
                        q.push_back(n)
                    }
                }
            }
        }
        self.census()
    }
    fn census(&mut self) {
        for d in self.districts.values_mut() {
            *d = District::default()
        }
        self.total = District::default();
        for (&id, l) in &self.world.lots {
            if l.kind.road() || l.progress == 0 {
                continue;
            }
            let key = self.district(id).unwrap_or(SIZE);
            let (size, dwarf) = self.family(id);
            let d = self.districts.entry(key).or_default();
            if l.kind == Homes && l.built() {
                d.people += size;
                d.households += 1;
                if dwarf {
                    d.dwarves += size
                }
            } else if let Some(i) = l.kind.service() {
                if key != SIZE {
                    if l.built() {
                        d.open[i] += 1
                    } else {
                        d.pending[i] += 1
                    }
                }
            }
        }
        for d in self.districts.values_mut() {
            self.total.people += d.people;
            self.total.dwarves += d.dwarves;
            self.total.households += d.households;
            for i in 0..5 {
                let threshold = [1, 2, 4, 8, 12][i];
                let target = if d.people < threshold {
                    0
                } else {
                    d.people.div_ceil(self.capacity[i])
                };
                d.needs[i] = target.saturating_sub(d.open[i] + d.pending[i]);
                self.total.open[i] += d.open[i];
                self.total.pending[i] += d.pending[i];
                self.total.needs[i] += d.needs[i]
            }
        }
    }
    // A deterministic road tree for visitors. Each edge shortens the trip to an open service.
    pub fn destinations(&self, kind: Use) -> Vec<Id> {
        let mut next = vec![SIZE; SIZE as usize];
        let mut queue = VecDeque::new();
        for (&id, l) in &self.world.lots {
            if l.kind == kind && l.built() {
                if let Some(d) = self.door(id) {
                    next[d as usize] = d;
                    queue.push_back(d)
                }
            }
        }
        while let Some(d) = queue.pop_front() {
            for n in adjacent(d) {
                if self.network[n as usize] != SIZE && next[n as usize] == SIZE {
                    next[n as usize] = d;
                    queue.push_back(n)
                }
            }
        }
        next
    }
    pub fn step(&mut self) -> bool {
        self.world.ticks += 1;
        let mut changes = vec![];
        let mut starts = 0;
        for (&id, l) in &self.world.lots {
            if l.built() {
                continue;
            }
            let Some(key) = self.district(id) else {
                continue;
            };
            if l.progress == 0 {
                if starts >= 4 {
                    continue;
                }
                let d = self.districts.get_mut(&key).unwrap();
                if let Some(i) = l.kind.service() {
                    if !matches!(l.kind, Clinic | School) && d.needs[i] == 0 {
                        continue;
                    }
                    d.needs[i] = d.needs[i].saturating_sub(1);
                } else if d.people >= 18
                    && d.needs[..2].iter().any(|n| *n > 0)
                    && !self.world.ticks.is_multiple_of(5)
                {
                    continue;
                }
                starts += 1;
            }
            changes.push(id)
        }
        if changes.is_empty() {
            return false;
        }
        for id in changes {
            self.world.lots.get_mut(&id).unwrap().progress += 1
        }
        self.census();
        true
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let bytes = serde_json::to_vec(&self.world).map_err(|e| e.to_string())?;
        let mut out = b"FO-LAND1".to_vec();
        out.extend(crc32fast::hash(&bytes).to_le_bytes());
        out.extend(bytes);
        Ok(out)
    }
    pub fn restore(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 12
            || data.len() > 2_000_000
            || &data[..8] != b"FO-LAND1"
            || data[8..12] != crc32fast::hash(&data[12..]).to_le_bytes()
        {
            return Err("Invalid meadow save".into());
        }
        let w: World = serde_json::from_slice(&data[12..]).map_err(|_| "Unreadable map")?;
        if w.seed != self.world.seed
            || w.ticks > u64::MAX / 2
            || w.lots.iter().any(|(&id, l)| {
                id >= SIZE
                    || l.progress > 6
                    || l.kind.road() && !l.built()
                    || matches!(l.kind, Erase | Inspect)
            })
        {
            return Err("Incompatible map".into());
        }
        self.world = w;
        self.undo.clear();
        self.redo.clear();
        self.rebuild();
        Ok(())
    }
}
pub fn verify(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    let mut c = City::new(seed, capacity);
    let at = |x, z| tile(x, z).unwrap();
    c.edit(at(5, 25), at(40, 25), Homes);
    for _ in 0..10 {
        c.step();
    }
    if c.total.people != 0 {
        return Err("Premature move-in".into());
    }
    c.edit(at(5, 26), at(40, 26), Road);
    for _ in 0..55 {
        c.step();
    }
    let pop = c.total.people;
    if pop <= 24 || c.total.needs.contains(&0) || c.total.dwarves == 0 || c.total.dwarves == pop {
        return Err("Variable housing and demand".into());
    }
    let saved = c.encode()?;
    c.edit(at(5, 26), at(40, 26), Erase);
    if !c.undo(false) || saved != c.encode()? || !c.undo(true) {
        return Err("Edit history".into());
    }
    c.restore(&saved)?;
    c.edit(at(5, 27), at(14, 27), Commerce);
    c.edit(at(18, 27), at(23, 27), Industry);
    c.edit(at(24, 27), at(29, 27), Farms);
    c.edit(at(30, 27), at(30, 27), Clinic);
    c.edit(at(31, 27), at(31, 27), School);
    for _ in 0..18 {
        c.step();
    }
    if c.total.open.contains(&0) {
        return Err("Services failed to open".into());
    }
    Ok(
        serde_json::json!({"tiles":SIZE,"people":pop,"households":c.total.households,"dwarves":c.total.dwarves,"open":c.total.open,"undo_redo":true}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn free_growth() {
        verify(46, [18, 12, 16, 30, 24]).unwrap();
    }
    #[test]
    fn separate_networks() {
        let mut c = City::new(46, [18, 12, 16, 30, 24]);
        c.edit(30, 36, Road);
        c.edit(40, 44, Road);
        c.edit(126, 132, Homes);
        c.edit(136, 137, Commerce);
        for _ in 0..15 {
            c.step();
        }
        assert_eq!(c.total.open[1], 0);
        c.edit(37, 39, Road);
        for _ in 0..10 {
            c.step();
        }
        assert!(c.total.open[1] > 0);
        let links = c.destinations(Commerce);
        assert_eq!(links[30], 31);
        c.edit(38, 38, Erase);
        assert_eq!(c.destinations(Commerce)[30], SIZE);
    }
}
