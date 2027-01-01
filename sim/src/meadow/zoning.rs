//! A use reserves land. Community controls applications, never travel or employment.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneRule {
    /// Human = 1, dwarf = 2, elf = 4.
    pub mask: u8,
    /// Open, preferred, restricted.
    pub mode: u8,
    /// Auto, surface, underground, canopy.
    pub habitat: u8,
    pub density: u8,
    /// Surface architecture independent of who may move in. 0 follows the household.
    #[serde(default, skip_serializing_if = "auto_facade")]
    pub facade: u8,
    /// Exclusive, same community, shared.
    #[serde(default)]
    pub vertical: u8,
    pub extraction: bool,
}
fn auto_facade(value: &u8) -> bool {
    *value == 0
}
impl Default for ZoneRule {
    fn default() -> Self {
        Self {
            mask: 7,
            mode: 0,
            habitat: 0,
            density: 0,
            facade: 0,
            vertical: 0,
            extraction: false,
        }
    }
}
impl ZoneRule {
    fn valid(self) -> bool {
        self.mask != 0
            && self.mode <= 2
            && self.habitat <= 3
            && self.density <= 3
            && self.facade <= 8
            && self.vertical <= 2
    }
    fn compatible(self, id: Id, k: Use) -> bool {
        self.valid()
            && (self.habitat == 0 || Id::from(self.habitat) == floor(id) + 1)
            && (!self.extraction || k == Industry)
    }
    fn community(self) -> Self {
        Self {
            mask: self.mask,
            mode: self.mode,
            ..Self::default()
        }
    }
    pub(super) fn eligible(self, roots: u8) -> bool {
        self.mode != 2 || self.mask & roots != 0
    }
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Zoning {
    rules: BTreeMap<Id, ZoneRule>,
    inherited: std::collections::BTreeSet<Id>,
    // Anchor the district rule to its roads so both halves retain it after a split.
    roads: BTreeMap<Id, ZoneRule>,
    groups: BTreeMap<u8, String>,
    pub(super) operators: BTreeMap<Id, u8>,
    pub(super) stock: BTreeMap<Id, u16>,
    // Stone, ore, resin, coats and wares staged at the freight market.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(super) imports: BTreeMap<Id, [u16; 5]>,
}
impl Zoning {
    pub(super) fn remove(&mut self, id: Id) {
        self.clear_paint(id);
        self.operators.remove(&id);
        self.stock.remove(&id);
        self.imports.remove(&id);
        self.roads.remove(&id);
    }
    pub(super) fn clear_paint(&mut self, id: Id) {
        self.rules.remove(&id);
        self.inherited.remove(&id);
    }
    pub(super) fn paint(&mut self, id: Id, r: ZoneRule) {
        if r != ZoneRule::default() {
            self.rules.insert(id, r);
        }
    }
}
fn private(k: Use) -> bool {
    matches!(k, Homes | Commerce | Industry | Farms)
}
fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 18
        && name.bytes().all(|c| c.is_ascii_graphic() || c == b' ')
}
impl City {
    pub fn group_name(&self, mask: u8) -> Option<&str> {
        self.world.zoning.groups.get(&mask).map(String::as_str)
    }
    pub fn name_group(&mut self, mask: u8, name: &str) -> bool {
        let name = name.trim();
        if mask == 0 || !valid_name(name) {
            return false;
        }
        self.checkpoint();
        self.world.zoning.groups.insert(mask, name.into());
        true
    }
    pub fn custom_rule(&self, id: Id) -> bool {
        self.world.zoning.rules.contains_key(&id) && !self.world.zoning.inherited.contains(&id)
    }
    pub fn rule_source(&self, id: Id) -> &'static str {
        if self.custom_rule(id) {
            "Parcel"
        } else if self.district_rule(id).is_some() {
            "District"
        } else {
            "Default"
        }
    }
    fn district_rule(&self, id: Id) -> Option<ZoneRule> {
        let roads = &self.world.zoning.roads;
        if roads.is_empty() || id >= SIZE {
            return None;
        }
        let key = self.district(id)?;
        roads
            .get(&key)
            .or_else(|| {
                roads
                    .iter()
                    .find(|(r, _)| self.network[**r as usize] == key)
                    .map(|(_, v)| v)
            })
            .copied()
    }
    pub fn zone_rule(&self, id: Id) -> ZoneRule {
        let id = if id < SIZE {
            self.root(id)
        } else {
            return ZoneRule::default();
        };
        let z = &self.world.zoning;
        let mut r = z.rules.get(&id).copied().unwrap_or_default();
        if !self.custom_rule(id) {
            if let Some(default) = self.district_rule(id) {
                r.mask = default.mask;
                r.mode = default.mode;
            }
        }
        r
    }
    pub fn set_district_rule(&mut self, id: Id, rule: ZoneRule) -> usize {
        if id >= SIZE || !rule.valid() {
            return 0;
        }
        let Some(key) = self.district(id) else {
            return 0;
        };
        let roads: Vec<_> = self
            .world
            .lots
            .iter()
            .filter_map(|(&i, l)| (l.kind.road() && self.network[i as usize] == key).then_some(i))
            .collect();
        self.checkpoint();
        for &i in &roads {
            self.world.zoning.roads.insert(i, rule.community());
        }
        roads.len()
    }
    /// Adjacent properties in the same zone. A road, different policy or use ends a group.
    pub fn zone_group(&self, id: Id) -> Vec<Id> {
        let Some(lot) = self.world.lots.get(&id).filter(|l| private(l.kind)) else {
            return vec![];
        };
        let root = self.root(id);
        let rule = self.zone_rule(root);
        let mut seen = std::collections::BTreeSet::from([root]);
        let mut queue = vec![root];
        while let Some(h) = queue.pop() {
            for i in self.property(h).into_iter().flat_map(adjacent) {
                let r = self.root(i);
                if !seen.contains(&r)
                    && self.world.lots.get(&r).is_some_and(|l| l.kind == lot.kind)
                    && self.zone_rule(r) == rule
                    && self.rule_source(r) == self.rule_source(root)
                {
                    seen.insert(r);
                    queue.push(r);
                }
            }
        }
        seen.into_iter().collect()
    }

    pub fn set_zone_group(&mut self, id: Id, rule: ZoneRule) -> usize {
        let group = self.zone_group(id);
        if group.is_empty() || !group.iter().all(|&r| self.can_set_rule(r, rule)) {
            return 0;
        }
        self.checkpoint();
        for &r in &group {
            self.write_rule(r, rule);
        }
        group.len()
    }

    /// The compact map and cellar rules still use three structural
    /// traditions. Near-detail ornament and furnishings follow all peoples.
    pub fn house_craft(&self, id: Id) -> u8 {
        let rule = self.zone_rule(id);
        if rule.facade != 0 && floor(id) == 0 {
            return rule.facade - 1;
        }
        let roots = self.home_ancestry(id);
        if roots == 0 {
            return self.home_design(id);
        }
        let count = roots.count_ones();
        let pick = u32::from(id) % count;
        (0..8)
            .filter(|&bit| roots & (1 << bit) != 0)
            .nth(pick as usize)
            .unwrap_or_default()
    }
    pub fn home_design(&self, id: Id) -> u8 {
        let r = self.zone_rule(id);
        if floor(id) == 0 && r.facade > 0 {
            match r.facade {
                2 => 1,
                3 => 2,
                _ => 0,
            }
        } else {
            self.operator(id)
        }
    }

    fn can_set_rule(&self, id: Id, rule: ZoneRule) -> bool {
        let Some(l) = self.world.lots.get(&id) else {
            return false;
        };
        private(l.kind)
            && rule.compatible(id, l.kind)
            && self
                .property(id)
                .into_iter()
                .all(|i| self.permits_vertical(i, rule))
            && (self.world.lots[&self.root(id)].progress == 0
                || rule.extraction == self.extraction(id))
    }
    fn write_rule(&mut self, id: Id, rule: ZoneRule) {
        for cell in self.property(id) {
            self.world.zoning.inherited.remove(&cell);
            self.world.zoning.rules.insert(cell, rule);
        }
    }
    pub fn set_rule(&mut self, id: Id, rule: ZoneRule) -> bool {
        if !self.can_set_rule(id, rule) {
            return false;
        }
        self.checkpoint();
        self.write_rule(id, rule);
        true
    }
    pub fn clear_rule(&mut self, id: Id) -> bool {
        if !self.custom_rule(id)
            || !self.property(id).into_iter().all(|i| {
                self.permits_vertical(
                    i,
                    ZoneRule {
                        mode: 0,
                        ..self.zone_rule(id)
                    },
                )
            })
        {
            return false;
        }
        self.checkpoint();
        for cell in self.property(id) {
            self.world.zoning.inherited.insert(cell);
        }
        true
    }
    pub fn allows(&self, id: Id, species: u8) -> bool {
        species < 8 && self.zone_rule(id).eligible(1 << species)
    }
    pub fn habitat(&self, id: Id) -> u8 {
        self.zone_rule(id).habitat
    }
    pub fn extraction(&self, id: Id) -> bool {
        self.zone_rule(id).extraction
    }
    pub fn operator(&self, id: Id) -> u8 {
        if id >= SIZE {
            return 0;
        }
        let id = self.root(id);
        self.world
            .origins
            .get(&id)
            .or_else(|| self.world.zoning.operators.get(&id))
            .copied()
            .unwrap_or_else(|| {
                self.select_operator(
                    id,
                    match floor(id) {
                        1 => 1,
                        2 => 2,
                        _ => 0,
                    },
                )
            })
            % 3
    }
    pub(super) fn select_operator(&self, id: Id, pick: u8) -> u8 {
        let r = self.zone_rule(id);
        if r.mode == 0 || (r.mode == 1 && (u32::from(id) ^ self.world.seed).is_multiple_of(4)) {
            return pick;
        }
        if r.mask & (if pick == 3 { 3 } else { 1 << pick }) != 0 {
            return pick;
        }
        let offset = (u32::from(id) + self.world.seed % 3) % 3;
        (0..3)
            .map(|i| ((i + offset) % 3) as u8)
            .find(|i| r.mask & (1 << i) != 0)
            .unwrap_or(0)
    }
    pub fn site_label(&self, id: Id) -> &'static str {
        let Some(l) = self.world.lots.get(&id) else {
            return "Vacant";
        };
        let race = match (self.operator(id), floor(id)) {
            (0, 1) => 1,
            (0, 2) => 2,
            (s, _) => s,
        } as usize;
        match l.kind {
            Homes => match floor(id) {
                1 => "Stone hall",
                2 => "Treehouse",
                _ => ["Cottage", "Stone cottage", "Elven cottage"][self.home_design(id) as usize],
            },
            Industry if self.extraction(id) => ["Quarry", "Ore mine", "Resin grove"][race],
            Industry => ["Workshop", "Forge", "Woodcraft studio"][race],
            Commerce => ["Shop", "Gem exchange", "Canopy market"][race],
            Farms => ["Farm", "Mushroom farm", "Orchard"][race],
            _ => l.kind.label(),
        }
    }
    pub(super) fn valid_zoning(&self) -> bool {
        let z = &self.world.zoning;
        let lots = &self.world.lots;
        z.inherited.iter().all(|i| z.rules.contains_key(i))
            && z.rules.iter().all(|(&i, &r)| {
                lots.get(&i)
                    .is_some_and(|l| private(l.kind) && r.compatible(i, l.kind))
            })
            && z.roads.iter().all(|(i, r)| {
                r.valid() && *r == r.community() && lots.get(i).is_some_and(|l| l.kind.road())
            })
            && z.groups.iter().all(|(m, n)| *m != 0 && valid_name(n))
            && z.operators.iter().all(|(i, &s)| {
                s < 3
                    && lots.get(i).is_some_and(|l| {
                        matches!(l.kind, Industry | Commerce | Farms) && l.progress > 0
                    })
            })
            && z.imports.iter().all(|(id, n)| {
                n.iter().all(|v| *v <= 96)
                    && lots
                        .get(id)
                        .is_some_and(|l| l.kind == Commerce && l.built())
            })
            && z.stock.iter().all(|(&i, &n)| {
                n <= 96
                    && lots
                        .get(&i)
                        .is_some_and(|l| l.built() && matches!(l.kind, Industry | Commerce))
            })
    }
}

#[derive(Default)]
pub struct ZonePlan {
    pub cells: std::collections::BTreeSet<Id>,
    pub roads: std::collections::BTreeSet<Id>,
    pub bill: i64,
    landings: Vec<Id>,
}
impl City {
    pub fn edit_zone(&mut self, a: Id, b: Id, k: Use, r: ZoneRule) -> usize {
        if a >= SIZE
            || b >= SIZE
            || floor(a) != floor(b)
            || !private(k)
            || !r.valid()
            || r.extraction && k != Industry
        {
            return 0;
        }
        if floor(a) == 0 && r.habitat >= 2 {
            return self.project_zone(a, b, k, r);
        }
        if !r.compatible(a, k) {
            return 0;
        }
        self.paint(a, b, k, Some(r))
    }
    // A surface brush targeting another level buys the parallel road and
    // installs one shared landing. The footprint follows the same sharing rules as manual paint.
    pub fn zone_plan(&self, a: Id, b: Id, k: Use, r: ZoneRule) -> ZonePlan {
        if a >= PLANE
            || b >= PLANE
            || !private(k)
            || !r.valid()
            || r.habitat < 2
            || (r.extraction && k != Industry)
        {
            return ZonePlan::default();
        }
        use std::collections::BTreeSet;
        let offset = Id::from(r.habitat - 1) * PLANE;
        let free = |i: Id| {
            !river_tile(i)
                && !self.castle_reserved(i)
                && !self.street_reserved(i)
                && self.service_at(i).is_none()
                && !self.world.lots.contains_key(&i)
                && !(floor(i) == 1 && self.world.strata.protected.contains(&(i % PLANE)))
                && !self.world.strata.stairs.contains(&i)
                && !self.world.strata.lifts.contains(&i)
        };
        let cells: BTreeSet<_> = area(a, b, k)
            .into_iter()
            .map(|i| i + offset)
            .filter(|&i| free(i) && self.permits_vertical(i, r))
            .collect();
        let mut roads = BTreeSet::new();
        for &i in &cells {
            for j in adjacent(i) {
                if !cells.contains(&j)
                    && self
                        .world
                        .lots
                        .get(&(j % PLANE))
                        .is_some_and(|l| l.kind.road())
                    && (free(j) || self.world.lots.get(&j).is_some_and(|l| l.kind.road()))
                    && self.layer_preview(j, j, Build::Stairs).is_ok()
                    && !(1..=3).any(|level| {
                        let n = j % PLANE + level * PLANE;
                        n != j
                            && (self.world.strata.stairs.contains(&n)
                                || self.world.strata.lifts.contains(&n))
                    })
                {
                    roads.insert(j);
                }
            }
        }
        if roads.is_empty() {
            return ZonePlan::default();
        }
        let mut remaining = roads.clone();
        let mut landings = Vec::new();
        while let Some(first) = remaining.pop_first() {
            let mut queue = vec![first];
            let mut linked = false;
            while let Some(i) = queue.pop() {
                // A neighboring road already attached to this same street
                // provides the next parcel with shared passenger and goods access.
                linked |= std::iter::once(i).chain(adjacent(i)).any(|j| {
                    self.world.lots.get(&j).is_some_and(|l| l.kind.road())
                        && self.network[j as usize] != SIZE
                        && self.network[j as usize] == self.network[(i % PLANE) as usize]
                        && self.freight_net[j as usize] != SIZE
                        && self.freight_net[j as usize] == self.freight_net[(i % PLANE) as usize]
                });
                queue.extend(adjacent(i).filter(|n| remaining.remove(n)));
            }
            if !linked {
                landings.push(first)
            }
        }
        let mut reachable = BTreeSet::new();
        let mut queue: Vec<_> = roads.iter().copied().collect();
        while let Some(i) = queue.pop() {
            queue.extend(adjacent(i).filter(|n| cells.contains(n) && reachable.insert(*n)));
        }
        let bill = finance::cost(Road)
            * roads
                .iter()
                .filter(|i| !self.world.lots.contains_key(i))
                .count() as i64;
        ZonePlan {
            cells: reachable,
            roads,
            bill,
            landings,
        }
    }
    fn project_zone(&mut self, a: Id, b: Id, k: Use, r: ZoneRule) -> usize {
        let ZonePlan {
            cells: reachable,
            roads,
            bill,
            landings,
        } = self.zone_plan(a, b, k, r);
        if self.world.finance.available() < bill || reachable.is_empty() {
            return 0;
        }
        self.checkpoint();
        self.finance_charge(bill);
        let w = &mut self.world;
        for i in roads {
            w.strata.insert(i, false);
            w.lots.entry(i).or_insert(Lot {
                kind: Road,
                progress: 6,
            });
        }
        for i in landings {
            w.strata.stairs.insert(i);
            w.strata.lifts.insert(i);
        }
        for &i in &reachable {
            w.strata.insert(i, false);
            w.lots.insert(
                i,
                Lot {
                    kind: k,
                    progress: 0,
                },
            );
            w.zoning.paint(i, r);
        }
        self.rebuild();
        reachable.len()
    }
}

// Extraction, fabrication and sale run in separate batches on shared freight networks.
// Stock at a workshop is finished goods. At a market it is merchandise awaiting sale.
impl City {
    pub(super) fn craft(&self, id: Id) -> usize {
        match (self.operator(id), floor(id)) {
            (0, 1) => 1,
            (0, 2) => 2,
            (s, _) => s as usize,
        }
    }
    pub fn output_line(&self, id: Id) -> String {
        let id = self.root(id);
        let Some(l) = self.world.lots.get(&id) else {
            return String::new();
        };
        let s = self.craft(id);
        let qty = self
            .world
            .zoning
            .stock
            .get(&id)
            .copied()
            .unwrap_or_default();
        let good = match l.kind {
            Farms => {
                return format!(
                    "{}  {}",
                    ["Grain", "Mushrooms", "Fruit"][s],
                    self.world
                        .economy
                        .stock
                        .get(&id)
                        .copied()
                        .unwrap_or_default()
                )
            }
            Industry if self.extraction(id) => ["Stone", "Ore", "Resin"][s],
            Industry => ["Tools", "Metalwork", "Woodcraft"][s],
            Commerce => "Trade goods",
            _ => return String::new(),
        };
        if l.kind == Industry {
            let e = &self.world.economy;
            let status = if !(420..if e.short_shifts { 780 } else { 900 }).contains(&self.minute())
            {
                "Off shift"
            } else if self.present_crew(e).contains(&id) {
                "At work"
            } else if e
                .residents
                .values()
                .any(|r| r.job == Some(id) && r.target == Some(id) && r.blocked)
            {
                "Blocked"
            } else {
                "Awaiting crew"
            };
            return format!("{good} {qty}/96   {status}");
        }
        format!("{good}  {qty}/96")
    }
    fn present_crew(&self, e: &economy::Economy) -> std::collections::BTreeSet<Id> {
        let minute = self.minute();
        let end = if e.short_shifts { 780 } else { 900 };
        if !(420..end).contains(&minute) {
            return Default::default();
        }
        e.residents
            .values()
            .filter_map(|r| {
                let job = r.job?;
                (r.target == Some(job)
                    && !r.blocked
                    && !r.shopping
                    && !r.leisure
                    && r.at == r.next
                    && self.world.lots.get(&job)?.kind == Industry
                    && self.door(job) == Some(r.at))
                .then_some(job)
            })
            .collect()
    }
    pub(super) fn materials(
        &mut self,
        active: &std::collections::BTreeSet<Id>,
        e: &economy::Economy,
    ) {
        if self.world.zoning.imports.is_empty()
            && self.world.zoning.stock.is_empty()
            && !active.iter().any(|&i| self.extraction(i))
        {
            return;
        }
        // Existing dock orders and finished stock can move outside a shift.
        // Extracting and transforming material requires an actual arrival.
        let present = self.present_crew(e);
        let mut sources = BTreeMap::<(Id, usize), Vec<Id>>::new();
        let mut makers = BTreeMap::<Id, Vec<Id>>::new();
        let mut shops = Vec::new();
        for &i in active {
            let Some(net) = self.freight_district(i) else {
                continue;
            };
            match self.world.lots[&i].kind {
                Industry if self.extraction(i) => {
                    sources.entry((net, self.craft(i))).or_default().push(i)
                }
                Industry => makers.entry(net).or_default().push(i),
                Commerce => shops.push((net, i)),
                _ => {}
            }
        }
        let exports = self.world.finance.exports && !self.world.society.embargo();
        let mut docks = BTreeMap::<Id, Vec<Id>>::new();
        for (net, i) in shops {
            if self.world.zoning.imports.contains_key(&i) {
                docks.entry(net).or_default().push(i);
            }
            let z = &mut self.world.zoning;
            if exports {
                if let Some(n) = z.stock.get_mut(&i).filter(|n| **n > 0) {
                    if let Some(account) = self.world.finance.firms.get_mut(&i) {
                        *n -= 1;
                        account.cash += 3;
                        account.sales += 3;
                        self.world.finance.outside -= 3;
                    }
                }
            }
            if z.stock.get(&i).copied().unwrap_or_default() >= 96 {
                continue;
            }
            if let Some(n) = z.imports.get_mut(&i).filter(|n| n[4] > 0) {
                n[4] -= 1;
                *z.stock.entry(i).or_default() += 1;
                continue;
            }
            if let Some(&src) = makers
                .get(&net)
                .and_then(|v| v.iter().find(|j| z.stock.get(j).is_some_and(|&n| n > 0)))
            {
                *z.stock.get_mut(&src).unwrap() -= 1;
                *z.stock.entry(i).or_default() += 1;
            }
        }
        let (mut blocked, mut requesting) = (0usize, 0usize);
        for (net, ids) in makers {
            for i in ids {
                if !present.contains(&i) {
                    continue;
                }
                let craft = self.craft(i);
                let z = &mut self.world.zoning;
                if z.stock.get(&i).copied().unwrap_or_default() >= 96 {
                    continue;
                }
                requesting += 1;
                if let Some(&dock) = docks
                    .get(&net)
                    .and_then(|ids| ids.iter().find(|id| z.imports[id][craft] > 0))
                {
                    z.imports.get_mut(&dock).unwrap()[craft] -= 1;
                    *z.stock.entry(i).or_default() += 1;
                    continue;
                }
                if let Some(&src) = sources
                    .get(&(net, craft))
                    .and_then(|v| v.iter().find(|j| z.stock.get(j).is_some_and(|&n| n > 0)))
                {
                    *z.stock.get_mut(&src).unwrap() -= 1;
                    *z.stock.entry(i).or_default() += 1;
                } else {
                    blocked += 1;
                }
            }
        }
        if requesting > 0 && blocked * 2 >= requesting {
            if let Some(c) = self.cycle_mut() {
                c.blocked_shift();
            }
        }
        for i in sources
            .into_values()
            .flatten()
            .filter(|i| present.contains(i))
        {
            let n = self.world.zoning.stock.entry(i).or_default();
            if *n < 96
                && self
                    .world
                    .finance
                    .market
                    .as_mut()
                    .and_then(|m| m.cycle.as_mut())
                    .is_none_or(|c| c.extract(i))
            {
                *n += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> (City, Id) {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let p = tile(44, 46).unwrap();
        assert_eq!(c.edit(p, p + 22, Road), 23);
        (c, p)
    }
    fn restricted(mask: u8) -> ZoneRule {
        ZoneRule {
            mask,
            mode: 2,
            ..Default::default()
        }
    }
    #[test]
    fn expanded_households_respect_named_districts() {
        let (mut c, p) = town();
        c.welcome_all_peoples();
        let a = p + SIDE;
        c.edit(a, a + SIDE + 3, Homes);
        assert!(c.set_district_rule(a, restricted(128)) > 0);
        assert!(c.name_group(128, "Riverside"));
        for _ in 0..20 {
            c.step();
        }
        assert!(c.allows(a, 7) && !c.allows(a, 0) && !c.allows(a, 8));
        let people = &c.world.economy.residents;
        assert!(!people.is_empty());
        assert!(people.values().all(|r| r.ancestry == 128));
        let bytes = c.encode().unwrap();
        c.restore(&bytes).unwrap();
        assert_eq!(c.group_name(128), Some("Riverside"));
    }
    #[test]
    fn district_overrides_rehousing_and_save() {
        let (mut c, p) = town();
        let a = p + SIDE;
        c.edit(a, a + SIDE + 3, Homes);
        assert!(c.set_district_rule(a, restricted(2)) > 0);
        assert!(c.set_rule(a + 1, restricted(4)));
        assert!(c.set_rule(a + 1 + SIDE, restricted(4)));
        assert!(c.name_group(6, "Deep and Green"));
        for _ in 0..10 {
            c.step();
        }
        assert_eq!(c.property(a).len(), 2);
        assert_eq!(c.operator(a), 1);
        assert_eq!(c.operator(a + 1), 2);
        assert!(c.clear_rule(a + 1));
        assert_eq!(c.zone_rule(a + 1).mask, 2);
        assert_eq!(c.operator(a + 1), 2);
        c.edit(a + 1, a + 1, Erase);
        assert!(c.world.society.awaiting());
        c.edit_zone(a + 5, a + 5, Homes, restricted(1));
        for _ in 0..10 {
            c.step();
        }
        assert!(c.world.society.awaiting());
        c.edit_zone(a + 6, a + 6, Homes, restricted(6));
        for _ in 0..10 {
            c.step();
        }
        assert!(!c.world.society.awaiting());
        assert_eq!(c.operator(a + 6), 2);
        assert_eq!(c.edit_zone(a + SIDE, a + SIDE, Homes, restricted(4)), 2);
        assert_eq!(c.zone_rule(a).mask, 4);
        assert_eq!(c.operator(a), 1);
        assert!(c.undo(false));
        assert_eq!(c.zone_rule(a).mask, 2);
        c.restore(&c.encode().unwrap()).unwrap();
        assert_eq!(c.group_name(6), Some("Deep and Green"));
    }
    #[test]
    fn projected_districts_and_workplace_pipeline() {
        for (species, labels) in [
            (
                1,
                [
                    "Stone hall",
                    "Ore mine",
                    "Forge",
                    "Gem exchange",
                    "Mushroom farm",
                ],
            ),
            (
                2,
                [
                    "Treehouse",
                    "Resin grove",
                    "Woodcraft studio",
                    "Canopy market",
                    "Orchard",
                ],
            ),
        ] {
            let (mut c, p) = town();
            let rule = ZoneRule {
                habitat: species + 1,
                ..restricted(1 << species)
            };
            let a = p + SIDE;
            let floor = a + Id::from(species) * PLANE;
            for (j, (x, w, d, k)) in [
                (0, 9, 1, Homes),
                (10, 1, 1, Industry),
                (11, 1, 1, Industry),
                (12, 1, 1, Commerce),
                (13, 3, 2, Farms),
            ]
            .into_iter()
            .enumerate()
            {
                let r = ZoneRule {
                    extraction: j == 1,
                    ..rule
                };
                assert_eq!(
                    c.edit_zone(a + x, a + x + w - 1 + SIDE * (d - 1), k, r),
                    usize::from(w * d)
                );
                assert_eq!(c.site_label(floor + x), labels[j]);
            }
            assert!(c.undo(false));
            assert!(!c.world.lots.contains_key(&(floor + 13)));
            assert!(c.undo(true));
            for _ in 0..120 {
                c.step();
            }
            for x in [0, 10, 11, 12, 13] {
                assert_eq!(c.operator(floor + x), species);
                assert!(c.world.lots[&(floor + x)].built(), "{x}");
            }
            assert!(c.world.zoning.stock.contains_key(&(floor + 12)));
            assert_eq!(c.world.strata.stairs.len(), 2);
            assert_eq!(c.world.strata.lifts.len(), 2);
            assert!(c.clear_rule(floor + 10));
            assert!(c.extraction(floor + 10));
            c.restore(&c.encode().unwrap()).unwrap();
        }
    }
}

#[test]
fn urban_styles_leave_occupants_and_admissions_unchanged() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    for (i, x) in [33, 34, 36, 39, 43, 48, 50, 52].into_iter().enumerate() {
        let h = tile(x, 45).unwrap();
        assert_eq!(c.house_craft(h), i as u8);
        let old = c.zone_rule(h);
        let new = ZoneRule {
            facade: ((i + 1) % 8 + 1) as u8,
            ..old
        };
        assert!(c.set_rule(h, new));
        assert_eq!(c.house_craft(h), new.facade - 1);
        assert_eq!(c.home_ancestry(h), 1 << i);
    }
    c.restore(&c.encode()?)?;
    Ok(())
}

#[test]
fn adjacent_zones_edit_once_and_keep_facade_independent() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(45, 46).unwrap();
    c.edit(a, a + SIDE + 2, Homes);
    c.edit(a + 4, a + 5, Homes);
    let rule = ZoneRule {
        mask: 1,
        mode: 2,
        facade: 3,
        ..Default::default()
    };
    assert_eq!(c.set_zone_group(a, rule), 6);
    assert_eq!(c.home_design(a + SIDE + 1), 2);
    assert!(c.allows(a, 0) && !c.allows(a, 2));
    assert_eq!(c.zone_rule(a + 4), ZoneRule::default());
    assert!(c.undo(false));
    assert_eq!(c.zone_rule(a + SIDE + 1), ZoneRule::default());
}

#[test]
fn a_delayed_crew_leaves_material_for_the_next_shift() {
    let mut city = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..80 {
        city.step();
    }
    let mut staff = city.world.economy.clone();
    let (&id, r) = staff
        .residents
        .iter()
        .find(|(_, r)| r.job.is_some_and(|j| city.world.lots[&j].kind == Industry))
        .unwrap();
    let site = r.job.unwrap();
    let door = city.door(site).unwrap();
    staff.residents.retain(|&who, _| who == id);
    let worker = staff.residents.get_mut(&id).unwrap();
    worker.target = Some(site);
    worker.shopping = false;
    worker.leisure = false;
    worker.at = door;
    worker.next = door;
    worker.blocked = true;
    assert!(!city.present_crew(&staff).contains(&site));
    staff.residents.get_mut(&id).unwrap().blocked = false;
    assert!(city.present_crew(&staff).contains(&site));
    city.world.ticks = 390;
    assert!(city.present_crew(&staff).is_empty());
}
