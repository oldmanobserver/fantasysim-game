//! One station per road square. Width edits claim the free side only.
//! Scheduled permissions never alter addresses or remove pedestrian edges.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreetAction {
    #[default]
    Designate,
    Pave,
    Remove,
    Lock,
    Unlock,
    Widen,
    Narrow,
    Repair,
    Procession,
    Emergency,
    Resume,
}
pub const STREET_ACTIONS: &[(StreetAction, &str)] = {
    use StreetAction::*;
    &[
        (Designate, "Market road"),
        (Remove, "Ordinary road"),
        (Lock, "Lock frontage"),
        (Unlock, "Unlock"),
        (Widen, "Widen +2 metres"),
        (Narrow, "Narrow -2 metres"),
        (Repair, "Send crew"),
        (Procession, "Founding Day"),
        (Emergency, "Emergency"),
        (Resume, "End override"),
        (Pave, "Phase paving"),
    ]
};
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Street {
    paving: Vec<Id>,
    spare: bool,
    used: u32,
    sold: u32,
    phase: u8,
    stations: BTreeMap<Id, Station>,
    wagon: Option<Id>,
    repair: u16,
    crew: bool,
    flour: u16,
    procession_until: u64,
    emergency: bool,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Station {
    vertical: bool,
    locked: bool,
    verge: Option<Id>,
    extra: u16,
    stock: u16,
    sales: u32,
    pack: u16,
}
#[derive(Debug, Clone, Copy)]
pub struct StreetStatus {
    pub phase: &'static str,
    pub width: u16,
    pub locked: bool,
    pub pitches: u16,
    pub occupied: u16,
    pub repair: u16,
    pub sales: u32,
    pub noise: u16,
    pub flour: u16,
    pub designated: bool,
    pub crew: bool,
    pub stock: u16,
    pub pack: u16,
    pub vertical: bool,
    pub verge: Option<Id>,
    pub broken: bool,
}
const MARKET: &str = "Market";
const MUSIC: &str = "Music";
fn phase(minute: u16) -> &'static str {
    match minute {
        240..420 => "Deliveries",
        420..540 => "Setup",
        540..1080 => MARKET,
        1080..1200 => "Pack-down",
        1200..1380 => MUSIC,
        _ => "Cleaning",
    }
}
impl Street {
    fn phase_at(&self, minute: u16, tick: u64) -> &'static str {
        if self.emergency {
            "Emergency"
        } else if self.procession_until > tick {
            "Procession"
        } else {
            phase(minute)
        }
    }
    fn open(&self, id: Id, minute: u16, tick: u64) -> bool {
        self.stations.get(&id).is_none_or(|s| {
            s.pack == 0
                && (self.wagon != Some(id) || self.repair == 0)
                && matches!(
                    self.phase_at(minute, tick),
                    "Setup" | "Pack-down" | "Deliveries" | "Cleaning"
                )
        })
    }
}
fn sides(id: Id, vertical: bool) -> impl Iterator<Item = Id> {
    adjacent(id).filter(move |&n| (n.abs_diff(id) == 1) == vertical)
}
impl City {
    pub fn street_lamps(&self) -> Vec<Id> {
        self.world.street.stations.keys().copied().collect()
    }
    pub fn lantern(&self) -> Option<Id> {
        self.world.street.stations.keys().next().copied()
    }
    pub fn cart_open(&self, id: Id) -> bool {
        !self.world.crises.recovery.sites.contains_key(&id)
            && self.world.street.open(id, self.minute(), self.world.ticks)
    }
    pub fn street_reserved(&self, id: Id) -> bool {
        adjacent(id).any(|n| {
            self.world
                .street
                .stations
                .get(&n)
                .is_some_and(|s| s.verge == Some(id))
        })
    }
    pub fn street_protected(&self, id: Id) -> bool {
        let st = &self.world.street;
        st.paving.contains(&id)
            || st.stations.contains_key(&id)
            || st.wagon == Some(id)
            || self
                .world
                .plots
                .get(&self.root(id))
                .is_some_and(|p| st.stations.get(&p.front).is_some_and(|s| s.locked))
    }
    pub fn street_status(&self, id: Id, minute: u16) -> StreetStatus {
        let st = &self.world.street;
        let station = st.stations.get(&id);
        let fallback = Station::default();
        let s = station.unwrap_or(&fallback);
        let now = if minute == self.minute() {
            st.phase_at(minute, self.world.ticks)
        } else {
            phase(minute)
        };
        let broken = st.wagon == Some(id) && st.repair != 0;
        let pitches = if station.is_some() {
            2 + s.extra / 2
        } else {
            0
        };
        let available = pitches.saturating_sub(u16::from(broken));
        let occupied = match now {
            MARKET | MUSIC => available.min(s.stock),
            "Pack-down" if s.pack > 0 => available.min(s.pack / 2),
            _ => 0,
        };
        StreetStatus {
            phase: now,
            width: 14 + s.extra,
            locked: s.locked,
            pitches,
            occupied,
            repair: st.repair,
            sales: s.sales,
            noise: match now {
                MUSIC => 76,
                MARKET => 48 + occupied * 3,
                "Procession" => 82,
                _ => 32,
            },
            flour: st.flour,
            designated: station.is_some(),
            crew: st.crew,
            stock: s.stock,
            pack: s.pack,
            vertical: s.vertical,
            verge: s.verge,
            broken,
        }
    }
    fn verge_free(&self, id: Id) -> bool {
        let t = &self.world.strata;
        self.ready(id)
            && self.service_at(id).is_none()
            && !self.castle_reserved(id)
            && !self.world.lots.contains_key(&id)
            && !(1..4).any(|i| {
                t.stairs.contains(&(id + i * PLANE)) || t.lifts.contains(&(id + i * PLANE))
            })
    }
    fn plan_street(&self, a: Id, b: Id, action: StreetAction) -> Result<Street, String> {
        use StreetAction::*;
        let mut st = self.world.street.clone();
        if matches!(action, Repair | Procession | Emergency | Resume) {
            if st.stations.is_empty() {
                return Err("Mark a market road first".into());
            }
            match action {
                Repair if st.repair == 0 || st.crew => {
                    return Err("No broken axle awaiting a crew".into())
                }
                Repair => st.crew = true,
                Procession => st.procession_until = self.world.ticks.saturating_add(30),
                Emergency => st.emergency = true,
                Resume if st.emergency => st.emergency = false,
                _ => st.procession_until = 0,
            }
            return Ok(st);
        }
        if a >= PLANE || b >= PLANE || (a % SIDE != b % SIDE && a / SIDE != b / SIDE) {
            return Err("Choose one straight surface road".into());
        }
        let road = |id: &Id| self.world.lots.get(id).is_some_and(|l| l.kind.road());
        if action == Pave {
            let tiles = area(a, b, Road);
            if !st.paving.is_empty() {
                return Err("Finish or cancel current paving first".into());
            }
            if tiles.iter().any(|i| {
                !self.world.lots.get(i).is_some_and(|l| l.kind == Road)
                    || st.stations.get(i).is_some_and(|s| s.locked)
            }) {
                return Err("Drag across unlocked dirt roads only".into());
            }
            if self.world.strata.stone < tiles.len() as u32 + 1 {
                return Err("Dig one stone per tile plus one spare".into());
            }
            if self.world.finance.available() < 3 * tiles.len() as i64 {
                return Err("Need 3 crowns per tile".into());
            }
            st.paving = tiles;
            st.paving.reverse();
            st.spare = true;
            return Ok(st);
        }
        for id in area(a, b, Road) {
            if action == Lock && st.paving.contains(&id) {
                return Err("Finish paving before locking".into());
            }
            if !road(&id) {
                return Err(format!("Road missing at {}, {}", id % SIDE, id / SIDE));
            }
            if action == Designate {
                if self.castle_reserved(id) {
                    return Err("Keep the gate clear".into());
                }
                let vertical = if a == b {
                    sides(id, false).any(|n| road(&n))
                } else {
                    a % SIDE == b % SIDE
                };
                st.stations.entry(id).or_insert(Station {
                    vertical,
                    stock: 32,
                    ..Station::default()
                });
                continue;
            }
            let Some(s) = st.stations.get_mut(&id) else {
                return Err("Mark a market road first".into());
            };
            if s.locked && action != Unlock {
                return Err("Historic frontage locked. Unlock it first".into());
            }
            match action {
                Lock => s.locked = true,
                Unlock => s.locked = false,
                Widen if s.extra < 4 => {
                    if s.verge.is_none() {
                        let verge = sides(id, s.vertical)
                            .find(|&n| self.verge_free(n) && !self.street_reserved(n))
                            .ok_or_else(|| {
                                format!(
                                    "No free verge at {}, {}. Entrances protected",
                                    id % SIDE,
                                    id / SIDE
                                )
                            })?;
                        s.verge = Some(verge)
                    }
                    s.extra += 2;
                }
                Widen => return Err("Maximum width is 18 metres".into()),
                Narrow if s.extra > 0 => {
                    s.extra -= 2;
                    if s.extra == 0 {
                        s.verge = None
                    }
                }
                Narrow => return Err("Keep 14 metres for lanes, walks and loading".into()),
                Remove if st.wagon == Some(id) && st.repair != 0 => {
                    return Err("Repair the flour wagon first".into())
                }
                Remove => {
                    st.stations.remove(&id);
                }
                _ => unreachable!(),
            }
        }
        Ok(st)
    }
    pub fn street_preview(&self, a: Id, b: Id, action: StreetAction) -> Result<Vec<Id>, String> {
        let st = self.plan_street(a, b, action)?;
        let mut cells = area(a, b, Road);
        if action == StreetAction::Widen {
            cells.extend(
                area(a, b, Road)
                    .iter()
                    .filter_map(|id| st.stations.get(id)?.verge),
            )
        }
        Ok(cells)
    }
    pub fn street_action(&mut self, a: Id, b: Id, action: StreetAction) -> Result<(), String> {
        let st = self.plan_street(a, b, action)?;
        if st == self.world.street {
            return Err("Street already set".into());
        }
        self.checkpoint();
        if action == StreetAction::Pave {
            self.world.strata.stone -= st.paving.len() as u32 + 1;
            self.finance_charge(3 * st.paving.len() as i64);
        }
        self.world.street = st;
        self.rebuild();
        Ok(())
    }
    // A single visiting miller, then a hand-carried consignment to the
    // connected bakery. Only the receipt credits local food inventory.
    fn porter(&mut self) {
        let Some(at) = self.world.street.wagon else {
            return;
        };
        if self.world.street.repair > 0 {
            return;
        }
        let Some((&shop, p)) = self
            .world
            .plots
            .iter()
            .filter(|(i, p)| {
                let l = self.world.lots[i];
                l.kind == Commerce
                    && l.built()
                    && self.network[p.front as usize] == self.network[at as usize]
            })
            .min_by_key(|(_, p)| p.front.abs_diff(at))
        else {
            return;
        };
        if at != p.front {
            if let Some(n) = self.route_step(at, p.front, false) {
                self.world.street.wagon = Some(n)
            }
            return;
        }
        let e = &mut self.world.economy;
        *e.stock.entry(shop).or_default() += 4;
        e.produced += 4;
        e.received += 4;
        e.receipts += 1;
        self.world.street.flour = 4;
        self.world.street.wagon = None;
    }
    pub fn pending_paving(&self, id: Id) -> bool {
        self.world.street.paving.contains(&id)
    }
    /// Remaining sections and spare stone availability for an active job.
    pub fn paving_state(&self) -> Option<(usize, bool)> {
        let s = &self.world.street;
        (!s.paving.is_empty()).then_some((s.paving.len(), s.spare))
    }
    pub fn paving_report(&self) -> String {
        let s = &self.world.street;
        if s.paving.is_empty() {
            return "Pave 3 crowns + stone each, 1 spare".into();
        }
        format!(
            "{} left   {} / 12   Spare {}",
            s.paving.len(),
            s.phase,
            if s.spare { "held" } else { "sold" }
        )
    }
    pub(super) fn committed_stone(&self) -> u64 {
        let s = &self.world.street;
        u64::from(s.used) + u64::from(s.sold) + s.paving.len() as u64 + u64::from(s.spare)
    }
    pub fn paving_order(&mut self, sell: bool) -> Result<String, String> {
        let s = &self.world.street;
        if s.paving.is_empty() {
            return Err("No active paving".into());
        }
        if sell && !s.spare {
            return Err("Spare already sold".into());
        }
        self.checkpoint();
        let s = &mut self.world.street;
        let f = &mut self.world.finance;
        if sell {
            s.spare = false;
            s.sold += 1;
            f.cash += 2;
            f.outside -= 2;
            return Ok("Sold the spare stone for 2 crowns.".into());
        }
        let n = s.paving.len() as u32;
        let stone = n + u32::from(s.spare);
        self.world.strata.stone += stone;
        s.paving.clear();
        s.phase = 0;
        s.spare = false;
        Ok(format!(
            "Returned {stone} stone. Completed paving stays. Crew fees are final."
        ))
    }
    pub(super) fn street_step(&mut self) -> bool {
        let now = self.minute();
        let ticks = self.world.ticks;
        let st = &mut self.world.street;
        let mut paved = false;
        if !st.paving.is_empty() {
            st.phase += 1;
            if st.phase == 12 {
                let id = st.paving.pop().unwrap();
                self.world.lots.get_mut(&id).unwrap().kind = Stone;
                st.used += 1;
                st.phase = 0;
                paved = true;
                if st.paving.is_empty() && st.spare {
                    self.world.strata.stone += 1;
                    st.spare = false;
                }
            }
        }
        let first = st.stations.keys().next().copied();
        let mut reconnect = false;
        if now == 538 && st.wagon.is_none() && st.flour == 0 {
            if let Some(id) = first {
                st.wagon = Some(id);
                st.repair = 24;
                reconnect = true
            }
        }
        if st.crew {
            st.repair = st.repair.saturating_sub(2);
            if st.repair == 0 {
                st.crew = false;
                reconnect = true
            }
        }
        let current = st.phase_at(now, ticks);
        let before = st.phase_at((now + 1438) % 1440, ticks - 1);
        reconnect |= first.is_some() && current != before;
        let trading =
            first.is_some() && matches!(current, MARKET | MUSIC) && now.is_multiple_of(30);
        let mut footfall = BTreeMap::<Id, u16>::new();
        if trading {
            for r in self.world.economy.residents.values() {
                let n = footfall.entry(r.at).or_default();
                *n = n.saturating_add(1);
            }
        }
        for (&id, s) in &mut st.stations {
            // Travelling vendors bring a fresh load at dawn; pack-down
            // clears one pitch per tick before carts may return.
            if now == 240 {
                s.stock = 32
            }
            if now == 1080 {
                s.pack = 2 * (2 + s.extra / 2)
            } else if s.pack > 0 && current != "Emergency" {
                s.pack -= 2;
                reconnect |= s.pack == 0;
            }
            if let Some(&customers) = footfall.get(&id) {
                let sold = s
                    .stock
                    .min(customers)
                    .min(2 + s.extra / 2 - u16::from(st.wagon == Some(id) && st.repair > 0));
                s.stock -= sold;
                s.sales = s.sales.saturating_add(u32::from(sold));
            }
        }
        self.porter();
        paved || reconnect
    }
    pub(super) fn valid_street(&self) -> bool {
        let st = &self.world.street;
        let mut verges = std::collections::BTreeSet::new();
        let road = |id: Id| id < PLANE && self.world.lots.get(&id).is_some_and(|l| l.kind.road());
        if st.phase >= 12
            || st.paving.len() > SIDE as usize
            || st.paving.is_empty() && (st.phase != 0 || st.spare)
            || st.paving.iter().any(|&id| {
                id >= PLANE
                    || !self.world.lots.get(&id).is_some_and(|l| l.kind == Road)
                    || st.stations.get(&id).is_some_and(|s| s.locked)
            })
            || st
                .paving
                .first()
                .zip(st.paving.last())
                .is_some_and(|(&a, &b)| {
                    (a % SIDE != b % SIDE && a / SIDE != b / SIDE)
                        || !area(a, b, Road).iter().rev().eq(&st.paving)
                })
        {
            return false;
        }
        st.wagon.is_none_or(|id| {
            id < SIZE && self.world.lots.get(&id).is_some_and(|l| l.kind.road()) && st.flour == 0
        }) && matches!(st.flour, 0 | 4)
            && st.repair <= 24
            && st.repair.is_multiple_of(2)
            && (!st.crew || st.repair > 0)
            && (st.repair == 0 || st.wagon.is_some_and(|id| st.stations.contains_key(&id)))
            && st.procession_until <= self.world.ticks.saturating_add(30)
            && st.stations.iter().all(|(&id, s)| {
                road(id)
                    && matches!(s.extra, 0 | 2 | 4)
                    && s.pack <= 8
                    && s.pack.is_multiple_of(2)
                    && s.stock <= 32
                    && match s.verge {
                        None => s.extra == 0,
                        Some(n) => {
                            s.extra > 0
                                && sides(id, s.vertical).any(|v| v == n)
                                && self.verge_free(n)
                                && verges.insert(n)
                        }
                    }
            })
    }
}
pub fn street_check() -> Result<serde_json::Value, String> {
    use StreetAction::*;
    let mut c = City::new(1, [8; 5]);
    let a = 40 * SIDE + 40;
    let b = a + 4;
    c.edit(a, b, Road);
    c.edit(a - SIDE, b - SIDE, Homes);
    c.edit(b + SIDE, b + SIDE, Commerce);
    c.street_action(a, b, Designate)?;
    c.street_action(a, a, Lock)?;
    if c.street_action(a, b, Widen).is_ok() || c.street_action(b, b, Widen).is_ok() {
        return Err("Unsafe widening".into());
    }
    c.street_action(a + 1, a + 1, Widen)?;
    for _ in 0..29 {
        c.step();
    }
    let doors = c.world.plots.clone();
    c.edit(a, b, Stone);
    if doors.is_empty()
        || c.edit(a - SIDE, a - SIDE, Erase) != 0
        || doors != c.world.plots
        || c.minute() != 538
        || c.cart_open(a)
        || !c.cart_open(b)
    {
        return Err("Frontage or disabled wagon".into());
    }
    let mut loaded = c.clone();
    loaded.restore(&c.encode()?)?;
    for city in [&mut c, &mut loaded] {
        city.step();
        if city.cart_open(b) || city.street_status(a, 540).occupied != 1 {
            return Err("Market admission".into());
        }
        city.street_action(a, a, Repair)?;
        for _ in 0..270 {
            city.step();
        }
        if city.cart_open(b) {
            return Err("Uncleared stalls".into());
        }
        for _ in 0..4 {
            city.step();
        }
        if !city.cart_open(b) {
            return Err("Pack down".into());
        }
        city.street_action(a, a, Procession)?;
        city.street_action(a, a, Emergency)?;
        for _ in 0..56 {
            city.step();
        }
        city.street_action(a, a, Resume)?;
    }
    loaded.restore(&loaded.encode()?)?;
    let s = c.street_status(a, c.minute());
    if c.world != loaded.world
        || s.phase != MUSIC
        || s.sales == 0
        || s.flour != 4
        || !c.world.economy.conserved()
    {
        return Err(format!("Evening reconciliation: {s:?}"));
    }
    Ok(
        serde_json::json!({"minute":c.minute(),"phase":s.phase,"sales":s.sales,"flour":s.flour,"reload_equal":true,"width":c.street_status(a+1,540).width}),
    )
}
#[test]
fn lantern_day() {
    street_check().unwrap();
}
