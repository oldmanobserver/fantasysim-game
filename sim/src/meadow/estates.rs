//! Single-click castles share one construction clock and local employment pool.
use super::*;
use std::collections::BTreeSet;
use CastleAction::{Floor, Gate, Hall, Moat, Stair, Store, Tower, Wall};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastleKind {
    Keep,
    Refuge,
    Citadel,
}
use CastleKind::*;
pub const CASTLES: &[(CastleKind, &str)] = &[
    (Keep, "Keep 3x3"),
    (Refuge, "Refuge 5x5"),
    (Citadel, "Citadel 7x7"),
];
impl CastleKind {
    pub fn price(self) -> i64 {
        match self {
            Keep => 900,
            Refuge => 1300,
            Citadel => 1800,
        }
    }
    pub fn size(self) -> u16 {
        match self {
            Keep => 3,
            Refuge => 5,
            Citadel => 7,
        }
    }
    pub(super) fn required(self) -> u8 {
        (self.size() / 2) as u8
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Estate {
    pub kind: CastleKind,
    pub gate: Id,
    pub staff: u8,
    pub(super) workers: Vec<u64>,
    pub visits: u32,
    pub patrol: Option<Id>,
    pub next: Option<Id>,
    pub stock: u8,
    // Carry partial patrol steps and crate progress through staffing changes and saves.
    #[serde(default)]
    progress: u16,
}
fn footprint(id: Id, k: CastleKind) -> Option<Vec<Id>> {
    let r = k.size() / 2;
    if id >= PLANE
        || id % SIDE < r
        || id / SIDE < r
        || id % SIDE + r >= SIDE
        || id / SIDE + r >= SIDE
    {
        return None;
    }
    let delta = r * (SIDE + 1);
    Some(area(id - delta, id + delta, Inspect))
}
fn directions(id: Id, k: CastleKind) -> [Id; 4] {
    let r = k.size() / 2;
    [id + r * SIDE, id - r * SIDE, id + r, id - r]
}
fn layout(id: Id, k: CastleKind, gate: Id) -> Vec<(Id, CastleAction, bool)> {
    let r = (k.size() / 2) as i32;
    let (dx, dz) = (
        (gate % SIDE) as i32 - (id % SIDE) as i32,
        (gate / SIDE) as i32 - (id / SIDE) as i32,
    );
    let front = dx.signum() + dz.signum() * i32::from(SIDE);
    let side = dz.signum() - dx.signum() * i32::from(SIDE);
    let mut pieces = vec![];
    for z in -r..=r {
        for x in -r..=r {
            let at = (i32::from(id) + x * side + z * front) as Id;
            let edge = x.abs().max(z.abs());
            let corner = x.abs() == z.abs();
            let kind = if at == gate {
                Gate
            } else if k == Citadel && edge == 3 {
                Moat
            } else if k == Keep {
                match (x, z) {
                    (0, 0) => Tower,
                    (_, -1) if corner => Tower,
                    (0, -1) => Stair,
                    (1, 0) => Store,
                    (-1, 0) => Hall,
                    _ => Wall,
                }
            } else if edge == 2 {
                if corner && (k == Citadel || z > 0) {
                    Tower
                } else if x == 0 && z == 2 {
                    Floor
                } else if k == Refuge && z < 0 {
                    Hall
                } else {
                    Wall
                }
            } else {
                match (x, z) {
                    (0, 0) => Stair,
                    (0, 1) => Floor,
                    (_, 1) => Store,
                    (_, _) if k == Citadel && x != 0 => Store,
                    _ => Hall,
                }
            };
            let vertical = if kind == Gate {
                dx == 0
            } else {
                (x.abs() > z.abs()) == (dx == 0)
            };
            pieces.push((at, kind, vertical));
            if kind == Stair || (edge <= 1 && z <= 0 && k != Keep) {
                pieces.push((
                    at + 3 * PLANE,
                    if kind == Stair { Floor } else { kind },
                    false,
                ))
            }
        }
    }
    pieces
}
impl City {
    pub fn estate_at(&self, id: Id) -> Option<Id> {
        if !matches!(floor(id), 0 | 3)
            || self.world.castle.estates.is_empty()
            || !self.castle_reserved(id)
        {
            return None;
        }
        let i = id % PLANE;
        self.world
            .castle
            .estates
            .range(i.saturating_sub(3 * (SIDE + 1))..=i + 3 * (SIDE + 1))
            .find_map(|(&center, e)| {
                let r = e.kind.size() / 2;
                ((i % SIDE).abs_diff(center % SIDE) <= r && (i / SIDE).abs_diff(center / SIDE) <= r)
                    .then_some(center)
            })
    }
    fn road_by(&self, i: Id) -> Option<Id> {
        adjacent(i).find(|&n| self.network[n as usize] != SIZE)
    }
    pub fn estate_entrance(&self, id: Id, k: CastleKind) -> Id {
        if footprint(id, k).is_none() {
            return id;
        }
        let sides = directions(id, k);
        let roads = |n: Id| self.network[n as usize] != SIZE;
        let mut gate = sides[0];
        let mut min = Id::MAX;
        for i in sides {
            let (dx, dz) = (
                (i % SIDE) as i32 - (id % SIDE) as i32,
                (i / SIDE) as i32 - (id / SIDE) as i32,
            );
            let across = dz.signum() - dx.signum() * i32::from(SIDE);
            let outside = i32::from(i) + dx.signum() + dz.signum() * i32::from(SIDE);
            for j in -(k.size() as i32 / 2)..=k.size() as i32 / 2 {
                let raw = outside + across * j;
                if (0..i32::from(PLANE)).contains(&raw)
                    && adjacent((i32::from(i) + across * j) as Id).any(|n| n == raw as Id)
                    && roads(raw as Id)
                    && j.unsigned_abs() < u32::from(min)
                {
                    min = j.unsigned_abs() as Id;
                    gate = i;
                }
            }
        }
        gate
    }
    fn frontage(&self, id: Id, e: &Estate) -> Option<Id> {
        self.road_by(e.gate).or_else(|| {
            footprint(id, e.kind)?
                .into_iter()
                .find_map(|i| self.road_by(i))
        })
    }
    pub fn estate_preview(&self, id: Id, k: CastleKind) -> Result<Vec<Id>, String> {
        if self.world.finance.available() < k.price() {
            return Err("Insufficient funds. Open Treasury to review borrowing.".into());
        }
        let cells = footprint(id, k).ok_or("Center the castle on the surface within the map")?;
        if cells.iter().any(|&i| {
            !self.vertical_clear(i)
                || !self.can_zone(i, Homes)
                || self.castle_reserved(i)
                || self.world.lots.get(&i).is_some_and(|p| {
                    p.kind.road()
                        || p.progress > 0
                        || self.root(i) != i
                        || self.world.plots.contains_key(&i)
                })
                || self.world.strata.terrain.contains(&(i + 3 * PLANE))
                || self.castle_reserved(i + 3 * PLANE)
        }) {
            return Err("Needs open land or unclaimed zones. Keep roads outside.".into());
        }
        Ok(cells)
    }
    pub fn place_estate(&mut self, id: Id, k: CastleKind) -> Result<(), String> {
        self.place_estate_with(id, k, CivicPlan::default())
    }
    pub fn place_estate_with(
        &mut self,
        id: Id,
        k: CastleKind,
        plan: CivicPlan,
    ) -> Result<(), String> {
        if !plan.valid() {
            return Err("Invalid civic plan".into());
        }
        let cells = self.estate_preview(id, k)?;
        let plan = self.civic_design(id, plan);
        let gate = self.estate_entrance(id, k);
        self.checkpoint();
        self.finance_charge(k.price());
        self.world.civics.insert(id, plan);
        for i in cells {
            self.world.lots.remove(&i);
            self.world.zoning.remove(i);
        }
        for (i, kind, vertical) in layout(id, k, gate) {
            let recovered = self.world.strata.stone.min(kind.cost());
            self.world.strata.stone -= recovered;
            let mut p = CastlePart::draft(kind, vertical);
            p.approved = true;
            p.recovered = recovered;
            self.world.castle.parts.insert(i, p);
        }
        self.world.castle.estates.insert(
            id,
            Estate {
                kind: k,
                gate,
                staff: 0,
                workers: vec![],
                visits: 0,
                patrol: None,
                next: None,
                stock: 0,
                progress: 0,
            },
        );
        self.rebuild();
        Ok(())
    }
    pub(super) fn remove_estate(&mut self, root: Id) {
        if let Some(e) = self.world.castle.estates.remove(&root) {
            self.remember_castle(root, &e);
            self.world.civics.remove(root);
            for (i, _, _) in layout(root, e.kind, e.gate) {
                if let Some(p) = self.world.castle.parts.remove(&i) {
                    self.world.strata.stone += p.recovered;
                }
            }
        }
    }
    pub fn erase_estate(&mut self, id: Id) -> Result<(), String> {
        let root = self.estate_at(id).ok_or("Select a castle")?;
        self.checkpoint();
        self.remove_estate(root);
        self.rebuild();
        Ok(())
    }
    pub(super) fn waiting_estates(&self) -> BTreeSet<Id> {
        let mut wait = BTreeSet::new();
        for (&id, e) in &self.world.castle.estates {
            if !self.world.castle.parts[&id].built && self.frontage(id, e).is_none() {
                wait.extend(layout(id, e.kind, e.gate).into_iter().map(|(i, _, _)| i));
            }
        }
        wait
    }
    pub fn castle_job(&self, worker: u64) -> Option<CastleKind> {
        self.world
            .castle
            .estates
            .values()
            .find(|e| e.workers.contains(&worker))
            .map(|e| e.kind)
    }
    pub fn estate_workers(&self) -> BTreeSet<u64> {
        self.world
            .castle
            .estates
            .values()
            .flat_map(|e| e.workers.iter().copied())
            .collect()
    }
    pub fn estate_road(&self, root: Id) -> Option<Id> {
        self.frontage(root, self.world.castle.estates.get(&root)?)
    }
    pub fn estate_staff(&mut self) {
        if self.world.castle.estates.is_empty() {
            return;
        }
        let mut pool = BTreeMap::<Id, Vec<u64>>::new();
        for (&rid, r) in &self.world.economy.residents {
            if !self.working_age(rid) || self.on_duty(rid) || self.riding(rid) || r.job.is_some() {
                continue;
            }
            if let Some(d) = self.district(r.home) {
                pool.entry(d).or_default().push(rid)
            }
        }
        let mut estates = std::mem::take(&mut self.world.castle.estates);
        for (&id, e) in &mut estates {
            let road = self.frontage(id, e);
            let key = road.map_or(SIZE, |n| self.network[n as usize]);
            let pool = pool.entry(key).or_default();
            let plan = self.world.civics.get(id);
            let required = usize::from(e.kind.required());
            e.workers.clear();
            if self.world.castle.parts[&id].built {
                while e.workers.len() < required {
                    let Some(i) = pool
                        .iter()
                        .rposition(|r| plan.permits(self.world.economy.residents[r].ancestry))
                    else {
                        break;
                    };
                    e.workers.push(pool.remove(i));
                }
                e.workers.reverse();
            }
            e.staff = e.workers.len() as u8;
            if e.staff == 0 || e.kind != Keep {
                e.patrol = None;
                e.next = None;
            } else if e.patrol.is_none_or(|i| self.network[i as usize] != key)
                || e.next.is_none_or(|i| self.network[i as usize] != key)
            {
                e.patrol = road;
                e.next = road;
            }
        }
        self.world.castle.estates = estates;
    }
    pub(super) fn store_limit(&self, id: Id) -> u8 {
        if self.world.civics.get(id).style == 2 {
            (6 + 6 * self.castle_bonus(id) / 100) as u8
        } else {
            6
        }
    }
    pub(super) fn refuge_places(&self, id: Id) -> u32 {
        if matches!(self.world.civics.get(id).style, 1 | 4) {
            24 + 24 * self.castle_bonus(id) / 100
        } else {
            24
        }
    }
    pub fn estate_step(&mut self) {
        self.estate_staff();
        if self.world.castle.estates.is_empty() {
            return;
        }
        let active: Vec<_> = self
            .world
            .castle
            .estates
            .iter()
            .filter_map(|(&id, e)| (e.staff > 0).then_some(id))
            .collect();
        for id in active {
            let style = self.world.civics.get(id).style;
            let bonus = self.castle_bonus(id) as u16;
            let cap = self.store_limit(id);
            let e = self.world.castle.estates.get_mut(&id).unwrap();
            if e.kind == Keep {
                if style == 1 {
                    e.progress += bonus;
                }
                let steps = 1 + e.progress / 100;
                e.progress %= 100;
                for _ in 0..steps {
                    if let (Some(old), Some(at)) = (e.patrol, e.next) {
                        e.patrol = Some(at);
                        let mut roads =
                            adjacent(at).filter(|&n| self.network[n as usize] != SIZE && n != old);
                        e.next = Some(roads.next().unwrap_or(old));
                    }
                }
            }
            if e.staff != e.kind.required() {
                continue;
            }
            if e.kind == Citadel {
                if e.stock >= cap {
                    continue;
                }
                e.progress += 100 + if matches!(style, 1 | 4) { bonus } else { 0 };
                if e.progress < 800 {
                    continue;
                }
                e.progress -= 800;
                e.stock += 1;
                e.visits = e.visits.saturating_add(1);
            } else if self.world.ticks.is_multiple_of(8) {
                e.visits = e.visits.saturating_add(1);
            }
            if e.kind == Keep {
                // Patrol waypoints just advanced. Plan the next leg against the
                // saved waypoint without moving the guard a second time.
                if let Some((who, goal)) = self.estate_round(id) {
                    if let Some(r) = self
                        .world
                        .economy
                        .residents
                        .get(&who)
                        .filter(|r| r.target == Some(id))
                    {
                        let at = r.at;
                        let next = self.route_step(at, goal, false);
                        let worker = self.world.economy.residents.get_mut(&who).unwrap();
                        worker.next = next.unwrap_or(at);
                        worker.blocked = next.is_none();
                    }
                }
            }
        }
    }
    // Only the strongest connected castle of a given specialty contributes.
    pub(super) fn estate_bonus_for(&self, district: Id, k: CastleKind, style: u8) -> u32 {
        if district == SIZE {
            return 0;
        }
        self.connected_estates(district, k)
            .filter(|&id| self.world.civics.get(id).style == style)
            .map(|id| self.castle_bonus(id))
            .max()
            .unwrap_or_default()
    }
    fn connected_estates(&self, d: Id, k: CastleKind) -> impl Iterator<Item = Id> + '_ {
        self.world
            .castle
            .estates
            .iter()
            .filter_map(move |(&id, e)| {
                (e.kind == k
                    && e.staff == k.required()
                    && self
                        .frontage(id, e)
                        .is_some_and(|n| self.network[n as usize] == d))
                .then_some(id)
            })
    }
    pub(super) fn night_watch(&self, id: u64) -> bool {
        self.world
            .castle
            .estates
            .values()
            .any(|e| e.kind == Keep && e.workers.first() == Some(&id))
    }
    pub fn watch_worker(&self, root: Id) -> Option<u64> {
        let e = self.world.castle.estates.get(&root)?;
        (e.kind == Keep)
            .then(|| e.workers.first().copied())
            .flatten()
    }
    pub fn estate_round(&self, root: Id) -> Option<(u64, Id)> {
        let estate = self.world.castle.estates.get(&root)?;
        let who = *estate.workers.first()?;
        let gate = self.estate_road(root)?;
        if estate.kind != Keep
            || !night_round(self.minute())
            || self.on_duty(who)
            || self.riding(who)
        {
            return None;
        }
        let goal = if self
            .world
            .economy
            .residents
            .get(&who)
            .is_some_and(|r| r.target == Some(root))
        {
            estate.patrol.unwrap_or(gate)
        } else {
            gate
        };
        Some((who, goal))
    }
    pub fn estate_watch(&self, road: Id) -> u16 {
        self.connected_estates(self.network[road as usize], Keep)
            .filter(|&root| {
                self.world.castle.estates[&root]
                    .workers
                    .iter()
                    .any(|&id| !self.on_duty(id) && !self.riding(id))
            })
            .count() as u16
            * 2
    }
    pub fn estate_supply(&mut self, road: Id) -> bool {
        let first = self
            .connected_estates(self.network[road as usize], Citadel)
            .find(|i| self.world.castle.estates[i].stock > 0);
        if let Some(i) = first {
            self.world.castle.estates.get_mut(&i).unwrap().stock -= 1;
            true
        } else {
            false
        }
    }
    pub(super) fn estate_beds(&self, d: Option<Id>) -> u32 {
        self.world
            .castle
            .estates
            .iter()
            .filter(|&(&id, e)| {
                e.kind == Refuge
                    && e.staff == 2
                    && self
                        .frontage(id, e)
                        .is_some_and(|n| d.is_none_or(|d| self.network[n as usize] == d))
            })
            .map(|(&id, _)| self.refuge_places(id))
            .sum()
    }
    pub fn estate_info(&self, id: Id) -> Vec<String> {
        let Some(root) = self.estate_at(id) else {
            return vec![];
        };
        let e = &self.world.castle.estates[&root];
        let p = self.world.castle.parts[&root];
        let goal = e.kind.required();
        let mut lines = vec![
            format!("{:?}   {}x{}", e.kind, e.kind.size(), e.kind.size()),
            if self.frontage(root, e).is_none() {
                "Needs a road along one side".into()
            } else if !p.built {
                format!("Construction   {} / 4", p.progress)
            } else if e.staff < goal {
                "Needs local workers".into()
            } else {
                "In service".into()
            },
            format!("Local staff   {} / {goal}", e.staff),
        ];
        lines.extend(match e.kind {
            Keep => [
                if e.staff == goal {
                    "Patrol   +2 local defense"
                } else {
                    "Patrol   off duty"
                }
                .into(),
                format!("Watch shifts   {}", e.visits),
            ],
            Refuge => [
                if e.staff == goal {
                    format!("Relief   +{} shelter places", self.refuge_places(root))
                } else {
                    "Relief   waiting for staff".into()
                },
                format!("Relief shifts   {}", e.visits),
            ],
            Citadel => [
                format!(
                    "Guard supplies   {} / {}",
                    e.stock,
                    self.store_limit(root).max(e.stock)
                ),
                format!(
                    "Packed {}   /   Used {}",
                    e.visits,
                    e.visits.saturating_sub(u32::from(e.stock))
                ),
            ],
        });
        if let Some(road) = self.frontage(root, e) {
            lines.push(format!(
                "Access   Road {}, {}",
                road % SIDE + 1,
                road / SIDE + 1
            ));
        }
        if !e.workers.is_empty() {
            lines.push(format!(
                "Residents   {}",
                e.workers
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if e.staff < goal && p.built && self.frontage(root, e).is_some() {
            lines.push("Connect more homes for staff".into());
        }
        lines
    }
    pub(super) fn valid_estates(&self) -> bool {
        let mut seen = BTreeSet::new();
        let mut workers = BTreeSet::new();
        self.world.castle.estates.iter().all(|(&id, e)| {
            let Some(p) = self.world.castle.parts.get(&id) else {
                return false;
            };
            footprint(id, e.kind).is_some()
                && directions(id, e.kind).contains(&e.gate)
                && e.staff <= e.kind.required()
                && usize::from(e.staff) == e.workers.len()
                && e.workers.iter().all(|i| {
                    workers.insert(i)
                        && self
                            .world
                            .economy
                            .residents
                            .get(i)
                            .is_some_and(|r| r.job.is_none())
                })
                && e.stock
                    <= if self.world.civics.get(id).style == 2 {
                        8
                    } else {
                        6
                    }
                && e.progress
                    < match e.kind {
                        Keep => 100,
                        Refuge => 1,
                        Citadel => 800,
                    }
                && (e.kind == Citadel || e.stock == 0)
                && [e.patrol, e.next].into_iter().flatten().all(|i| i < PLANE)
                && layout(id, e.kind, e.gate)
                    .into_iter()
                    .all(|(i, kind, vertical)| {
                        seen.insert(i)
                            && self.world.castle.parts.get(&i).is_some_and(|a| {
                                a.kind == kind
                                    && a.vertical == vertical
                                    && a.progress == p.progress
                                    && a.approved
                                    && !a.closed
                            })
                    })
        })
    }
}

pub fn estate_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(44, 48).unwrap();
    let roots = [road - 2 * SIDE, road + 6 - 3 * SIDE, road + 14 - 4 * SIDE];
    c.edit(road - SIDE * 7 - 2, road - SIDE + 18, Homes);
    let paint = c.world.clone();
    c.place_estate(roots[0], Keep)?;
    if !c.undo(false) || c.world != paint || !c.undo(true) {
        return Err("Castle undo lost zoning".into());
    }
    for (i, k) in [(1, Refuge), (2, Citadel)] {
        c.place_estate(roots[i], k)?;
    }
    if c.place_estate(roots[0], Keep).is_ok() {
        return Err("Castle overlap".into());
    }
    c.step();
    if c.world.castle.parts.values().any(|p| p.progress != 0) {
        return Err("Construction without access".into());
    }
    c.edit(road - 2, road + 18, Road);
    c.edit(road + SIDE, road + SIDE + 18, Homes);
    for _ in 0..24 {
        c.step();
    }
    if c.estate_workers().len() != 6
        || !c.valid_estates()
        || c.estate_watch(road) != 2
        || c.estate_beds(None) < 30
        || !c.estate_supply(road)
    {
        return Err(format!(
            "Missing castle services {:?}",
            c.world.castle.estates
        ));
    }
    let mut other = City::new(c.world.seed, c.capacity);
    other.restore(&c.encode()?)?;
    for _ in 0..12 {
        c.step();
        other.step();
    }
    if c.world != other.world {
        return Err("Castle replay diverged".into());
    }
    let beds = c.estate_beds(None);
    let visits: Vec<_> = roots
        .iter()
        .map(|id| c.world.castle.estates[id].visits)
        .collect();
    if c.edit(roots[0] - 1, roots[2] + 1, Erase) == 0
        || !c.world.castle.estates.is_empty()
        || !c.world.castle.parts.is_empty()
    {
        return Err("Castle drag erase failed".into());
    }
    Ok(
        serde_json::json!({"types":3,"shifts":visits,"replay":true,"staff":6,"shelter":beds,"defense":2}),
    )
}
#[test]
fn specialty_castles() {
    estate_check().unwrap();
}
#[test]
fn estate_constraints() {
    let mut c = City::new(1, [10; 5]);
    let a = tile(12, 12).unwrap();
    c.edit(a - SIDE * 2, a - SIDE * 2 + 4, Road);
    assert!(c.place_estate(0, Keep).is_err());
    assert!(c.place_estate(a, Refuge).is_err());
    assert_eq!(c.estate_entrance(a, Keep), a - SIDE);
    c.place_estate(a, Keep).unwrap();
    c.restore(&c.encode().unwrap()).unwrap();
    c.erase_estate(a + 3 * PLANE + SIDE).unwrap();
    assert!(c.world.castle.parts.is_empty());
    c.build_layer(a + PLANE, a + PLANE, Build::Stairs).unwrap();
    assert!(c.place_estate(a, Keep).is_err());
}

#[test]
fn local_drill_uses_staffed_castles_without_manual_waypoints() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(40, 45).unwrap();
    c.edit(road, road + 20, Road);
    c.edit(road + SIDE, road + SIDE + 12, Homes);
    let roots = [
        road + 2 - 2 * SIDE,
        road + 8 - 3 * SIDE,
        road + 16 - 4 * SIDE,
    ];
    for (&i, &(kind, _)) in roots.iter().zip(CASTLES) {
        c.place_estate(i, kind).unwrap();
    }
    for _ in 0..48 {
        c.step();
    }
    let staff = c.estate_workers();
    assert_eq!(staff.len(), 6);
    let stores = c.world.castle.estates[&roots[2]].stock;
    c.defense_action(0, DefenseAction::Start).unwrap();
    assert_eq!(c.world.defense.rally, c.estate_road(roots[0]));
    assert_eq!(c.world.defense.shelter, c.estate_road(roots[1]));
    for _ in 0..4 {
        c.step();
    }
    assert_eq!(staff, c.estate_workers());
    assert!(staff.iter().all(|&i| !c.on_duty(i)));
    assert_eq!(stores - 1, c.world.castle.estates[&roots[2]].stock);
    let save = c.encode().unwrap();
    c.restore(&save).unwrap();
    c.defense_action(0, DefenseAction::Release).unwrap();
    let before = c.world.clone();
    assert!(c.edit(roots[0], roots[2], Erase) > 0);
    assert!(c.world.castle.estates.is_empty());
    assert!(c.undo(false));
    assert_eq!(c.world, before);
}

#[test]
fn castle_service_returns_without_rebuilding() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(48, 48).unwrap();
    let keep = road - 2 * SIDE;
    c.edit(road, road + 9, Road);
    c.place_estate(keep, Keep).unwrap();
    c.edit(road + 4 + SIDE, road + 9 + SIDE, Homes);
    for _ in 0..16 {
        c.step();
    }
    assert_eq!(c.estate_watch(road), 2);
    let shifts = c.world.castle.estates[&keep].visits;
    c.edit(road + 3, road + 3, Erase);
    assert_eq!(c.estate_watch(road), 0);
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(c.world.castle.estates[&keep].visits, shifts);
    c.edit(road + 3, road + 3, Road);
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(c.estate_watch(road), 2);
    assert_eq!(c.world.castle.estates[&keep].visits, shifts + 1);
}

#[test]
fn staffed_castle_variants_keep_local_capacity_and_replay() {
    for style in 1..=4 {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let road = tile(40, 45).unwrap();
        c.edit(road, road + 20, Road);
        c.edit(road + SIDE, road + SIDE + 12, Homes);
        let roots = [
            road + 2 - 2 * SIDE,
            road + 8 - 3 * SIDE,
            road + 16 - 4 * SIDE,
        ];
        for (&i, &(kind, _)) in roots.iter().zip(CASTLES) {
            c.place_estate_with(
                i,
                kind,
                CivicPlan {
                    style,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(c.castle_bonus(i), 0);
        }
        for _ in 0..96 {
            c.step();
        }
        let net = c.network[road as usize];
        for (&i, &(kind, _)) in roots.iter().zip(CASTLES) {
            assert!(c.castle_bonus(i) > 0);
            assert_eq!(c.estate_bonus_for(net, kind, style), c.castle_bonus(i));
            assert_eq!(c.estate_bonus_for(SIZE, kind, style), 0);
        }
        let beds = c.estate_beds(Some(net));
        match style {
            1 => assert!(beds >= 30),
            4 => assert!(beds > 24),
            _ => assert_eq!(beds, 24),
        }
        let stock = c.world.castle.estates[&roots[2]].stock;
        if style == 2 {
            assert!(stock > 6)
        } else {
            assert_eq!(stock, 6)
        }
        c.restore(&c.encode().unwrap()).unwrap();
        let mut other = c.clone();
        for _ in 0..8 {
            c.estate_supply(road);
            other.estate_supply(road);
            c.step();
            other.step();
        }
        assert_eq!(c.world, other.world);
    }
}
fn night_round(minute: u16) -> bool {
    !(360..1200).contains(&minute)
}
#[test]
fn watch_crosses_midnight_with_recovery_time() {
    assert!(night_round(1200) && night_round(359) && night_round(0));
    assert!(!night_round(360) && !night_round(1199));
}
#[test]
fn keep_worker_recovers_after_round() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(48, 48).unwrap();
    let root = road - 2 * SIDE;
    c.edit(road, road + 9, Use::Road);
    c.place_estate(root, Keep)?;
    c.edit(road + 4 + SIDE, road + 9 + SIDE, Use::Homes);
    for _ in 0..385 {
        c.step();
    }
    let id = c.watch_worker(root).ok_or("No watch")?;
    assert_eq!(c.daily_action_at(id, 540), "Sleeping");
    assert_ne!(c.daily_action_at(id, 1260), "Sleeping");
    c.restore(&c.encode()?)?;
    while c.minute() != 600 {
        c.step();
    }
    assert_eq!(c.daily_action(id), "Sleeping");
    Ok(())
}
