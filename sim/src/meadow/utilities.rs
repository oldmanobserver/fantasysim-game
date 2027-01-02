//! One utility main per connected pedestrian district. A local store sits
//! downstream of its conduit. Previewing the next interval never spends stock.
use super::*;
use std::collections::BTreeSet;
use UtilityAction::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtilityAction {
    Source,
    BlockWater,
    Sanitation,
    Store,
    Widen,
    Oil,
    Storms,
}
pub const UTILITY_TOOLS: [UtilityAction; 7] =
    [Source, BlockWater, Sanitation, Store, Widen, Oil, Storms];
impl UtilityAction {
    pub fn label(self) -> &'static str {
        match self {
            Source => "Well + mana",
            BlockWater => "Block / open",
            Sanitation => "Sanitation",
            Store => "Store 21",
            Widen => "Conduit +30",
            Oil => "Oil lamps",
            Storms => "Storms on/off",
        }
    }
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    source: bool,
    blocked: bool,
    sanitation: bool,
    store: Option<u32>,
    wide: bool,
    oil: bool,
    storms: bool,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Utilities {
    nodes: BTreeMap<Id, Node>,
    // Retain service obligations on the far side of a severed main.
    enrolled: BTreeSet<Id>,
    descent_funded: u32,
    // Each powered freight car keeps a five-unit safety charge. An outage
    // settles a single safe landing, even if power is absent for many ticks.
    armed: BTreeSet<Id>,
    landings: u64,
    service_paid: u64,
    withdrawn: u64,
    treated: u64,
    untreated: u64,
    #[serde(skip)]
    next: BTreeMap<Id, Flow>,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
struct Flow {
    sources: u32,
    storms: bool,
    outage: bool,
    wells: u32,
    capacity: u32,
    drains: u32,
    stores: Vec<Id>,
    charge: u32,
    draw: u32,
    refill: u32,
    care: Loads,
    descent: Loads,
    lifts: Loads,
    rites: Loads,
    lamps: Loads,
    clinic_water: Loads,
    other_water: Loads,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
struct Loads {
    requests: BTreeMap<Id, u32>,
    grants: BTreeMap<Id, u32>,
    need: u32,
    served: u32,
}
impl Loads {
    fn add(&mut self, id: Id, units: u32) {
        self.requests.insert(id, units);
        self.need += units;
    }
    // Largest remainder allocation, lower stable site ID wins exact ties.
    fn grant(&mut self, supply: &mut u32) {
        self.served = self.need.min(*supply);
        *supply -= self.served;
        let mut left = self.served;
        let mut rank = vec![];
        for (&id, &n) in &self.requests {
            let portion = n * self.served;
            let amount = portion / self.need;
            self.grants.insert(id, amount);
            left -= amount;
            rank.push((std::cmp::Reverse(portion % self.need), id));
        }
        if left > 0 {
            rank.sort_unstable();
            for (_, id) in rank.into_iter().take(left as usize) {
                *self.grants.get_mut(&id).unwrap() += 1;
            }
        }
    }
    fn full(&self, id: Id) -> bool {
        self.grants.get(&id) == self.requests.get(&id)
    }
}
impl Flow {
    fn demand(&self) -> u32 {
        self.care.need + self.descent.need + self.lifts.need + self.rites.need + self.lamps.need
    }
    fn water(&self) -> u32 {
        self.clinic_water.served + self.other_water.served
    }
    fn waste(&self) -> u32 {
        self.water().saturating_sub(self.drains * 100)
    }
    fn intake(&self) -> u32 {
        if self.outage {
            0
        } else {
            (self.sources * 100).min(self.capacity)
        }
    }
    fn shortage(&self) -> u32 {
        self.demand().saturating_sub(self.intake() + self.draw)
    }
    fn allocate(&mut self) {
        let rate = 7 * self.stores.len() as u32;
        self.draw = self
            .demand()
            .saturating_sub(self.intake())
            .min(rate)
            .min(self.charge);
        self.refill = self
            .intake()
            .saturating_sub(self.demand())
            .min(rate)
            .min(self.stores.len() as u32 * 21 - self.charge);
        let mut power = self.intake() + self.draw;
        for load in [
            &mut self.descent,
            &mut self.care,
            &mut self.lifts,
            &mut self.rites,
            &mut self.lamps,
        ] {
            load.grant(&mut power);
        }
        let mut water = 100 * self.wells;
        self.clinic_water.grant(&mut water);
        self.other_water.grant(&mut water);
    }
}
impl City {
    pub fn utility_node(&self, id: Id) -> bool {
        self.world.utilities.nodes.contains_key(&id)
    }
    /// Installed state on this road, independent of the rest of the district.
    /// None means the operation is unavailable at this location.
    pub fn utility_enabled(&self, id: Id, action: UtilityAction) -> Option<bool> {
        if id >= SIZE || self.castle_reserved(id) || self.network[id as usize] == SIZE {
            return None;
        }
        let node = self.world.utilities.nodes.get(&id);
        if action == BlockWater && !node.is_some_and(|n| n.source) {
            return None;
        }
        Some(node.is_some_and(|n| match action {
            Source => n.source,
            BlockWater => n.blocked,
            Sanitation => n.sanitation,
            Store => n.store.is_some(),
            Widen => n.wide,
            Oil => n.oil,
            Storms => n.storms,
        }))
    }
    pub fn utility_action(&mut self, id: Id, a: UtilityAction) -> Result<(), String> {
        if self.utility_enabled(id, a).is_none() {
            return Err(
                if a == BlockWater && self.utility_enabled(id, Source).is_some() {
                    "Select a well to block or reopen."
                } else {
                    "Select a road for utilities."
                }
                .into(),
            );
        }
        self.checkpoint();
        let n = self.world.utilities.nodes.entry(id).or_default();
        match a {
            Source => {
                n.source = !n.source;
                n.blocked = false;
            }
            BlockWater => n.blocked = !n.blocked,
            Sanitation => n.sanitation = !n.sanitation,
            Widen => n.wide = !n.wide,
            Oil => n.oil = !n.oil,
            Storms => n.storms = !n.storms,
            Store => n.store = n.store.is_none().then_some(0),
        }
        self.utility_cleanup();
        self.census();
        Ok(())
    }
    pub fn valid_utilities(&self) -> bool {
        let u = &self.world.utilities;
        let road = |&id: &Id| id < SIZE && self.network[id as usize] != SIZE;
        u.treated.checked_add(u.untreated) == Some(u.withdrawn)
            && u.descent_funded <= 5 * u32::from(SIZE - PLANE)
            && u.withdrawn <= self.world.ticks.saturating_mul(6 * u64::from(SIZE))
            && u.armed.is_subset(&self.world.strata.lifts)
            && u.armed.iter().all(|&id| u.enrolled.contains(&(id % PLANE)))
            && u.landings <= self.world.ticks.saturating_mul(u64::from(SIZE))
            && u.service_paid.is_multiple_of(5)
            && u.service_paid <= self.world.ticks.saturating_mul(5 * u64::from(SIZE))
            && u.enrolled.iter().all(road)
            && (!u.nodes.is_empty() || u.enrolled.is_empty())
            && u.nodes.iter().all(|(id, n)| {
                u.enrolled.contains(id)
                    && n != &Node::default()
                    && (!n.blocked || n.source)
                    && n.store.is_none_or(|v| v <= 21)
            })
    }
    pub fn utility_cleanup(&mut self) {
        let u = &mut self.world.utilities;
        let road = |&id: &Id| id < SIZE && self.network[id as usize] != SIZE;
        u.nodes.retain(|id, n| road(id) && *n != Node::default());
        let was_active = !u.next.is_empty();
        u.next.clear();
        if u.nodes.is_empty() {
            u.armed.clear();
            u.enrolled.clear();
            if was_active && !self.world.strata.lifts.is_empty() {
                self.reach(true);
            }
            return;
        }
        u.enrolled.retain(road);
        let districts: BTreeSet<_> = u
            .enrolled
            .iter()
            .chain(u.nodes.keys())
            .map(|&id| self.network[id as usize])
            .collect();
        for (&id, l) in &self.world.lots {
            if l.kind.road() && districts.contains(&self.network[id as usize]) {
                u.enrolled.insert(id);
            }
        }
        u.armed.retain(|id| {
            self.world.strata.lifts.contains(id) && u.enrolled.contains(&(id % PLANE))
        });
        self.utility_preview();
        if !self.world.strata.lifts.is_empty() {
            self.reach(true);
        }
    }
    fn utility_preview(&mut self) {
        let u = &self.world.utilities;
        let mut next = BTreeMap::<Id, Flow>::new();
        for &id in &u.enrolled {
            next.entry(self.network[id as usize]).or_default().capacity = 30;
        }
        let mut oil = BTreeSet::new();
        for (&id, n) in &u.nodes {
            let key = self.network[id as usize];
            let f = next.get_mut(&key).unwrap();
            f.sources += u32::from(n.source);
            // Opt-in stress setting, synchronized to the simulation clock.
            f.storms |= n.storms;
            f.outage = f.storms && self.world.ticks % 120 >= 117;
            f.wells += u32::from(n.source && !n.blocked);
            f.drains += u32::from(n.sanitation);
            f.capacity += 30 * u32::from(n.wide);
            if n.oil {
                oil.insert(key);
            }
            if let Some(charge) = n.store {
                f.charge += charge;
                f.stores.push(id);
            }
        }
        for &id in self.world.plots.keys() {
            let l = self.world.lots[&id];
            if !l.built() {
                continue;
            }
            let Some(f) = self.district(id).and_then(|d| next.get_mut(&d)) else {
                continue;
            };
            match l.kind {
                Clinic => {
                    f.care.add(id, 12);
                    f.clinic_water.add(id, 4);
                }
                Homes => f.other_water.add(id, self.family(id).0),
                _ => f.other_water.add(id, 2),
            }
        }
        for &id in self
            .world
            .strata
            .lifts
            .difference(&self.world.strata.closed_lifts)
        {
            if self.network[id as usize] == SIZE {
                continue;
            }
            if let Some(f) = next.get_mut(&self.network[(id % PLANE) as usize]) {
                f.descent.add(id, 5);
                f.lifts.add(id, 10);
            }
        }
        if self.world.ticks % 720 == 480 {
            for (&site, s) in &self.world.services.sites {
                let need = self.world.mana.request(s);
                if need == 0 {
                    continue;
                }
                if let Some(f) = s.road.and_then(|r| next.get_mut(&self.network[r as usize])) {
                    f.rites.add(site, need);
                }
            }
        }
        for id in self.street_lamps() {
            let key = self.network[id as usize];
            if !oil.contains(&key) {
                if let Some(f) = next.get_mut(&key) {
                    f.lamps.add(id, 10);
                }
            }
        }
        for f in next.values_mut() {
            f.allocate();
        }
        self.world.utilities.next = next;
    }

    pub fn utility_step(&mut self) {
        self.world.utilities.descent_funded = 0;
        if self.world.utilities.nodes.is_empty() {
            return;
        }
        let powered: Vec<_> = self
            .world
            .strata
            .lifts
            .iter()
            .map(|&id| self.utility_lift(id))
            .collect();
        // Include construction completed this interval before settling.
        self.utility_preview();
        let u = &mut self.world.utilities;
        let mut refresh = false;
        for f in u.next.values() {
            for (&site, &units) in &f.rites.grants {
                self.world.mana.receive(site, units);
            }
            // Admit only once the descent and drive grants are both complete.
            // An armed car lands on its previous charge before links reopen.
            for &lift in f.descent.requests.keys() {
                if f.descent.full(lift) && f.lifts.full(lift) {
                    let finance = &mut self.world.finance;
                    if !u.armed.contains(&lift) && finance.available() >= 5 && finance.arrears == 0
                    {
                        if !finance.unlimited {
                            finance.cash -= 5;
                            finance.outside += 5;
                            u.service_paid += 5;
                        }
                        u.armed.insert(lift);
                    }
                } else if u.armed.remove(&lift) {
                    u.landings += 1;
                }
            }
            u.descent_funded += f.descent.served;
            u.withdrawn += u64::from(f.water());
            u.treated += u64::from(f.water() - f.waste());
            u.untreated += u64::from(f.waste());
            if f.draw + f.refill == 0 {
                continue;
            }
            refresh = true;
            // Linked banks share their discharge rate. Drain and fill in site order.
            let mut stock = f.charge + f.refill - f.draw;
            for id in &f.stores {
                let amount = stock.min(21);
                u.nodes.get_mut(id).unwrap().store = Some(amount);
                stock -= amount;
            }
        }
        if refresh {
            self.utility_preview();
        }
        if self
            .world
            .strata
            .lifts
            .iter()
            .zip(powered)
            .any(|(&id, old)| self.utility_lift(id) != old)
        {
            self.reach(true);
        }
    }
    fn utility_flow(&self, id: Id) -> Option<&Flow> {
        let mut key = *self.network.get(id as usize)?;
        if key == SIZE {
            key = self.district(id)?;
        }
        self.world.utilities.next.get(&key)
    }
    pub fn utility_clinic(&self, id: Id) -> bool {
        self.utility_flow(id)
            .is_none_or(|f| f.care.full(id) && f.clinic_water.full(id))
    }
    pub fn utility_lift(&self, id: Id) -> bool {
        self.utility_flow(id % PLANE).is_none_or(|f| {
            self.world.utilities.armed.contains(&id) && f.descent.full(id) && f.lifts.full(id)
        })
    }
    pub fn lamp_power(&self, id: Id) -> f32 {
        self.utility_flow(id)
            .and_then(|f| f.lamps.grants.get(&id))
            .map_or(1., |&v| v as f32 / 10.)
    }
    pub fn utility_marks(&self) -> Vec<(Id, [f32; 3])> {
        self.world
            .utilities
            .nodes
            .iter()
            .map(|(&id, n)| {
                let color = if n.blocked {
                    [1., 0.2, 0.1]
                } else if n.storms {
                    [0.42, 0.4, 0.8]
                } else if n.source {
                    [0.1, 0.7, 1.]
                } else if n.sanitation {
                    [0.2, 0.8, 0.5]
                } else if n.store.is_some() {
                    [0.8, 0.45, 1.]
                } else if n.oil {
                    [1., 0.65, 0.1]
                } else {
                    [0.9, 0.9, 1.]
                };
                (id, color)
            })
            .collect()
    }
    pub fn utility_info(&self, id: Id) -> Vec<String> {
        let Some(f) = self.utility_flow(id) else {
            return vec![
                "No utility main on this road".into(),
                "Install a well to supply water and mana.".into(),
            ];
        };
        let water_need = f.clinic_water.need + f.other_water.need;
        let mut lines = vec![
            format!("Water supplied    {} of {}", f.water(), water_need),
            format!("Treated {}  Untreated {}", f.water() - f.waste(), f.waste()),
            format!(
                "Mana output {}   Conduit limit {}",
                if f.outage { 0 } else { 100 * f.sources },
                f.capacity,
            ),
            format!(
                "Mana supplied    {} of {}",
                f.demand() - f.shortage(),
                f.demand()
            ),
            format!(
                "Care {}    Lifts {}    Lamps {}/{}",
                f.care.served,
                f.descent.served + f.lifts.served,
                f.lamps.served,
                f.lamps.need
            ),
        ];
        lines.push(if f.draw > 0 {
            format!(
                "Mana reserve {}    {} used per tick    {} ticks",
                f.charge,
                f.draw,
                f.charge / f.draw
            )
        } else {
            format!(
                "Mana reserve {} of {}    +{} per tick",
                f.charge,
                f.stores.len() * 21,
                f.refill
            )
        });
        let advice: String = if f.outage {
            "Storm cuts generation".into()
        } else if f.sources == 0 {
            "Add or reconnect a well".into()
        } else if f.water() < water_need {
            "Open or add a well".into()
        } else if f.shortage() > 0 {
            format!(
                "Mana short by {}. {}",
                f.shortage(),
                if f.capacity < 100 * f.sources {
                    "Widen the conduit or use oil"
                } else {
                    "Add a well for more mana"
                }
            )
        } else if f.waste() > 0 {
            "Add sanitation".into()
        } else if f.draw > 0 {
            if f.capacity < 100 * f.sources {
                "Widen before reserves run out"
            } else {
                "Add a well before reserves run out"
            }
            .into()
        } else if f.storms {
            format!("Storm in {} ticks", 117 - self.world.ticks % 120)
        } else {
            "All requests supplied".into()
        };
        if !f.descent.requests.is_empty() {
            let u = &self.world.utilities;
            let ready = f
                .descent
                .requests
                .keys()
                .filter(|id| u.armed.contains(id))
                .count();
            lines.push(format!("Lifts armed {ready}/{}", f.descent.requests.len()));
            lines.push(format!(
                "City landings {}   {} crowns paid",
                u.landings, u.service_paid
            ));
            lines.push(
                if self.world.finance.arrears > 0 {
                    "Pay late bills to rearm lifts"
                } else if self.world.finance.available() < 5 {
                    "Keep 5 crowns per restart"
                } else if f.outage {
                    "New trips wait for power"
                } else {
                    "5 mana held per armed lift"
                }
                .into(),
            );
        }
        lines.push(advice);
        lines
    }
}
#[test]
fn utility_status_tracks_installation_and_removal() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(40, 48).unwrap();
    assert_eq!(city.utility_enabled(road, Source), None);
    city.edit(road, road + 2, Road);
    assert_eq!(city.utility_enabled(road, BlockWater), None);
    for tool in UTILITY_TOOLS {
        assert_eq!(city.utility_enabled(road, tool), Some(false));
        city.utility_action(road, tool).unwrap();
        assert_eq!(city.utility_enabled(road, tool), Some(true));
    }
    assert_eq!(city.utility_enabled(road + 1, Source), Some(false));
    for tool in UTILITY_TOOLS.into_iter().rev() {
        city.utility_action(road, tool).unwrap();
        assert_eq!(city.utility_enabled(road, tool), Some(false));
    }
    assert!(!city.utility_node(road));
    assert_eq!(city.utility_enabled(road, BlockWater), None);
}
pub fn utility_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(40, 48).unwrap();
    let clinic = road + 10 - SIDE;
    let lift = road + 3 + PLANE;
    c.edit(road, road + 20, Road);
    c.edit(clinic, clinic, Clinic);
    c.build_layer(lift, lift, Build::Lift)?;
    c.utility_action(road, Source)?;
    c.utility_action(road + 1, Sanitation)?;
    for _ in 0..6 {
        c.step();
    }
    c.street_action(road + 9, road + 9, StreetAction::Designate)?;
    c.utility_cleanup();
    let flow = |c: &City| {
        c.utility_flow(road)
            .cloned()
            .ok_or_else(|| "Missing utility district".to_owned())
    };
    let f = flow(&c)?;
    if (
        f.demand(),
        f.shortage(),
        f.care.served,
        f.descent.served,
        f.lifts.served,
        f.lamps.served,
    ) != (37, 7, 12, 5, 10, 3)
    {
        return Err(format!("V07 priority allocation: {f:?}"));
    }
    c.utility_action(road, BlockWater)?;
    c.step();
    if c.utility_clinic(clinic) || flow(&c)?.water() != 0 || !c.utility_lift(lift) {
        return Err("V07 water outage or descent".into());
    }
    c.utility_action(road, BlockWater)?;
    c.utility_action(road + 2, Store)?;
    c.utility_action(road + 4, Widen)?;
    for _ in 0..3 {
        c.step();
    }
    c.utility_action(road + 4, Widen)?;
    for charge in [21, 14, 7] {
        let f = flow(&c)?;
        if f.charge != charge || f.shortage() != 0 || f.draw != 7 {
            return Err("V07 bank depletion".into());
        }
        let data = c.encode()?;
        c.restore(&data)?;
        if flow(&c)? != f {
            return Err("V07 cold load".into());
        }
        c.step();
    }
    if flow(&c)?.shortage() != 7 {
        return Err("V07 empty store".into());
    }
    c.utility_action(road + 5, Oil)?;
    c.step();
    // Compare identical stock and time across the same storm window.
    while c.world.ticks < 116 {
        c.step();
    }
    if c.world.finance.unlimited
        || c.world.utilities.service_paid != 5
        || !c.world.utilities.armed.contains(&lift)
    {
        return Err("Lift failed to reserve descent".into());
    }
    let mut exposed = c.clone();
    exposed.utility_action(road + 6, Storms)?;
    let data = exposed.encode()?;
    exposed.restore(&data)?;
    for _ in 0..3 {
        c.step();
        exposed.step();
        let outage = flow(&exposed)?;
        if flow(&c)?.outage
            || !c.utility_lift(lift)
            || !outage.outage
            || exposed.world.utilities.landings != 1
            || !exposed.world.utilities.armed.is_empty()
            || exposed.world.utilities.descent_funded != 5
            || !exposed.links(lift, true).is_empty()
        {
            return Err(format!(
                "V07 storm isolation or safe descent tick {}: {outage:?}",
                exposed.world.ticks
            ));
        }
    }
    let mut broke = exposed.clone();
    if !broke.finance_charge(broke.world.finance.available()) {
        return Err("Could not exercise an empty treasury".into());
    }
    broke.step();
    if broke.utility_lift(lift) || !broke.links(lift, true).is_empty() {
        return Err("Unfunded lift admitted freight".into());
    }
    broke.finance_action(finance::Action::Borrow)?;
    broke.step();
    if !broke.utility_lift(lift) || broke.world.utilities.service_paid != 10 {
        return Err("Funded lift did not rearm".into());
    }
    let mut restored = City::new(46, c.capacity);
    restored.restore(&exposed.encode()?)?;
    restored.step();
    exposed.step();
    if restored.world != exposed.world
        || !exposed.valid_finance()
        || exposed.world.utilities.service_paid != 10
        || exposed.world.utilities.landings != 1
    {
        return Err("V07 landing or restart billed twice".into());
    }
    if exposed.links(lift, true).is_empty() || flow(&exposed)?.outage {
        return Err("V07 lift did not recover".into());
    }
    let u = &c.world.utilities;
    if flow(&c)?.shortage() != 0
        || !c.utility_clinic(clinic)
        || u.withdrawn == 0
        || u.treated != u.withdrawn
        || u.untreated != 0
    {
        return Err("V07 recovery or water balance".into());
    }
    Ok(
        serde_json::json!({"generation":f.sources*100,"conduit":f.capacity,"requested":f.demand(),"deficit":f.shortage(),"care":f.care.served,"descent_reserve":f.descent.served,"lift":f.lifts.served+f.descent.served,"lamps":f.lamps.served,"withdrawn":u.withdrawn,"treated":u.treated,"storm_ticks_enabled":3,"storm_ticks_disabled":0,"storage_intervals":3,"recovery":"oil","safe_landings":exposed.world.utilities.landings,"service_paid":exposed.world.utilities.service_paid}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_outage() {
        utility_check().unwrap();
    }
    #[test]
    fn proportional_remainder() {
        let mut load = Loads::default();
        for id in [100, 60, 80] {
            load.add(id, 10);
        }
        let mut supply = 5;
        load.grant(&mut supply);
        assert_eq!(supply, 0);
        assert_eq!(load.grants, BTreeMap::from([(60, 2), (80, 2), (100, 1)]));
    }
    #[test]
    fn isolate_reconnect_and_undo() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(100, 120, Road);
        assert!(c.utility_action(100, BlockWater).is_err());
        c.utility_action(100, Source).unwrap();
        c.edit(110, 110, Erase);
        assert_eq!(c.utility_flow(115).unwrap().intake(), 0);
        assert!(c.undo(false));
        assert_eq!(c.utility_flow(115).unwrap().intake(), 30);
        c.edit(100, 100, Erase);
        assert!(c.world.utilities.nodes.is_empty());
        assert!(c.valid_utilities());
        assert!(c.undo(false));
        c.world.utilities.nodes.get_mut(&100).unwrap().store = Some(22);
        assert!(!c.valid_utilities());
    }
}

impl City {
    pub(super) fn brigade_water(&self, site: Id) -> bool {
        self.utility_flow(site)
            .is_some_and(|flow| flow.intake() > flow.water())
    }
}
