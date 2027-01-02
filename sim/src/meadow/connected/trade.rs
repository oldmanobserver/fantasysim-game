use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Report {
    pub ticks: u64,
    pub produced: u64,
    pub consumed: u64,
    pub incoming: u64,
    pub outgoing: u64,
    pub earned: u64,
    pub spent: u64,
}
// Workshop towns reserve household grain first. Each reachable shop can
// provision one shift per works. A finished component from the local
// extractor -> maker chain increases yield without being sold again.
fn forge(c: &mut City, makers: &[(Id, u64)], room: u64) -> [u32; 4] {
    let Some(shop) = market(c) else { return [0; 4] };
    let district = c.freight_district(shop);
    let reserve = grain_target(c, shop, false);
    let mut free = Realm::available(c).saturating_sub(reserve);
    let mut report = [0; 4];
    for &(id, staff) in makers {
        if c.freight_district(id) != district || c.extraction(id) {
            continue;
        }
        report[0] += 1;
        if free == 0 {
            continue;
        }
        let batch = 3 + (staff - 1) / 3;
        let space = room - u64::from(report[3]);
        if space < batch {
            continue;
        }
        free -= 1;
        report[1] += 1;
        report[3] += batch as u32;
        if space >= batch + 2 {
            if let Some(n) = c.world.zoning.stock.get_mut(&id).filter(|n| **n > 0) {
                *n -= 1;
                report[2] += 1;
                report[3] += 2;
            }
        }
    }
    if report[1] > 0 {
        let e = &mut c.world.economy;
        *e.stock.get_mut(&shop).unwrap() -= report[1];
        e.consumed += u64::from(report[1]);
    }
    report
}
// Forecast one order interval plus transit from the heavier of recent use
// and today's equipped farm demand. Unfilled shifts must still signal need.
fn tool_target(c: &City, days: u32) -> u32 {
    let recent = c
        .world
        .economy
        .tool_use
        .iter()
        .copied()
        .map(u32::from)
        .sum::<u32>()
        .div_ceil(7);
    let cap = if c
        .world
        .finance
        .market
        .as_ref()
        .is_some_and(|m| m.focus == Specialty::Grain)
    {
        4
    } else {
        1
    };
    recent.max(c.total.staffed[0].min(cap)) * days
}
pub(in crate::meadow) fn workshops(c: &mut City, reserved: u64, specialty: Specialty) {
    let (rate, limit, yield_per_farm) = match specialty {
        Specialty::Mixed => (2, 1, 4u32),
        Specialty::Grain => (0, 4, 8),
        Specialty::Tools => (3, 1, 2),
    };
    let mut active = BTreeMap::<Id, u64>::new();
    for job in c.world.economy.residents.values().filter_map(|r| r.job) {
        *active.entry(job).or_default() += 1;
    }
    let industrial = specialty == Specialty::Tools && c.world.finance.market.is_some();
    let mut makers = Vec::new();
    let mut tools = 0;
    let mut farms = Vec::new();
    for (i, staff) in active {
        let Some(lot) = c.world.lots.get(&i).filter(|l| l.built()) else {
            continue;
        };
        match lot.kind {
            Industry if industrial => makers.push((i, staff)),
            Industry => tools += if rate == 0 { 0 } else { rate + (staff - 1) / 3 },
            Farms => farms.push(i),
            _ => {}
        }
    }
    let mill = if industrial {
        let room = 1000u64.saturating_sub(reserved + c.world.economy.spares);
        let report = forge(c, &makers, room);
        tools = u64::from(report[3]);
        report
    } else {
        [0; 4]
    };
    if let Some(m) = &mut c.world.finance.market {
        m.mill = mill;
    }
    let yield_per_farm = yield_per_farm * c.crop_percent() / 100;
    let e = &mut c.world.economy;
    e.spares = (e.spares + tools).min(1000_u64.saturating_sub(reserved).max(e.spares));
    e.tool_use.rotate_left(1);
    e.tool_use[6] = 0;
    for farm in farms.into_iter().rev().take(limit) {
        if e.spares == 0 || yield_per_farm == 0 {
            break;
        }
        let n = e.stock.entry(farm).or_default();
        if *n < 999990 {
            *n += yield_per_farm;
            e.produced += u64::from(yield_per_farm);
            e.spares -= 1;
            e.tool_use[6] += 1;
        }
    }
}
pub const DAY: u64 = 720;
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub from: u64,
    pub to: u64,
    #[serde(alias = "tools", deserialize_with = "cargo::read")]
    pub cargo: Cargo,
}
impl Key {
    pub fn includes(self, id: u64) -> bool {
        self.from == id || self.to == id
    }
    pub fn goods(self) -> &'static str {
        self.cargo.name()
    }
    pub fn grain(self) -> bool {
        self.cargo == Cargo::Grain
    }
    fn kits(self) -> bool {
        self.cargo == Cargo::Tools
    }
}
mod cargo;
mod supply;
pub use cargo::Cargo;
pub use supply::Supply;
#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub key: Key,
    pub detail: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Load {
    #[serde(default)]
    pub company: Option<u8>,
    #[serde(default)]
    pub premium: u32,
    #[serde(default)]
    pub indemnity: u32,
    #[serde(default)]
    pub exposed: bool,
    #[serde(default)]
    pub stolen: u32,
    #[serde(default)]
    pub rider: Option<u64>,
    #[serde(default)]
    pub delay: u8,
    pub qty: u32,
    pub cost: u32,
    #[serde(default)]
    pub regional: bool,
    pub revision: u64,
    pub elapsed: u32,
    #[serde(default)]
    pub roads: [Vec<Id>; 2],
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Line {
    /// A one-load agreement. Future orders require a fresh negotiation.
    #[serde(default)]
    pub negotiated: bool,
    pub key: Key,
    pub offer: [u32; 4],
    pub order: [u32; 4],
    pub paused: [bool; 2],
    #[serde(default)]
    pub adaptive: [bool; 2],
    pub revision: u64,
    pub due: u64,
    pub load: Option<Load>,
    pub status: String,
}
impl Line {
    pub fn new(key: Key) -> Self {
        Self {
            key,
            negotiated: false,
            offer: [0, 3, 0, 0],
            order: [0, 4, 500, 7],
            paused: [false; 2],
            adaptive: [false; 2],
            revision: 0,
            due: 0,
            load: None,
            status: "Waiting for terms".into(),
        }
    }
    pub fn check_terms(&self) -> Result<(), &'static str> {
        if self.paused.contains(&true) {
            return Err(if self.paused[0] {
                "Seller paused"
            } else {
                "Buyer paused"
            });
        }
        if self.order[0] == 0 {
            return Err("Buyer must request goods");
        }
        if self.offer[0] == 0 {
            return Err("Seller must set export cap");
        }
        if self.order[1] < self.offer[1] {
            return Err("Ask above buyer ceiling");
        }
        Ok(())
    }
    pub fn terms(&self, buy: bool) -> [u32; 4] {
        if buy {
            self.order
        } else {
            self.offer
        }
    }
}
impl Book {
    fn incoming(&self, key: Key) -> u32 {
        self.lines
            .iter()
            .filter(|l| l.key.to == key.to && l.key.cargo == key.cargo)
            .filter_map(|l| l.load.as_ref().map(|x| x.qty))
            .sum()
    }
    pub(super) fn valid_trade(&self) -> bool {
        let known = |id| self.members.iter().any(|m| m.id == id);
        let mut keys = std::collections::BTreeSet::new();
        self.members
            .iter()
            .all(|m| m.bulletin.len() <= 160 && m.government.valid(self.tick / DAY))
            && self.events.len() <= 256
            && self
                .events
                .iter()
                .all(|e| e.tick <= self.tick && e.detail.len() < 256)
            && self.lines.iter().all(|l| {
                known(l.key.from)
                    && known(l.key.to)
                    && l.key.from != l.key.to
                    && keys.insert(l.key)
                    && l.order.iter().chain(&l.offer).all(|&v| v <= 10000)
                    && l.order[1] > 0
                    && l.offer[1] > 0
                    && (1..=30).contains(&l.order[3])
                    && l.revision < u64::MAX - 1
                    && l.status.len() < 128
                    && l.load.as_ref().is_none_or(|x| {
                        (1..=100).contains(&x.qty)
                            && x.cost > 0
                            && x.cost <= 10000
                            && x.revision <= l.revision
                            && x.elapsed < DAY as u32
                            && x.valid_roads()
                    })
            })
    }
    pub fn line(&self, key: Key) -> Line {
        self.lines
            .iter()
            .find(|l| l.key == key)
            .cloned()
            .unwrap_or_else(|| Line::new(key))
    }
    pub fn adjust(&mut self, key: Key, field: usize, delta: i32) -> Result<(), String> {
        let me = self.members[self.active].id;
        if !key.includes(me)
            || key.from == key.to
            || !self
                .members
                .iter()
                .any(|m| m.id != me && key.includes(m.id))
            || field > 5
        {
            return Err("Select another member".into());
        }
        let buy = me == key.to;
        let mut line = self.line(key);
        if line.negotiated {
            // Editing opts this route out. Neither town may reuse the
            // counterparty's consent to a one-off shipment.
            let mut manual = Line::new(key);
            manual.load = line.load;
            manual.status = line.status;
            manual.revision = line.revision;
            line = manual;
        }
        if field == 5 {
            line.adaptive[buy as usize] ^= true;
        } else if field == 4 {
            line.paused[buy as usize] ^= true
        } else {
            let terms = if buy {
                &mut line.order
            } else {
                &mut line.offer
            };
            let (min, max) = match field {
                0 => (0, 100),
                1 => (1, 100),
                2 => (0, 10000),
                3 if buy => (1, 30),
                _ => return Err("Buyer sets frequency".into()),
            };
            terms[field] = terms[field].saturating_add_signed(delta).clamp(min, max);
        }
        line.revision += 1;
        if line.load.is_none() {
            line.due = self.tick;
            line.status = "Review on resume".into();
        }
        let side = if buy { "Order" } else { "Offer" };
        let [qty, price, limit, days] = line.terms(buy);
        let condition = if field == 5 {
            if line.adaptive[buy as usize] {
                format!("Auto {} on", key.goods())
            } else {
                format!("Auto {} off", key.goods())
            }
        } else if buy {
            format!("budget {limit} / {days}d")
        } else {
            format!("keep {limit}")
        };
        let state = if line.paused[buy as usize] {
            "paused"
        } else {
            "open"
        };
        record(
            &mut self.events,
            self.tick,
            key,
            format!(
                "r{} {side} {state} {qty} @ {price} / {condition}",
                line.revision
            ),
        );
        if let Some(l) = self.lines.iter_mut().find(|l| l.key == key) {
            *l = line
        } else {
            self.lines.push(line)
        }
        Ok(())
    }
}
fn record(log: &mut VecDeque<Event>, tick: u64, key: Key, detail: String) {
    if log.len() >= 256 {
        log.pop_front();
    }
    log.push_back(Event { tick, key, detail });
}
pub(super) fn market(c: &City) -> Option<Id> {
    c.world.lots.iter().find_map(|(&i, l)| {
        (l.kind == Commerce
            && l.built()
            && c.root(i) == i
            && floor(i) == 0
            && c.door(i)
                .is_some_and(|d| c.freight_net[d as usize] != SIZE && c.cart_open(d)))
        .then_some(i)
    })
}
impl Load {
    fn valid_roads(&self) -> bool {
        self.roads.iter().all(Vec::is_empty)
            || self.roads.iter().all(|p| {
                !p.is_empty()
                    && p.len() <= 2 * usize::from(PLANE)
                    && p.iter().all(|&i| i < PLANE)
                    && p.windows(2).all(|a| adjacent(a[0]).any(|id| id == a[1]))
            })
    }
    pub fn leg(&self) -> &'static str {
        if self.roads[0].is_empty() {
            "Timed route"
        } else if self.elapsed < 180 {
            "Seller road"
        } else if self.elapsed < 540 {
            "Between maps"
        } else {
            "Buyer road"
        }
    }
    pub fn road(&self, key: Key, id: u64) -> Option<(&[Id], f32)> {
        let (i, t) = if key.from == id && self.elapsed < 180 {
            (0, self.elapsed)
        } else if key.to == id && self.elapsed >= 540 {
            (1, self.elapsed - 540)
        } else {
            return None;
        };
        let path = &self.roads[i];
        (!path.is_empty()).then_some((path, t as f32 / 180.))
    }
}
pub(super) fn clear(c: &City, path: &[Id]) -> bool {
    path.is_empty()
        || c.world.trade.gate.is_some_and(|g| path.contains(&g))
            && path
                .iter()
                .all(|&d| c.freight_net[d as usize] != SIZE && c.cart_open(d))
}
fn roads(a: &City, b: &City, src: Id, dst: Id) -> Result<[Vec<Id>; 2], &'static str> {
    if a.world.trade.gate.is_none() || b.world.trade.gate.is_none() {
        return Ok(Default::default());
    }
    let out = a
        .approach(src)
        .ok_or("Seller: connect market, gate and east exit")?;
    let mut back = b
        .approach(dst)
        .ok_or("Buyer: connect market, gate and east exit")?;
    back.reverse();
    Ok([out, back])
}
pub(super) fn cash(c: &mut City, n: i64) {
    c.world.finance.cash += n;
    c.world.finance.outside -= n;
}
// Stock for the market's walking district. Hold an extra serving for
// households already low on food and a basket per pending household.
pub(super) fn grain_target(c: &City, shop: Id, buy: bool) -> u32 {
    let Some(net) = c.district(shop) else {
        return 0;
    };
    let e = &c.world.economy;
    let people = c.districts[&net].people;
    let mut target = people * if buy { 2 } else { 1 };
    let mut other = 0u32;
    for (&id, &n) in &e.stock {
        if c.district(id) != Some(net) {
            continue;
        }
        match c.world.lots.get(&id).map(|l| l.kind) {
            Some(Homes) => target += c.family(id).0.saturating_sub(n),
            Some(Commerce) if id != shop => other = other.saturating_add(n),
            _ => {}
        }
    }
    // A buying workshop town also orders a week of shift rations.
    let shifts = c
        .world
        .finance
        .market
        .as_ref()
        .filter(|m| buy && m.focus == Specialty::Tools)
        .map_or(0, |m| m.mill[0]);
    target
        .saturating_sub(other)
        .saturating_add(7 * shifts)
        .saturating_add(12 * c.world.society.waiting_families() as u32)
}
impl Line {
    fn demand(&self, c: &City, shop: Id) -> (u32, u32) {
        let days = self.order[3] + 1;
        match self.key.cargo {
            Cargo::Grain => (Realm::available(c), grain_target(c, shop, true)),
            Cargo::Tools => (c.world.economy.spares as u32, tool_target(c, days)),
            g => (g.stored(c, shop), g.target(c, shop, days)),
        }
    }
    fn local_reserve(&self, c: &City, shop: Id) -> u32 {
        self.offer[2].max(match self.key.cargo {
            Cargo::Grain => grain_target(c, shop, false),
            Cargo::Tools => tool_target(c, 2),
            g => g.target(c, shop, 2),
        })
    }
}
// Unit price for a new shipment only. Contract bounds remain binding.
fn quote(l: &Line, a: &City, b: &City, incoming: u32) -> Option<u32> {
    a.world.finance.market.as_ref()?;
    b.world.finance.market.as_ref()?;
    let (have, need) = l.demand(b, market(b)?);
    let need = need.max(1);
    let stock = match l.key.cargo {
        Cargo::Grain => Realm::available(a),
        Cargo::Tools => a.world.economy.spares as u32,
        g => g.supply(a, market(a)?),
    };
    let covered = have.saturating_add(incoming);
    let demand = if covered == 0 {
        3
    } else if covered < need {
        2
    } else if covered < 2 * need {
        1
    } else {
        0
    };
    let free = stock.saturating_sub(l.offer[2]);
    let scarcity = if free < l.order[0] {
        2
    } else if free < l.order[0] * 2 {
        1
    } else {
        0
    };
    let shock = if l.key.grain() {
        (100 - a.crop_percent().min(b.crop_percent())) / 50
    } else {
        0
    };
    Some(l.offer[1].max(1 + demand + scarcity + shock))
}
impl Realm {
    pub fn inventory_line(&self, c: &City, l: &Line, buy: bool) -> String {
        let Some(shop) = market(c) else {
            return "Connect a surface market to a cart road".into();
        };
        if buy {
            if self.book.members[self.book.active].supply == Supply::Delegate {
                let (stock, target) = supply::coverage(c, shop, l.key.cargo);
                let moving = self.book.moving(l.key);
                let held = self.book.incoming(l.key) - moving;
                return format!("Stock {stock} / Moving {moving} / Held {held} / Delegate target {target} / Gap {}",target.saturating_sub(stock+moving));
            }
            let (stock, target) = l.demand(c, shop);
            let incoming = self.book.incoming(l.key);
            format!("Stock {stock}   /   Inbound {incoming}   /   Auto target {target}   /   Shortfall {}",target.saturating_sub(stock+incoming))
        } else {
            let stock = match l.key.cargo {
                Cargo::Grain => Self::available(c),
                Cargo::Tools => c.world.economy.spares as u32,
                g => g.supply(c, shop),
            };
            if l.negotiated {
                let keep = supply::coverage(c, shop, l.key.cargo).1;
                return format!(
                    "Stock {stock} / Delegate reserve {keep} / Available {}",
                    stock.saturating_sub(keep)
                );
            }
            let mut keep = l.local_reserve(c, shop);
            if self.book.members[self.book.active].supply != Supply::Manual {
                keep = keep.max(supply::floor(c, shop, l.key.cargo));
            }
            format!(
                "Stock {stock}   /   Auto reserve {keep}   /   Above reserve {}",
                stock.saturating_sub(keep)
            )
        }
    }
    pub fn next_price(&self, live: &City, l: &Line) -> Option<u32> {
        let find = |id| self.book.members.iter().position(|m| m.id == id);
        let incoming = self.book.incoming(l.key);
        quote(
            l,
            self.town(live, find(l.key.from)?),
            self.town(live, find(l.key.to)?),
            incoming,
        )
    }
}
// Split proceeds among working producers when the cart arrives. The remainder
// stays with the exporting town and the buyer pays exactly once.
fn pay_producers(c: &mut City, cargo: Cargo, cost: u32) {
    let producers: std::collections::BTreeSet<_> = c
        .world
        .economy
        .residents
        .values()
        .filter_map(|r| r.job)
        .filter(|id| cargo.producer(c, *id) && c.world.finance.firms.contains_key(id))
        .collect();
    let mut remaining = i64::from(cost / 2);
    let mut count = producers.len() as i64;
    let f = &mut c.world.finance;
    for id in producers {
        let amount = remaining / count;
        let account = f.firms.get_mut(&id).unwrap();
        account.cash += amount;
        account.carts += amount;
        f.cash -= amount;
        remaining -= amount;
        count -= 1;
    }
}
#[cfg(test)]
fn review(
    l: &mut Line,
    a: &mut City,
    b: &mut City,
    t: u64,
    space: [u32; 2],
) -> Result<String, &'static str> {
    settle(l, a, b, t, space, Supply::Manual)
}
fn settle(
    l: &mut Line,
    a: &mut City,
    b: &mut City,
    t: u64,
    space: [u32; 2],
    policy: Supply,
) -> Result<String, &'static str> {
    let key = l.key;
    if l.load.is_none() {
        l.due = t + DAY;
        l.check_terms()?;
        if a.world.finance.unlimited || b.world.finance.unlimited {
            return Err("Disable unlimited funds");
        }
    }
    if a.world.trade.closed {
        return Err("Reopen seller customs");
    }
    if b.world.trade.closed {
        return Err("Reopen buyer customs");
    }
    if let Some(x) = &l.load {
        if !clear(a, &x.roads[0]) {
            return Err("Repair seller road or restore gate");
        }
        if !clear(b, &x.roads[1]) {
            return Err("Repair buyer road or restore gate");
        }
    }
    let src = market(a).ok_or("Seller needs a surface market on a cart road")?;
    let dst = market(b).ok_or("Buyer needs a surface market on a cart road")?;
    let route = if l.load.is_none() {
        roads(a, b, src, dst)?
    } else {
        Default::default()
    };
    let spot = if l.load.is_none() {
        quote(l, a, b, space[1])
    } else {
        None
    };
    let price = spot.unwrap_or(l.offer[1]);
    if spot.is_some() && price > l.order[1] {
        return Err("Market price above buyer ceiling");
    }
    let mut reserve = l.offer[2];
    let mut request = l.order[0];
    let mut funds = b.world.finance.cash;
    if l.load.is_none() {
        if l.adaptive[0] {
            reserve = l.local_reserve(a, src);
        }
        if policy != Supply::Manual {
            reserve = reserve.max(supply::floor(a, src, key.cargo));
        }
        if l.adaptive[1] {
            let (local, target) = l.demand(b, dst);
            let gap = target.saturating_sub(local).saturating_sub(space[1]);
            if gap == 0 {
                return Err(if key.cargo.extra() {
                    "Demand covered or no local users"
                } else if key.kits() {
                    "Tool demand covered"
                } else {
                    "Grain covered locally or on the way"
                });
            }
            request = request.min(gap);
            funds -= b.world.finance.arrears
                + super::relief::RESERVE
                + if b.world.society.awaiting() {
                    super::relief::PERMIT
                } else {
                    0
                };
            if funds < i64::from(price) {
                return Err("Protecting town reserves");
            }
        }
    }
    let room = if key.cargo.extra() {
        96 - key.cargo.buffer(b, dst)
    } else if key.kits() {
        1000_u64.saturating_sub(b.world.economy.spares) as u32
    } else {
        1_000_000u32.saturating_sub(*b.world.economy.stock.get(&dst).unwrap_or(&0))
    };
    if let Some(x) = &mut l.load {
        if room < x.qty {
            return Err("Destination full");
        }
        if x.delay > 0 {
            if !a.threats_enabled() || a.world.wilds.board.safe_until > a.world.ticks {
                x.delay = 0;
            } else {
                x.delay -= 1;
                return Err("Waiting for safe passage");
            }
        }
        x.elapsed += 1;
        if x.elapsed < DAY as u32 {
            let resumed = l.status != "In transit";
            if resumed {
                l.status = "In transit".into();
            }
            if resumed || (!x.roads[0].is_empty() && matches!(x.elapsed, 180 | 540)) {
                return Ok(format!("r{} {} / {} units", x.revision, x.leg(), x.qty));
            }
            return Ok(String::new());
        }
        let x = l.load.take().unwrap();
        let dest = &mut b.world.economy;
        if key.cargo.extra() {
            b.world.zoning.imports.entry(dst).or_default()[key.cargo.bin()] += x.qty as u16;
        } else if key.kits() {
            dest.spares += u64::from(x.qty)
        } else {
            *dest.stock.entry(dst).or_default() += x.qty;
            dest.realm_in += u64::from(x.qty);
        }
        cash(a, i64::from(x.cost));
        let sector = match key.cargo {
            Cargo::Grain => 0,
            Cargo::Coats | Cargo::Wares => 1,
            _ => 2,
        };
        a.record_export(sector, src);
        if x.regional {
            pay_producers(a, key.cargo, x.cost);
            // Cart receipts can fund extra posts after today's roster pass.
            // A checkpoint on this tick must see the same jobs as a reload.
            if a.world.enterprises.hiring {
                a.sync_economy();
            }
        }
        l.status = format!("Paid {} for {}", x.cost, x.qty);
        return Ok(format!("r{} {}", x.revision, l.status));
    }
    let e = &a.world.economy;
    let stock = if key.cargo.extra() {
        key.cargo.supply(a, src)
    } else if key.kits() {
        e.spares.min(1000) as u32
    } else {
        // Keep one full basket per shopper before applying the seller reserve.
        let held = e
            .residents
            .values()
            .filter(|r| r.target == Some(src) && r.shopping)
            .count() as u32
            * 12;
        e.stock.get(&src).copied().unwrap_or(0).saturating_sub(held)
    };
    let funds = funds.clamp(0, 10000) as u32;
    let (qty, reason) = [
        (request, "Request"),
        (l.offer[0], "Export cap"),
        (
            stock.saturating_sub(reserve),
            "Free stock after shoppers and reserve",
        ),
        (room.saturating_sub(space[1]), "Storage"),
        (100u32.saturating_sub(space[0]), "Carriers busy"),
        (funds / price, "Treasury"),
        (l.order[2] / price, "Budget"),
    ]
    .into_iter()
    .min_by_key(|p| p.0)
    .unwrap();
    if qty == 0 {
        return Err(reason);
    }
    let cost = qty * price;
    let e = &mut a.world.economy;
    if key.cargo.extra() {
        key.cargo.take(a, src, qty);
    } else if key.kits() {
        e.spares -= u64::from(qty)
    } else {
        *e.stock.get_mut(&src).unwrap() -= qty;
        e.realm_out += u64::from(qty);
    }
    cash(b, -i64::from(cost));
    l.due = t + DAY * u64::from(l.order[3]);
    l.load = Some(Load {
        company: None,
        premium: 0,
        indemnity: 0,
        exposed: false,
        stolen: 0,
        rider: None,
        delay: 0,
        regional: spot.is_some(),
        qty,
        cost,
        revision: l.revision,
        elapsed: 0,
        roads: route,
    });
    l.status = "In transit".into();
    Ok(format!("r{} Held {cost} for {qty} / {reason}", l.revision))
}
impl Realm {
    pub fn available(c: &City) -> u32 {
        market(c)
            .and_then(|id| c.world.economy.stock.get(&id).copied())
            .unwrap_or_default()
    }
    /// A ring of medium towns can outweigh one large town. Send each
    /// independent background town to the shared pool when combined work
    /// justifies it, leaving the calling thread free for the active town.
    fn parallel_towns(&self) -> bool {
        self.towns
            .iter()
            .flatten()
            .map(|c| c.world.economy.residents.len() + c.world.plots.len() / 2)
            .sum::<usize>()
            >= 1000
    }
    pub fn step(&mut self, live: &mut City) -> bool {
        self.advance_towns(live, self.parallel_towns(), || {})
    }
    pub(super) fn advance_towns(
        &mut self,
        live: &mut City,
        parallel: bool,
        local_complete: impl FnOnce(),
    ) -> bool {
        let book = &mut self.book;
        book.tick += 1;
        let daily = book.tick.is_multiple_of(DAY);
        let mut active_held = 0;

        let changed = workers::scope(parallel, |scope| {
            for (slot, m) in self.towns.iter_mut().zip(&mut book.members) {
                // Count one contracted shipment per customer and reserve space
                // for inbound carts before either active or background production.
                let mut held = if daily {
                    book.lines
                        .iter()
                        .filter(|l| l.key.kits() && l.key.to == m.id)
                        .filter_map(|l| l.load.as_ref())
                        .map(|x| u64::from(x.qty))
                        .sum()
                } else {
                    0
                };
                if daily
                    && (m.supply == Supply::Delegate
                        || book.lines.iter().any(|l| {
                            l.key.kits()
                                && ((l.key.from == m.id && l.adaptive[0])
                                    || (l.key.to == m.id && l.adaptive[1]))
                        }))
                {
                    let local = slot.as_ref().unwrap_or(live);
                    let mut keep = tool_target(local, 7);
                    let mut orders = 0;
                    for l in book.lines.iter().filter(|l| {
                        !l.negotiated
                            && l.key.kits()
                            && l.key.from == m.id
                            && l.check_terms().is_ok()
                    }) {
                        keep = keep.max(l.offer[2]);
                        orders += l.offer[0].min(l.order[0]).min(l.order[2] / l.offer[1]);
                    }
                    // Allow one complete shift even when only one tool is missing.
                    let goal = (keep + orders + if m.supply == Supply::Delegate { 30 } else { 10 })
                        .min(1000);
                    held = (held + u64::from(1000 - goal)).min(1000);
                }
                if let Some(market) = slot
                    .as_mut()
                    .unwrap_or(&mut *live)
                    .world
                    .finance
                    .market
                    .as_mut()
                {
                    market.focus = m.frontier.plan.specialty;
                }
                if let Some(c) = slot {
                    let mut run = move || {
                        let r = &mut m.away;
                        let e = &c.world.economy;
                        let (produced, consumed) = (e.produced, e.consumed);
                        c.step();
                        if daily {
                            workshops(c, held, m.frontier.plan.specialty);
                        }
                        r.ticks += 1;
                        r.produced += c.world.economy.produced - produced;
                        r.consumed += c.world.economy.consumed - consumed;
                    };
                    if let Some(scope) = scope {
                        scope.spawn(move |_| run());
                    } else {
                        run();
                    }
                } else {
                    active_held = held;
                }
            }
            live.step()
        });
        if daily {
            workshops(
                live,
                active_held,
                book.members[book.active].frontier.plan.specialty,
            );
        }
        // This barrier allows a test to time cross-town economic work in
        // isolation. A normal step supplies an empty callback.
        local_complete();
        self.move_columns(live);
        if daily {
            self.review_borders(live);
        }
        self.match_orders(live);
        if daily {
            self.mutual_aid(live);
            self.govern_towns(live);
            self.review_supplies(live);
        }
        self.migrate(live);
        self.frontier_tick(live);
        changed
    }
    fn match_orders(&mut self, live: &mut City) {
        // Resolve equal-time adaptive requests by relative shortage. Existing
        // cargo goes first and fixed contracts keep priority over auto demand.
        let mut urgency = BTreeMap::new();
        for l in &self.book.lines {
            if l.adaptive[1]
                && l.load.is_none()
                && l.due <= self.book.tick
                && l.check_terms().is_ok()
            {
                urgency.entry(l.key).or_insert_with(|| {
                    let i = self
                        .book
                        .members
                        .iter()
                        .position(|m| m.id == l.key.to)
                        .unwrap();
                    let c = self.town(live, i);
                    let Some(shop) = market(c) else { return 0 };
                    let incoming = self.book.incoming(l.key);
                    let (held, target) = l.demand(c, shop);
                    1000 * u64::from(target.saturating_sub(held + incoming))
                        / u64::from(target.max(1))
                });
            }
        }
        let book = &mut self.book;
        book.lines.sort_by_key(|l| {
            (
                l.load.is_none(),
                l.due,
                l.adaptive[1],
                std::cmp::Reverse(
                    urgency.get(&l.key).copied().unwrap_or(0) * u64::from(l.adaptive[1]),
                ),
                l.key,
            )
        });
        let mut carrying = [0; LIMIT];
        let mut incoming = [[0; Cargo::COUNT]; LIMIT];

        for l in &mut book.lines {
            if l.load.is_none() && (l.negotiated || book.tick < l.due) {
                continue;
            }
            let idx = |id| book.members.iter().position(|m| m.id == id).unwrap();
            let (i, j) = (idx(l.key.from), idx(l.key.to));
            let (left, right) = self.towns.split_at_mut(i.max(j));
            let (a, b) = match (left[i.min(j)].as_mut(), right[0].as_mut()) {
                (Some(a), Some(b)) => (a, b),
                (None, Some(b)) => (&mut *live, b),
                (Some(a), None) => (a, &mut *live),
                _ => unreachable!(),
            };
            let (a, b) = if i < j { (a, b) } else { (b, a) };
            let cargo = l
                .load
                .as_ref()
                .map(|x| (u64::from(x.qty), u64::from(x.cost)));
            let rider = l.load.as_ref().and_then(|x| x.rider);
            let dest = &mut incoming[j][l.key.cargo as usize];
            let mut outcome = settle(
                l,
                a,
                b,
                book.tick,
                [carrying[i], *dest],
                book.members[i].supply,
            );
            if cargo.is_none() && l.load.is_some() {
                book.security
                    .dispatch(&mut book.members, l, a, b, book.tick);
            } else if outcome.is_ok() {
                if let Some(msg) = book.security.crossing(l, a, b, book.tick, &book.members) {
                    if j != book.active {
                        book.members[j].away.earned +=
                            u64::from(l.load.as_ref().unwrap().indemnity);
                    }
                    outcome = Ok(msg);
                }
            }
            if let Some(x) = &l.load {
                carrying[i] += x.qty;
                *dest += x.qty;
            }
            let mut detail = match outcome {
                Ok(msg) => msg,
                Err(why) if l.status == why => continue,
                Err(why) => {
                    l.status = why.into();
                    why.to_string()
                }
            };
            if cargo.is_none() {
                if let Some(x) = &l.load {
                    if let Some(n) = x.company {
                        detail.push_str(&format!(" / {}", COMPANIES_ON_ROAD[n as usize]));
                    }
                    if x.premium > 0 {
                        detail.push_str(&format!(" / premium {} crowns", x.premium));
                    } else if x.exposed && b.world.wilds.board.insure {
                        detail.push_str(" / uninsured");
                    }
                }
                if let Some(id) = l.load.as_ref().and_then(|x| x.rider) {
                    let m = book.members.iter().find(|m| m.id == id).unwrap();
                    detail.push_str(&format!(" / {} guarding", m.rider()));
                }
            } else if let Some(id) = rider {
                if l.load.is_none() {
                    detail.push_str(" / ");
                    detail.push_str(&wardens::arrive(&mut book.members, id, l.key.to, book.tick));
                }
            }
            match (cargo, &l.load) {
                (None, Some(x)) if j != book.active => {
                    book.members[j].away.spent += u64::from(x.cost + x.premium)
                }
                (Some((qty, cost)), None) => {
                    book.members[i]
                        .government
                        .delivered(l.key.to, book.tick, true);
                    book.members[j]
                        .government
                        .delivered(l.key.from, book.tick, false);
                    if i != book.active {
                        let r = &mut book.members[i].away;
                        r.outgoing += qty;
                        r.earned += cost;
                    }
                    if j != book.active {
                        book.members[j].away.incoming += qty;
                    }
                }
                _ => {}
            }
            if !detail.is_empty() {
                record(&mut book.events, book.tick, l.key, detail)
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in crate::meadow::connected) fn village() -> City {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        let x = tile(44, 46).unwrap();
        c.author(creator::Action::Village, x, x).unwrap();
        for _ in 0..64 {
            c.step();
        }
        let m = market(&c).expect("built market");
        let e = &mut c.world.economy;
        e.lost += u64::from(e.stock.insert(m, 120).unwrap_or_default());
        e.produced += 120;
        c
    }
    #[test]
    fn reverse_tools_survive_paused_grain() -> Result<(), String> {
        let mut w = Realm::create(8);
        w.add(village(), None)?;
        let mut c = village();
        c.world.economy.spares = 40;
        w.add(c, None)?;
        let grain = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        let tools = Key {
            from: 2,
            to: 1,
            cargo: Cargo::Tools,
        };
        for k in [grain, tools] {
            w.book.adjust(k, 0, 30)?;
        }
        w.book.adjust(grain, 4, 0)?;
        let (mut w, mut seller) = w.activate(1)?;
        for k in [grain, tools] {
            w.book.adjust(k, 0, 30)?;
        }
        w.match_orders(&mut seller);
        assert!(w.book.line(grain).load.is_none());
        assert_eq!(seller.world.economy.spares, 10);
        let (mut w, mut buyer) = w.stage(&seller)?.activate(0)?;
        for _ in 0..DAY {
            w.match_orders(&mut buyer);
        }
        assert_eq!(buyer.world.economy.spares, 30);
        assert_eq!(w.book.line(tools).status, "Paid 90 for 30");
        w.stage(&buyer)?;
        Ok(())
    }
    pub(in crate::meadow::connected) fn security_fixture() -> Result<(Realm, City, Key), String> {
        let mut c = village();
        let (a, corner) = (tile(44, 46).unwrap(), tile(123, 46).unwrap());
        c.edit(a, corner, Road);
        c.edit(corner, c.east_exit(), Road);
        c.trade_action(a, TradeAction::Gate)?;
        c.defense_action(0, DefenseAction::Threats)?;
        let mut w = Realm::create(9);
        w.add(c.clone(), None)?;
        w.add(c, None)?;
        let key = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        w.book.adjust(key, 0, 30)?;
        let (mut w, buyer) = w.activate(1)?;
        w.book.adjust(key, 0, 30)?;
        Ok((w, buyer, key))
    }
    #[test]
    fn security_peaceful_and_sanctioned() -> Result<(), String> {
        let (mut w, mut buyer, k) = security_fixture()?;
        buyer.defense_action(0, DefenseAction::Threats)?;
        buyer.toggle_insurance();
        w.match_orders(&mut buyer);
        assert!(!w.book.line(k).load.unwrap().exposed);
        assert!(w.book.security.camps.is_empty());
        assert_eq!(w.book.security.pool(), 0);
        let (mut w, mut buyer, _) = funded_route()?;
        buyer.toggle_joint();
        w.towns[0].as_mut().unwrap().toggle_joint();
        let gov = &mut w.book.members[0].government;
        gov.enabled = true;
        gov.ties.entry(2).or_default().grievance = 3;
        let before = buyer.world.associations.guild_fund();
        w.match_orders(&mut buyer);
        assert_eq!(w.book.security.camps[0].patrols, 0);
        assert_eq!(buyer.world.associations.guild_fund(), before);
        Ok(())
    }
    #[test]
    fn security_two_way_pool() -> Result<(), String> {
        let (mut realm, mut east, grain) = security_fixture()?;
        let tools = Key {
            from: 2,
            to: 1,
            cargo: Cargo::Tools,
        };
        east.world.economy.spares = 40;
        east.toggle_insurance();
        realm.book.adjust(tools, 0, 30)?;
        let (mut realm, mut west) = realm.stage(&east)?.activate(0)?;
        west.toggle_insurance();
        realm.book.adjust(tools, 0, 30)?;
        let initial = west.world.finance.cash + realm.town(&west, 1).world.finance.cash;
        realm.match_orders(&mut west);
        assert_eq!(realm.book.security.camps.len(), 1);
        assert_eq!(realm.book.security.pool(), 10);
        for _ in 0..450 {
            realm.match_orders(&mut west);
        }
        let (mut realm, mut east) = realm.stage(&west)?.activate(1)?;
        let security = &realm.book.security;
        let camp = &security.camps[0];
        let outbound = realm.book.line(grain).load.unwrap();
        let back = realm.book.line(tools).load.unwrap();
        assert_eq!(camp.raids, 2);
        assert_eq!(camp.stolen, u64::from(outbound.stolen + back.stolen));
        assert_eq!(outbound.indemnity + back.indemnity, 10);
        assert_eq!(camp.risk(70 * DAY), 0);
        let tools_before = realm.town(&east, 0).world.economy.spares;
        for _ in 0..360 {
            realm.match_orders(&mut east);
        }
        let west = realm.town(&east, 0);
        assert_eq!(
            west.world.economy.spares,
            tools_before + u64::from(back.qty)
        );
        assert_eq!(east.world.economy.realm_in, u64::from(outbound.qty));
        assert_eq!(west.world.finance.cash + east.world.finance.cash, initial);
        assert_eq!(realm.book.security.pool(), 0);
        assert!(realm.stage(&east).is_ok());
        Ok(())
    }
    #[test]
    fn security_insurance() -> Result<(), String> {
        let (mut w, mut buyer, k) = security_fixture()?;
        buyer.toggle_insurance();
        let cash = buyer.world.finance.cash;
        w.match_orders(&mut buyer);
        assert_eq!(w.book.security.pool(), 5);
        assert_eq!(buyer.world.finance.cash, cash - 95);
        buyer.toggle_insurance();
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        for _ in 0..450 {
            w.match_orders(&mut buyer);
        }
        let x = w.book.line(k).load.unwrap();
        assert_eq!(x.indemnity, 5);
        assert!(x.stolen * 3 > x.indemnity);
        assert_eq!(buyer.world.finance.cash, cash - 90);
        assert_eq!(w.book.security.pool(), 0);
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        for _ in 0..360 {
            w.match_orders(&mut buyer);
        }
        assert_eq!(w.book.security.claims, 5);
        w.book.security.claims += 1;
        assert!(!w.book.valid_security());
        Ok(())
    }
    #[test]
    fn security_raid() -> Result<(), String> {
        let (mut w, mut buyer, k) = security_fixture()?;
        let paid = buyer.world.finance.cash;
        let seller = w.towns[0].as_ref().unwrap().world.finance.cash;
        w.match_orders(&mut buyer);
        for _ in 0..449 {
            w.match_orders(&mut buyer);
        }
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        let x = w.book.line(k).load.unwrap();
        assert_eq!((x.elapsed, x.stolen), (359, 0));
        w.match_orders(&mut buyer);
        let x = w.book.line(k).load.unwrap();
        assert!(x.stolen > 0 && x.qty + x.stolen == 30);
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        for _ in 0..360 {
            w.match_orders(&mut buyer);
        }
        assert_eq!(w.book.security.camps[0].raids, 1);
        assert_eq!(buyer.world.economy.realm_in, u64::from(x.qty));
        assert_eq!(buyer.world.finance.cash, paid - 90);
        assert_eq!(w.towns[0].as_ref().unwrap().world.finance.cash, seller + 90);
        assert!(w.stage(&buyer).is_ok());
        Ok(())
    }
    fn funded_route() -> Result<(Realm, City, Key), String> {
        let mut c = village();
        let (a, corner) = (tile(44, 46).unwrap(), tile(123, 46).unwrap());
        c.place_service(a + 2 - 2 * SIDE, services::Kind::Guild)?;
        c.association_policy(true);
        for _ in 0..7 * 720 {
            c.step();
        }
        c.edit(a, corner, Road);
        c.edit(corner, c.east_exit(), Road);
        c.trade_action(a, TradeAction::Gate)?;
        c.toggle_bounties();
        c.defense_action(0, DefenseAction::Threats)?;
        let market = market(&c).unwrap();
        *c.world.economy.stock.entry(market).or_default() += 120;
        c.world.economy.produced += 120;
        let mut w = Realm::create(9);
        w.add(c.clone(), None)?;
        w.add(c, None)?;
        let k = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        w.book.adjust(k, 0, 30)?;
        let (mut w, buyer) = w.activate(1)?;
        w.book.adjust(k, 0, 30)?;
        Ok((w, buyer, k))
    }
    #[test]
    fn security_joint_patrol() -> Result<(), String> {
        let (mut w, mut buyer, k) = funded_route()?;
        buyer.toggle_joint();
        buyer.toggle_insurance();
        let (mut single, mut other) = w.stage(&buyer)?.activate(1)?;
        single.match_orders(&mut other);
        assert_eq!(single.book.security.camps[0].patrols, 0);
        let seller = w.towns[0].as_mut().unwrap();
        seller.toggle_joint();
        let before = seller.world.associations.guild_fund();
        w.match_orders(&mut buyer);
        assert_eq!(w.book.security.camps[0].patrols, 1);
        assert_eq!(w.book.security.premiums, 0);
        assert!(w.book.line(k).load.unwrap().rider.is_none());
        assert_eq!(buyer.world.associations.guild_fund(), before - 2);
        assert_eq!(
            w.town(&buyer, 0).world.associations.guild_fund(),
            before - 2
        );
        for _ in 0..DAY {
            w.match_orders(&mut buyer);
        }
        assert_eq!(buyer.world.economy.realm_in, 30);
        assert!(w.stage(&buyer).is_ok());
        Ok(())
    }
    #[test]
    fn security_bids() -> Result<(), String> {
        let (mut w, mut buyer, k) = funded_route()?;
        w.match_orders(&mut buyer);
        for _ in 0..DAY {
            w.match_orders(&mut buyer);
        }
        w.book.security.camps[0].strength = 5;
        w.book.tick = DAY;
        w.book.lines[0].due = DAY;
        let before = w.town(&buyer, 0).world.associations.guild_fund();
        w.match_orders(&mut buyer);
        assert_eq!(w.book.line(k).load.unwrap().company, Some(0));
        assert_eq!(
            w.town(&buyer, 0).world.associations.guild_fund(),
            before - 2
        );
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        for _ in 0..DAY {
            w.match_orders(&mut buyer);
        }
        assert_eq!(w.book.security.camps[0].raids, 0);
        assert_eq!(buyer.world.economy.realm_in, 60);
        Ok(())
    }
    #[test]
    fn warden_caravan() -> Result<(), String> {
        let (mut w, mut buyer, k) = funded_route()?;
        let (mut exposed, mut vendor) = w.stage(&buyer)?.activate(0)?;
        vendor.toggle_bounties();
        exposed.match_orders(&mut vendor);
        let held = exposed.book.line(k).load.unwrap();
        assert!(held.rider.is_none() && held.delay == 90);
        for _ in 0..30 {
            exposed.match_orders(&mut vendor);
        }
        assert_eq!(exposed.book.line(k).load.unwrap().elapsed, 0);
        vendor.world.wilds.board.safe_until = vendor.world.ticks + 720;
        exposed.match_orders(&mut vendor);
        assert_eq!(exposed.book.line(k).load.unwrap().elapsed, 1);
        w.match_orders(&mut buyer);
        assert_eq!(w.book.line(k).load.unwrap().rider, Some(1));
        w.book.members[0].warden.busy = false;
        assert!(!w.book.valid_wardens());
        w.book.members[0].warden.busy = true;
        let (mut w, mut seller) = w.stage(&buyer)?.activate(0)?;
        let cut = w.book.line(k).load.unwrap().roads[0][5];
        seller.edit(cut, cut, Erase);
        for _ in 0..50 {
            w.match_orders(&mut seller);
        }
        assert_eq!(w.book.line(k).load.unwrap().elapsed, 0);
        seller.edit(cut, cut, Road);
        for _ in 0..DAY {
            w.match_orders(&mut seller);
        }
        assert_eq!(seller.world.associations.escorts(), 1);
        assert_eq!(w.book.members[0].warden.trips, 1);
        assert_eq!(w.book.members[0].station(0), Some(2));
        assert_eq!(w.book.members[0].station(2 * DAY), Some(1));
        let reverse = Key {
            from: 2,
            to: 1,
            cargo: Cargo::Grain,
        };
        w.book.adjust(reverse, 0, 10)?;
        let (mut w, mut buyer) = w.stage(&seller)?.activate(1)?;
        w.book.adjust(reverse, 0, 10)?;
        w.match_orders(&mut buyer);
        assert_eq!(w.book.line(reverse).load.unwrap().rider, Some(1));
        for _ in 0..DAY {
            w.match_orders(&mut buyer);
        }
        assert_eq!(w.book.members[0].station(0), Some(1));
        assert_eq!(w.book.members[0].warden.trips, 2);
        assert!(w.stage(&buyer).is_ok());
        Ok(())
    }
    #[test]
    fn handoff() -> Result<(), String> {
        run_handoff(false)
    }
    #[test]
    fn phase432_break_reload_switch_recover() -> Result<(), String> {
        run_handoff(true)?;
        crisis_supply()?;
        reverse_tools_survive_paused_grain()
    }
    fn run_handoff(disrupt: bool) -> Result<(), String> {
        let mut c = village();
        let (a, corner) = (tile(44, 46).unwrap(), tile(123, 46).unwrap());
        c.edit(a, corner, Road);
        c.edit(corner, c.east_exit(), Road);
        c.trade_action(a, TradeAction::Gate)?;
        let mut w = Realm::create(9);
        w.add(c.clone(), None)?;
        w.add(c, None)?;
        let k = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        w.book.adjust(k, 0, 30)?;
        let (mut w, mut buyer) = w.activate(1)?;
        w.book.adjust(k, 0, 30)?;
        let start = buyer.world.finance.cash;
        w.match_orders(&mut buyer);
        let x = w.book.line(k).load.unwrap();
        assert!(x.road(k, 1).is_some() && x.road(k, 2).is_none());
        assert_eq!(buyer.world.finance.cash, start - 90);
        for _ in 0..180 {
            w.match_orders(&mut buyer);
        }
        let (mut w, mut seller) = w.stage(&buyer)?.activate(0)?;
        let x = w.book.line(k).load.unwrap();
        assert!(x.road(k, 1).is_none() && x.road(k, 2).is_none());
        let income = seller.world.finance.cash;
        let cut = x.roads[0][x.roads[0].len() / 2];
        assert!(seller.edit(cut, cut, Erase) > 0);
        if disrupt {
            // Test both sides of an escrowed shipment while the supplier is cut off.
            let before = (0..2)
                .map(|i| {
                    let city = w.town(&seller, i);
                    (
                        city.register(),
                        city.world.finance.cash,
                        city.world.economy.clone(),
                    )
                })
                .collect::<Vec<_>>();
            let shipment = serde_json::to_vec(&w.book.line(k).load).unwrap();
            for active in [1, 0, 1, 0] {
                (w, seller) = w.stage(&seller)?.activate(active)?;
                for _ in 0..48 {
                    w.match_orders(&mut seller);
                }
                assert_eq!(serde_json::to_vec(&w.book.line(k).load).unwrap(), shipment);
                for (i, (people, cash, economy)) in before.iter().enumerate() {
                    let town = w.town(&seller, i);
                    assert_eq!(town.register(), *people);
                    assert_eq!(town.world.finance.cash, *cash);
                    assert!(town.world.economy == *economy);
                    assert!(town.world.economy.conserved());
                }
            }
        }
        for _ in 0..30 {
            w.match_orders(&mut seller);
        }
        assert_eq!(w.book.line(k).load.unwrap().elapsed, 180);
        assert!(seller.edit(cut, cut, Road) > 0);
        for _ in 0..360 {
            w.match_orders(&mut seller);
        }
        let (mut w, mut buyer) = w.stage(&seller)?.activate(1)?;
        let x = w.book.line(k).load.unwrap();
        assert!(x.road(k, 1).is_none() && x.road(k, 2).is_some());
        let before = w.town(&buyer, 0).world.finance.cash;
        assert!(before <= income);
        for _ in 0..180 {
            w.match_orders(&mut buyer);
        }
        let (mut w, mut buyer) = w.stage(&buyer)?.activate(1)?;
        w.match_orders(&mut buyer);
        assert_eq!(buyer.world.finance.cash, start - 90);
        assert_eq!(w.town(&buyer, 0).world.finance.cash, before + 90);
        assert_eq!(buyer.world.economy.realm_in, 30);
        assert_eq!(w.town(&buyer, 0).world.economy.realm_out, 30);
        assert!(w.book.line(k).load.is_none());
        Ok(())
    }
    #[test]
    fn crisis_supply() -> Result<(), String> {
        let mut c = factory();
        c.finance_action(finance::Action::Markets)?;
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        });
        l.offer[1] = 1;
        let normal = quote(&l, &c, &c, 0).unwrap();
        c.world.finance.market.as_mut().unwrap().cycle = Some(crisis::Cycle::new(1));
        let id = tile(44, 46).unwrap() + SIDE + 10;
        for _ in 0..300 {
            assert!(c.cycle_mut().unwrap().extract(id));
        }
        for _ in 0..7 {
            c.advance_crisis();
        }
        assert!(!c.cycle_mut().unwrap().extract(id));
        c.advance_crisis();
        assert!(c.cycle_mut().unwrap().extract(id));
        for _ in 0..2 {
            c.advance_crisis();
        }
        assert_eq!(quote(&l, &c, &c, 0), Some(normal + 2));
        for _ in 0..14 {
            c.advance_crisis();
        }
        assert_eq!(quote(&l, &c, &c, 0), Some(normal));
        Ok(())
    }
    fn factory() -> City {
        craft_town(1)
    }
    fn craft_town(mask: u8) -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let road = tile(44, 46).unwrap();
        c.edit(road, road + 22, Road);
        let base = road + SIDE;
        for (x, w, d, k) in [
            (0, 9, 1, Homes),
            (10, 1, 1, Industry),
            (11, 1, 1, Industry),
            (12, 1, 1, Commerce),
            (13, 3, 2, Farms),
        ] {
            let rule = ZoneRule {
                mask,
                mode: 2,
                habitat: 1,
                extraction: x == 10,
                ..Default::default()
            };
            c.edit_zone(base + x, base + x + w - 1 + SIDE * (d - 1), k, rule);
        }
        for _ in 0..120 {
            c.step();
        }
        c
    }
    #[test]
    fn regional_components() -> Result<(), String> {
        let mut c = factory();
        let base = tile(44, 46).unwrap() + SIDE;
        let shop = market(&c).unwrap();
        assert!(c.world.zoning.stock[&(base + 11)] > 0);
        c.finance_action(finance::Action::Markets)?;
        let e = &mut c.world.economy;
        *e.stock.entry(shop).or_default() += 120;
        e.produced += 120;
        workshops(&mut c, 0, Specialty::Tools);
        assert_eq!(c.world.finance.market.as_ref().unwrap().mill, [1, 1, 1, 5]);
        assert!(c.world.economy.conserved());
        Ok(())
    }
    #[test]
    #[ignore = "Ten years of bilateral trade with monthly handoffs"]
    fn industry_decade() -> Result<(), String> {
        let mut w = Realm::create(220);
        for focus in [Specialty::Grain, Specialty::Tools] {
            let mut c = village();
            c.finance_action(finance::Action::Hiring)?;
            c.finance_action(finance::Action::Markets)?;
            w.add(c, None)?;
            w.book.members.last_mut().unwrap().frontier.plan.specialty = focus;
        }
        for k in [
            Key {
                from: 1,
                to: 2,
                cargo: Cargo::Grain,
            },
            Key {
                from: 2,
                to: 1,
                cargo: Cargo::Tools,
            },
        ] {
            for i in 0..2 {
                w.book.active = i;
                if k.kits() {
                    w.book.adjust(k, 5, 0)?;
                }
                w.book.adjust(k, 0, 10)?;
                if k.to == i as u64 + 1 {
                    w.book.adjust(k, 1, 3)?;
                }
            }
        }
        let (mut w, mut live) = w.activate(0)?;
        let mut forged = 0u64;
        let mut delivered = 0u64;
        let mut last = (0, 0, 0);
        for month in 0..120 {
            for _ in 0..30 {
                for _ in 0..DAY {
                    let cargo = |r: &Realm| {
                        r.book
                            .lines
                            .iter()
                            .find(|l| l.key.kits())
                            .and_then(|l| l.load.as_ref())
                            .map_or(0, |x| u64::from(x.qty))
                    };
                    let before = cargo(&w);
                    w.step(&mut live);
                    if before > 0 && cargo(&w) == 0 {
                        delivered += before;
                    }
                }
                forged +=
                    u64::from(w.town(&live, 1).world.finance.market.as_ref().unwrap().mill[3]);
            }
            (w, live) = w.stage(&live)?.activate(1 - month % 2)?;
            if month % 12 == 11 {
                let grain = w.town(&live, 1).world.economy.realm_in;
                println!(
                    "Year {} grain {} tools made {} delivered {}",
                    (month + 1) / 12,
                    grain - last.0,
                    forged - last.1,
                    delivered - last.2
                );
                assert!(grain > last.0 && forged > last.1 && delivered > last.2);
                last = (grain, forged, delivered);
            }
            for i in 0..2 {
                let c = w.town(&live, i);
                assert!(c.valid_finance() && c.world.economy.conserved());
            }
        }
        let farms = &w.town(&live, 0).world.economy;
        let works = &w.town(&live, 1).world.economy;
        let pending = w
            .book
            .lines
            .iter()
            .filter(|l| l.key.grain())
            .filter_map(|l| l.load.as_ref())
            .map(|x| u64::from(x.qty))
            .sum::<u64>();
        assert_eq!(farms.realm_out, works.realm_in + pending);
        assert!(works.realm_in > 0 && forged > 0 && delivered > 0);
        assert!(works.spares < 50 && farms.spares < 50);
        println!(
            "Grain received {} tools forged {} delivered {delivered} stocks {} and {}",
            works.realm_in, forged, farms.spares, works.spares
        );
        Ok(())
    }
    #[test]
    fn cargo_multiple_routes() -> Result<(), String> {
        let mut w = Realm::create(9);
        let mut a = factory();
        let works = tile(44, 46).unwrap() + SIDE + 11;
        a.world.zoning.stock.insert(works, 8);
        a.world.zoning.stock.insert(works - 1, 8);
        w.add(a, None)?;
        w.add(factory(), None)?;
        for cargo in [Cargo::Stone, Cargo::Wares] {
            let k = Key {
                from: 1,
                to: 2,
                cargo,
            };
            for i in 0..2 {
                w.book.active = i;
                w.book.adjust(k, 0, 4)?;
            }
            w.book.adjust(k, 5, 0)?;
        }
        let (mut w, mut live) = w.activate(0)?;
        w.match_orders(&mut live);
        assert!(w
            .book
            .lines
            .iter()
            .all(|l| l.load.as_ref().is_some_and(|x| x.qty == 4)));
        (w, live) = w.stage(&live)?.activate(1)?;
        for _ in 0..DAY {
            w.step(&mut live);
        }
        let shop = market(&live).unwrap();
        assert_eq!(Cargo::Stone.buffer(&live, shop), 4);
        assert_eq!(Cargo::Wares.buffer(&live, shop), 4);
        assert!(live.valid_finance());
        Ok(())
    }
    #[test]
    fn cargo_legacy() -> Result<(), String> {
        for (flag, kind) in [(false, Cargo::Grain), (true, Cargo::Tools)] {
            let old: Key =
                serde_json::from_value(serde_json::json!({"from":1,"to":2,"tools":flag})).unwrap();
            assert_eq!(old.cargo, kind);
        }
        Ok(())
    }
    fn deliver(cargo: Cargo, a: &mut City, b: &mut City) -> Result<(), String> {
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo,
        });
        l.offer[0] = 1;
        l.order[0] = 1;
        let src = market(a).unwrap();
        let dst = market(b).unwrap();
        let start = cargo.supply(a, src);
        let before = (a.world.finance.cash, b.world.finance.cash);
        assert!(start > 0, "{cargo:?}");
        review(&mut l, a, b, 0, [0, 0])?;
        assert_eq!(cargo.supply(a, src), start - 1);
        assert_eq!(cargo.buffer(b, dst), 0);
        assert_eq!(b.world.finance.cash, before.1 - 3);
        let data = serde_json::to_vec(&l).unwrap();
        l = serde_json::from_slice(&data).unwrap();
        assert_eq!(l.key.cargo, cargo);
        for i in 1..=DAY {
            review(&mut l, a, b, i, [0, 0])?;
        }
        assert_eq!(cargo.buffer(b, dst), 1);
        let sector = if matches!(cargo, Cargo::Coats | Cargo::Wares) {
            1
        } else {
            2
        };
        assert!(a.regional_bid(src, sector));
        a.world.trade.closed = true;
        assert!(!a.regional_bid(src, sector));
        a.world.trade.closed = false;
        a.restore(&a.encode()?)?;
        assert!(a.regional_bid(src, sector));
        assert_eq!(a.world.finance.cash, before.0 + 3);
        let copy = b.encode()?;
        b.restore(&copy)?;
        assert_eq!(cargo.buffer(b, dst), 1);
        Ok(())
    }
    #[test]
    fn cargo_materials() -> Result<(), String> {
        for (mask, material) in [(1, Cargo::Stone), (2, Cargo::Ore), (4, Cargo::Resin)] {
            let mut a = craft_town(mask);
            let mut b = craft_town(mask);
            let shop = market(&b).unwrap();
            for cargo in [material, Cargo::Wares] {
                deliver(cargo, &mut a, &mut b)?;
            }
            for _ in 0..24 {
                b.step();
            }
            assert_eq!(material.buffer(&b, shop), 0);
            assert_eq!(Cargo::Wares.buffer(&b, shop), 0);
            assert!(b.valid_zoning());
        }
        Ok(())
    }
    #[test]
    fn cargo_coats() -> Result<(), String> {
        let mut a = village();
        let mut b = village();
        let shop = market(&a).unwrap();
        for _ in 0..40 * DAY {
            if Cargo::Coats.supply(&a, shop) > 0 {
                break;
            }
            a.step();
        }
        deliver(Cargo::Coats, &mut a, &mut b)?;
        b.textile_day();
        assert_eq!(Cargo::Coats.buffer(&b, market(&b).unwrap()), 0);
        assert!(a.valid_textiles() && b.valid_textiles());
        Ok(())
    }
    #[test]
    fn cargo_tools() -> Result<(), String> {
        let (mut a, mut b) = (village(), village());
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo: Cargo::Tools,
        });
        l.offer[0] = 100;
        l.order[0] = 100;
        l.adaptive = [true, true];
        a.world.economy.spares = 100;
        b.world.economy.tool_use = [3; 7];
        assert_eq!(
            review(&mut l, &mut a, &mut b, 0, [0, 24]),
            Err("Tool demand covered")
        );
        review(&mut l, &mut a, &mut b, 0, [0, 20])?;
        assert_eq!(l.load.unwrap().qty, 4);
        Ok(())
    }
    #[test]
    fn regional_forge() -> Result<(), String> {
        let mut c = village();
        c.finance_action(finance::Action::Markets)?;
        c.world.finance.market.as_mut().unwrap().focus = Specialty::Tools;
        let shop = market(&c).unwrap();
        let works = c
            .world
            .economy
            .residents
            .values()
            .filter_map(|r| r.job)
            .find(|id| c.world.lots[id].kind == Industry && !c.extraction(*id))
            .unwrap();
        let e = &mut c.world.economy;
        e.spares = 0;
        let grain = e.stock.remove(&shop).unwrap();
        e.lost += u64::from(grain);
        c.world.zoning.stock.insert(works, 1);
        workshops(&mut c, 0, Specialty::Tools);
        assert_eq!(c.world.economy.spares, 0);
        assert_eq!(c.world.zoning.stock[&works], 1);
        let need = grain_target(&c, shop, false);
        let e = &mut c.world.economy;
        e.stock.insert(shop, need + 1);
        e.realm_in += u64::from(need + 1);
        workshops(&mut c, 1000, Specialty::Tools);
        assert_eq!(Realm::available(&c), need + 1);
        workshops(&mut c, 0, Specialty::Tools);
        assert_eq!(Realm::available(&c), need);
        assert_eq!(c.world.zoning.stock[&works], 0);
        let [shifts, used, parts, made] = c.world.finance.market.as_ref().unwrap().mill;
        assert!(shifts >= 1);
        assert_eq!((used, parts, made), (1, 1, 5));
        assert!(c.world.economy.conserved());
        Ok(())
    }
    #[test]
    fn planning_supply() -> Result<(), String> {
        let mut c = village();
        c.world.economy.spares = 0;
        let base = c.world.economy.produced;
        workshops(&mut c, 0, Specialty::Grain);
        assert_eq!(c.world.economy.produced, base);
        c.world.economy.spares = 1;
        workshops(&mut c, 0, Specialty::Grain);
        assert_eq!(c.world.economy.produced, base + 8);
        assert_eq!(c.world.economy.spares, 0);
        workshops(&mut c, 0, Specialty::Tools);
        assert!(c.world.economy.spares >= 2);
        assert_eq!(c.world.economy.produced, base + 10);
        assert!(c.world.economy.conserved());
        Ok(())
    }
    #[test]
    fn planning_rivals() -> Result<(), String> {
        let mut w = Realm::create(4);
        for qty in [10, 16, 0] {
            let mut c = village();
            let id = market(&c).unwrap();
            c.world.economy.stock.insert(id, qty);
            c.world.economy.lost += u64::from(120 - qty);
            w.add(c, None)?;
        }
        for to in [2, 3] {
            let k = Key {
                from: 1,
                to,
                cargo: Cargo::Grain,
            };
            w.book.active = 0;
            w.book.adjust(k, 0, 10)?;
            w.book.active = to as usize - 1;
            w.book.adjust(k, 0, 10)?;
            w.book.adjust(k, 5, 0)?;
        }
        let (mut w, mut live) = w.activate(0)?;
        w.match_orders(&mut live);
        assert_eq!(w.book.lines[0].key.to, 3);
        assert_eq!(w.book.lines[0].load.as_ref().unwrap().qty, 10);
        assert!(w.book.lines[1].load.is_none());
        w.stage(&live)?;
        Ok(())
    }
    #[test]
    fn market_contract() -> Result<(), String> {
        let (mut a, mut b) = (village(), village());
        for c in [&mut a, &mut b] {
            c.finance_action(finance::Action::Markets)?;
            for _ in 0..DAY {
                c.step();
            }
        }
        for (c, n) in [(&mut a, 120u32), (&mut b, 0)] {
            let shop = market(c).unwrap();
            let e = &mut c.world.economy;
            e.lost += u64::from(e.stock.insert(shop, n).unwrap_or_default());
            e.produced += u64::from(n);
        }
        let mut l = Line::new(Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        });
        l.offer[0] = 10;
        l.order[0] = 10;
        l.order[1] = 3;
        assert_eq!(
            review(&mut l, &mut a, &mut b, 0, [0, 0]),
            Err("Market price above buyer ceiling")
        );
        let before = (a.world.finance.cash, b.world.finance.cash);
        l.order[1] = 4;
        review(&mut l, &mut a, &mut b, 0, [0, 0])?;
        assert_eq!(l.load.as_ref().unwrap().cost, 40);
        l.offer[1] = 8;
        b.finance_action(finance::Action::Markets)?;
        for i in 1..=DAY {
            review(&mut l, &mut a, &mut b, i, [0, 0])?;
        }
        assert_eq!(b.world.finance.cash, before.1 - 40);
        assert_eq!(
            a.world.finance.firms.values().map(|f| f.carts).sum::<i64>(),
            20
        );
        assert_eq!(a.world.finance.cash, before.0 + 20);
        for _ in 0..DAY {
            a.step();
        }
        assert!(a.world.finance.firms.values().all(|f| f.carts == 0));
        assert!(a.valid_finance());
        Ok(())
    }
    #[test]
    fn adaptive_grain() -> Result<(), String> {
        let mut w = Realm::create(91);
        w.add(village(), None)?;
        w.add(village(), None)?;
        let key = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        for i in 0..2 {
            w.book.active = i;
            w.book.adjust(key, 0, 100)?;
            w.book.adjust(key, 5, 0)?;
        }
        let (mut w, mut a) = w.activate(0)?;
        let b = w.towns[1].as_mut().unwrap();
        let src = market(&a).unwrap();
        let dst = market(b).unwrap();
        let mut l = w.book.line(key);
        assert_eq!(
            review(&mut l, &mut a, b, 0, [0, 0]),
            Err("Grain covered locally or on the way")
        );
        let target = grain_target(b, dst, true);
        assert!(target > 5);
        let take = 120 - (target - 5);
        b.world.economy.lost += u64::from(take);
        b.world.economy.stock.insert(dst, target - 5);
        assert!(review(&mut l, &mut a, b, 0, [0, 5]).is_err());
        let mut poor = b.clone();
        assert!(poor.finance_charge(poor.world.finance.cash - 52));
        assert_eq!(
            review(&mut l, &mut a, &mut poor, 0, [0, 0]),
            Err("Protecting town reserves")
        );
        let mut low = a.clone();
        let floor = grain_target(&low, src, false);
        assert!(floor > 0);
        low.world.economy.stock.insert(src, floor);
        assert!(review(&mut l, &mut low, b, 0, [0, 0]).is_err());
        w.match_orders(&mut a);
        assert_eq!(w.book.line(key).load.unwrap().qty, 5);
        w.book.adjust(key, 5, 0)?;
        let (w, _) = w.stage(&a)?.activate(1)?;
        assert_eq!(w.book.line(key).adaptive, [false, true]);
        assert_eq!(w.book.line(key).load.unwrap().qty, 5);
        Ok(())
    }
    #[test]
    fn competition() -> Result<(), String> {
        let mut r = Realm::create(4);
        for _ in 0..3 {
            r.add(village(), None)?;
        }
        for i in [2, 1] {
            let k = Key {
                from: 1,
                to: i + 1,
                cargo: Cargo::Grain,
            };
            r.book.active = i as usize;
            r.book.adjust(k, 0, 100)?;
            r.book.active = 0;
            r.book.adjust(k, 0, 80)?;
            r.book.adjust(k, 2, 50)?;
        }
        let (mut other, mut b) = r.stage(r.towns[0].as_ref().unwrap())?.activate(1)?;
        let (mut r, mut a) = r.activate(0)?;
        // Start both watches at an identical pickup boundary.
        r.match_orders(&mut a);
        other.match_orders(&mut b);
        assert_eq!(r.book.lines[0].load.as_ref().unwrap().qty, 70);
        assert!(r.book.lines[1].load.is_none());
        for _ in 0..DAY {
            r.step(&mut a);
            other.step(&mut b);
        }
        assert_eq!(
            r.book
                .line(Key {
                    from: 1,
                    to: 2,
                    cargo: Cargo::Grain
                })
                .status,
            "Paid 210 for 70"
        );
        assert_eq!(r.book.members[1].away.incoming, 70);
        assert_eq!(other.book.members[0].away.earned, 210);
        for i in 0..3 {
            assert_eq!(r.town(&a, i).encode()?, other.town(&b, i).encode()?);
        }
        let m = market(&a).unwrap();
        *a.world.economy.stock.entry(m).or_default() += 150;
        a.world.economy.produced += 150;
        for _ in 0..DAY {
            r.step(&mut a);
        }
        assert!(
            r.book
                .line(Key {
                    from: 1,
                    to: 3,
                    cargo: Cargo::Grain
                })
                .load
                .is_some()
                || r.book
                    .line(Key {
                        from: 1,
                        to: 3,
                        cargo: Cargo::Grain
                    })
                    .status
                    .starts_with("Paid")
        );
        Ok(())
    }
    #[test]
    #[ignore = "Long release-mode ten-year world trial"]
    fn decade() -> Result<(), String> {
        let mut r = Realm::create(10);
        r.add(village(), None)?;
        r.add(village(), None)?;
        let k = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        r.book.adjust(k, 0, 10)?;
        r.book.active = 1;
        r.book.adjust(k, 0, 10)?;
        let (mut w, mut live) = r.activate(1)?;
        for year in 1..=10 {
            for _ in 0..360 * DAY {
                w.step(&mut live);
            }
            (w, live) = w.stage(&live)?.activate((year + 1) % 2)?;
            assert_eq!(w.book.tick, year as u64 * 360 * DAY);
            assert_eq!(live.world.ticks, w.book.tick + 64);
            assert!(live.world.economy.conserved());
            println!("Year {year} verified");
        }
        Ok(())
    }
    #[test]
    fn two_way_editor() -> Result<(), String> {
        let mut w = Realm::create(1);
        w.add(village(), None)?;
        w.add(village(), None)?;
        let key = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        let (mut w, mut b) = w.activate(1)?;
        w.book.adjust(key, 0, 100)?;
        w.match_orders(&mut b);
        assert!(w.book.line(key).load.is_none());
        let (mut w, mut a) = w.stage(&b)?.activate(0)?;
        w.book.adjust(key, 0, 80)?;
        w.book.adjust(key, 2, 50)?;
        w.match_orders(&mut a);
        let x = w.book.line(key).load.unwrap();
        assert_eq!((x.qty, x.cost), (70, 210));
        w.book.adjust(key, 0, -40)?;
        let (mut w, mut b) = w.stage(&a)?.activate(1)?;
        assert!(w.detach(0).is_err());
        assert_eq!(w.book.line(key).load.unwrap().qty, 70);
        for _ in 0..DAY {
            w.step(&mut b);
        }
        assert!(w.book.line(key).load.is_none());
        assert_eq!(w.book.line(key).offer[0], 40);
        assert!(b.world.economy.conserved());
        w.stage(&b)?;
        Ok(())
    }
}
#[test]
fn mixed_background_work_matches_ordered_towns() -> Result<(), String> {
    let mut r = Realm::create(145);
    let mut c = super::super::metro(1)?;
    for _ in 0..480 {
        c.step();
    }
    assert!(c.total.people < 1000);
    r.add(tests::village(), None)?;
    for _ in 0..4 {
        r.add(c.clone(), None)?;
    }
    let (mut r, mut live) = r.activate(0)?;
    assert!(r.parallel_towns());
    let (mut reference, mut city) = r.stage(&live)?.activate(0)?;
    for _ in 0..12 {
        assert_eq!(
            r.step(&mut live),
            reference.advance_towns(&mut city, false, || {})
        );
    }
    assert!(r.bytes(&live)? == reference.bytes(&city)?);
    Ok(())
}
