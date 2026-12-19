// East Ford. One tick is 12 game minutes. All commands commit at tick boundaries.
mod city;
mod growth;
pub use growth::*;
mod trial;
pub use city::*;
use observer_content::Founding;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub use trial::city_verify;
pub const DAY: u64 = 120;
pub const CAMP: u8 = 52;
pub const STORE: u8 = 64;
pub const WELL: u8 = 6;
pub const JUNCTION: u8 = 58;
pub const CELLS: u8 = 117;
pub const FIRST: [&str; 24] = [
    "Mira", "Jon", "Finn", "Oren", "Ada", "Tess", "Milo", "Nell", "Pip", "Rosa", "Hugh", "Lia",
    "Edda", "Tom", "May", "Bram", "Yrsa", "Gim", "Hilda", "Tor", "Dag", "Thora", "Orin", "Kel",
];
pub fn pos(id: u8) -> (i32, i32) {
    (i32::from(id % 13) * 2 - 12, i32::from(id / 13) * 2 - 8)
}
pub fn allowed(id: u8) -> bool {
    if id >= CELLS {
        return false;
    }
    let (x, z) = pos(id);
    !(x.abs() >= 10 && z.abs() >= 6 || x >= 6 && z >= 6 || x.abs() >= 12 && z != 0)
}
fn neighbors(id: u8) -> impl Iterator<Item = u8> {
    let (x, z) = pos(id);
    [id.wrapping_sub(13), id + 13, id.wrapping_sub(1), id + 1]
        .into_iter()
        .filter(move |&p| {
            let (a, b) = pos(p);
            allowed(p) && (x - a).abs() + (z - b).abs() == 2
        })
}
pub fn line(a: u8, b: u8) -> Result<Vec<u8>, String> {
    if a >= CELLS || b >= CELLS {
        return Err("Outside the charter".into());
    }
    let mut v = vec![a];
    let mut p = a;
    while p % 13 != b % 13 {
        p = if p % 13 < b % 13 { p + 1 } else { p - 1 };
        v.push(p)
    }
    while p != b {
        p = if p < b { p + 13 } else { p - 13 };
        v.push(p)
    }
    if v.iter().any(|&id| !allowed(id)) {
        return Err("Outside the right of way".into());
    }
    Ok(v)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Surface {
    Dirt,
    Cobble,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Road {
    pub material: Surface,
    pub closed: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Order {
    Lay(u8, u8, Surface),
    Close(u8),
    Gate,
    Dispatch,
    Paint(u8, u8, Option<Kind>),
    Automate,
    Zone(u8, Kind),
    Approve(u8),
    Cancel(u8),
    Sell(u8),
    Favorite(u8),
    Trial100,
}
impl Order {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lay(_, _, Surface::Dirt) => "Dirt road",
            Self::Lay(..) => "Cobblestone",
            Self::Close(_) => "Road restriction",
            Self::Paint(_, _, Some(k)) => k.zone(),
            Self::Paint(_, _, None) => "Erase zoning",
            Self::Automate => "Resume construction",
            Self::Zone(_, k) => k.name(),
            Self::Approve(_) => "Phase approved",
            Self::Cancel(_) => "Cancelled works",
            Self::Sell(_) => "Stone sold",
            Self::Favorite(_) => "Family bookmark",
            Self::Trial100 => "Population trial",
            Self::Gate => "Well gate",
            Self::Dispatch => "Scout dispatched",
        }
    }
}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Commit {
    pub id: u64,
    pub tick: u64,
    pub order: Order,
}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Town {
    pub city: City,
    pub seed: u32,
    pub charter: Founding,
    pub tick: u64,
    pub food: u32,
    pub roads: BTreeMap<u8, Road>,
    pub gate: bool,
    pub history: Vec<Commit>,
    pub pending: Vec<Commit>,
    pub scout: Option<u8>,
    pub inspected: bool,
    pub visits: u32,
}
impl Town {
    pub fn new(seed: u32, f: &Founding) -> Self {
        Self {
            city: City::new(24),
            seed,
            charter: f.clone(),
            tick: 0,
            food: f.food,
            roads: BTreeMap::new(),
            gate: false,
            history: vec![],
            pending: vec![],
            scout: None,
            inspected: false,
            visits: 0,
        }
    }
    pub fn resident_id(&self, i: usize) -> u64 {
        (u64::from(self.seed) << 32) | (i as u64 + 1)
    }
    pub fn open(&self, id: u8) -> bool {
        self.roads.get(&id).is_some_and(|r| !r.closed)
    }
    pub fn junction(&self, id: u8) -> bool {
        self.open(id) && neighbors(id).filter(|&x| self.open(x)).count() >= 3
    }
    pub fn path(&self, start: u8, end: u8) -> Option<Vec<u8>> {
        if !self.open(start) || !self.open(end) || (!self.gate && (start == WELL || end == WELL)) {
            return None;
        }
        let mut cost = [u32::MAX; CELLS as usize];
        let mut prev = [0u8; CELLS as usize];
        let mut q = BinaryHeap::new();
        q.push(Reverse((0, start)));
        cost[start as usize] = 0;
        while let Some(Reverse((c, u))) = q.pop() {
            if c != cost[u as usize] {
                continue;
            }
            if u == end {
                let mut v = vec![u];
                let mut a = u;
                while a != start {
                    a = prev[a as usize];
                    v.push(a)
                }
                v.reverse();
                return Some(v);
            }
            for p in neighbors(u).filter(|&x| self.open(x)) {
                let n = c + if self.roads[&p].material == Surface::Dirt {
                    2
                } else {
                    1
                };
                if n < cost[p as usize] {
                    cost[p as usize] = n;
                    prev[p as usize] = u;
                    q.push(Reverse((n, p)))
                }
            }
        }
        None
    }
    pub fn connected(&self) -> bool {
        self.path(CAMP, STORE).is_some()
            && self.path(CAMP, WELL).is_some()
            && self
                .roads
                .keys()
                .any(|&id| self.junction(id) && self.path(CAMP, id).is_some())
    }
    fn apply(&mut self, o: Order) -> Result<(), String> {
        match o {
            Order::Lay(a, b, material) => {
                for p in line(a, b)? {
                    if self.city.sites.contains_key(&p) {
                        return Err("Route crosses a reserved lot".into());
                    }
                    self.city.zones.remove(&p);
                    self.roads
                        .entry(p)
                        .and_modify(|r| r.material = material)
                        .or_insert(Road {
                            material,
                            closed: false,
                        });
                }
            }
            Order::Close(id) => {
                let r = self.roads.get_mut(&id).ok_or("Select a built road")?;
                r.closed = !r.closed;
            }
            Order::Gate => self.gate = !self.gate,
            Order::Dispatch => {
                if self.scout.is_some() {
                    return Err("Scout already out".into());
                }
                if !self.connected() {
                    return Err("Connect both sites and a junction first".into());
                }
                self.scout = Some(CAMP);
                self.inspected = false
            }
            other => self.city_order(other)?,
        }
        Ok(())
    }
    pub fn projected(&self) -> Self {
        let mut next = self.clone();
        for c in &self.pending {
            next.apply(c.order).expect("validated preview")
        }
        next
    }
    pub fn queue(&mut self, o: Order) -> Result<(), String> {
        if self.pending.len() >= 32 || self.history.len() + self.pending.len() >= 10000 {
            return Err("Order limit reached".into());
        }
        let mut projected = self.clone();
        for c in &self.pending {
            projected.apply(c.order)?
        }
        projected.apply(o)?;
        self.pending.push(Commit {
            id: (self.history.len() + self.pending.len() + 1) as u64,
            tick: self.tick + 1,
            order: o,
        });
        Ok(())
    }
    pub fn step(&mut self) {
        self.tick += 1;
        for c in std::mem::take(&mut self.pending) {
            self.apply(c.order).expect("validated order");
            self.history.push(c)
        }
        self.grow();
        self.city_tick();
        if let Some(id) = self.scout {
            if self.roads[&id].material == Surface::Dirt && self.tick % 2 == 1 {
                return;
            }
            let target = if self.inspected { STORE } else { WELL };
            if let Some(path) = self.path(id, target) {
                let p = *path.get(1).unwrap_or(&id);
                self.scout = Some(p);
                if p == WELL {
                    self.inspected = true
                }
                if p == STORE && self.inspected {
                    self.scout = None;
                    self.visits += 1
                }
            }
        }
    }
    pub fn advance(&mut self, n: u64) {
        for _ in 0..n {
            self.step()
        }
    }
    // Store the founding record, committed input log and uncommitted tail.
    // Reload by replaying inputs, never by reapplying a materialized transaction.
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let bytes = serde_json::to_vec(&(
            1u32,
            self.seed,
            &self.charter,
            self.tick,
            &self.history,
            &self.pending,
        ))
        .map_err(|e| e.to_string())?;
        let mut v = b"FO-A01".to_vec();
        v.extend(crc32fast::hash(&bytes).to_le_bytes());
        v.extend(bytes);
        Ok(v)
    }
    pub fn restore(bytes: &[u8], seed: u32, f: &Founding) -> Result<Self, String> {
        if bytes.len() < 10
            || bytes.len() > 4_000_000
            || &bytes[..6] != b"FO-A01"
            || crc32fast::hash(&bytes[10..]).to_le_bytes() != bytes[6..10]
        {
            return Err("Damaged save".into());
        }
        let (version, world, manifest, tick, history, pending): (
            u32,
            u32,
            Founding,
            u64,
            Vec<Commit>,
            Vec<Commit>,
        ) = serde_json::from_slice(&bytes[10..]).map_err(|_| "Invalid save")?;
        if version != 1 || world != seed || manifest != *f || tick > 10_000_000 {
            return Err("Different founding rules or world".into());
        }
        let mut s = Self::new(seed, f);
        for c in history {
            if c.tick == 0 || c.tick > tick || c.tick <= s.tick {
                return Err("Invalid commit order".into());
            }
            s.advance(c.tick - 1 - s.tick);
            s.queue(c.order)?;
            if s.pending.last() != Some(&c) {
                return Err("Invalid action ID".into());
            }
        }
        s.advance(tick - s.tick);
        for c in pending {
            s.queue(c.order)?;
            if s.pending.last() != Some(&c) {
                return Err("Invalid pending order".into());
            }
        }
        Ok(s)
    }
    pub fn save(&self, dir: &Path) -> Result<PathBuf, String> {
        let data = self.encode()?;
        if Self::restore(&data, self.seed, &self.charter)? != *self {
            return Err("Replay mismatch".into());
        }
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("ford-{:012}.sav", last(dir) + 1));
        let tmp = path.with_extension("part");
        let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(&data)
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(tmp, &path).map_err(|e| e.to_string())?;
        Ok(path)
    }
    pub fn load(&self, dir: &Path) -> Result<Self, String> {
        let p = dir.join(format!("ford-{:012}.sav", last(dir)));
        let data = fs::read(p).map_err(|_| "No readable East Ford save")?;
        Self::restore(&data, self.seed, &self.charter)
    }
}
fn last(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_prefix("ford-")?
                .strip_suffix(".sav")?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0)
}
pub fn verify(seed: u32, f: &Founding, dir: &Path) -> Result<serde_json::Value, String> {
    use Order::*;
    use Surface::*;
    let mut t = Town::new(seed, f);
    if t.queue(Lay(0, 1, Dirt)).is_ok() {
        return Err("outside charter accepted".into());
    }
    t.queue(Lay(CAMP, STORE, Dirt))?;
    t.queue(Lay(JUNCTION, WELL, Cobble))?;
    t.save(dir)?;
    let mut a = t.load(dir)?;
    a.step();
    if !a.junction(JUNCTION) || a.path(CAMP, STORE).is_none() || a.path(CAMP, WELL).is_some() {
        return Err("junction or wall".into());
    }
    a.queue(Gate)?;
    a.save(dir)?;
    let mut b = t.load(dir)?;
    b.advance(2);
    if !b.connected() || b.history.len() != 3 || !b.pending.is_empty() {
        return Err("lost or duplicated gate".into());
    }
    b.queue(Dispatch)?;
    b.queue(Close(JUNCTION))?;
    b.step();
    if b.path(CAMP, STORE).is_some() {
        return Err("closed link used".into());
    }
    b.advance(35);
    if b.visits != 0 || b.scout != Some(CAMP) {
        return Err("scout crossed closure".into());
    }
    b.queue(Close(JUNCTION))?;
    b.save(dir)?;
    let mut c = t.load(dir)?;
    c.advance(120);
    b.advance(120);
    if c != b || c.visits != 1 || c.food != f.food - 24 || c.history.len() != 6 {
        return Err("resume mismatch".into());
    }
    Ok(
        serde_json::json!({"seed":seed,"founders":FIRST.len(),"families":f.families.len(),"camp_spaces":f.shelters,"food_days":f.food/24,"available":f.crowns-f.hold,"wall_blocked":true,"closure_blocked":true,"commits":c.history.len(),"scout_rounds":c.visits,"pending_applied_once":true,"junction":JUNCTION}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corruption_and_world_mismatch() {
        let mut t = Town::new(46, &Founding::default());
        t.queue(Order::Gate).unwrap();
        let mut data = t.encode().unwrap();
        assert!(Town::restore(&data, 47, &t.charter).is_err());
        data[9] ^= 1;
        assert!(Town::restore(&data, 46, &t.charter).is_err())
    }
    #[test]
    fn reroute_and_resurface() {
        let mut t = Town::new(46, &Founding::default());
        for (a, b) in [(CAMP, STORE), (57, 70), (70, 72), (72, 59)] {
            t.queue(Order::Lay(a, b, Surface::Dirt)).unwrap()
        }
        t.queue(Order::Close(58)).unwrap();
        t.queue(Order::Lay(CAMP, STORE, Surface::Cobble)).unwrap();
        t.step();
        let path = t.path(CAMP, STORE).unwrap();
        assert!(path.contains(&71) && !path.contains(&58));
        assert_eq!(t.roads[&57].material, Surface::Cobble)
    }
}
