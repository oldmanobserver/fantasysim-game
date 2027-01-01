//! Copperdeep contract. The ordered milestones are the transaction log:
//! balances, title and custody are projections, never independently saved counters.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeAction {
    Gate,
    Depot,
    Shop,
    Dispatch,
    Border,
    Treaty,
    Buy,
    Sell,
}

pub const TRADE_ACTIONS: [(TradeAction, &str); 8] = [
    (TradeAction::Gate, "Gate on road"),
    (TradeAction::Depot, "Road depot"),
    (TradeAction::Shop, "Pick shop"),
    (TradeAction::Dispatch, "Dispatch"),
    (TradeAction::Border, "Border"),
    (TradeAction::Treaty, "Rebate"),
    (TradeAction::Buy, "Buy forge"),
    (TradeAction::Sell, "Sell forge"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Phase {
    Reserved,
    Loaded,
    Queue,
    Assessed,
    Paid,
    Admitted,
    Unloaded,
    Porters,
    HalfSold,
    Sold,
    Returning,
    Home,
}
use Phase::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    number: u64,
    departed: u64,
    gate: Id,
    depot: Id,
    shop: Id,
    first_buyer: Option<Id>,
    phase: Phase,
    inspector: Option<u64>,
    rebate: Option<bool>,
    paid_at: Option<u64>,
    detour: bool,
}

impl Entry {
    fn gross(&self) -> u32 {
        if self.phase >= Assessed {
            12 * 25 * 5 / 100
        } else {
            0
        }
    }
    fn credit(&self) -> u32 {
        if self.rebate == Some(true) {
            self.gross() * 40 / 100
        } else {
            0
        }
    }
    fn due(&self) -> u32 {
        self.gross() - self.credit()
    }
    fn treasury(&self) -> u32 {
        if self.phase >= Paid {
            self.due()
        } else {
            0
        }
    }
    fn guild(&self) -> u32 {
        if self.phase >= Queue {
            2
        } else {
            0
        }
    }
    // source reservation, wagon, free depot, reserved depot, porters, shop.
    fn custody(&self) -> [u32; 6] {
        match self.phase {
            Reserved => [12, 0, 0, 0, 0, 0],
            Loaded | Queue | Assessed | Paid | Admitted => [0, 12, 0, 0, 0, 0],
            Unloaded => [0, 0, 4, 8, 0, 0],
            Porters => [0, 0, 4, 0, 8, 0],
            HalfSold => [0, 0, 4, 0, 4, 4],
            Sold | Returning | Home => [0, 0, 4, 0, 0, 8],
        }
    }
    fn cloth(&self) -> u32 {
        if self.phase >= Returning {
            1
        } else {
            0
        }
    }
    fn merchant(&self) -> i64 {
        i64::from(self.custody()[5] * 25)
            - i64::from(self.cloth() * 50 + self.guild() + self.treasury())
    }
    fn settled(&self) -> bool {
        self.phase == Home
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Forge {
    site: Id,
    bought: u64,
    order: Option<u64>,
    sold: Option<u64>,
    supplied: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trade {
    pub gate: Option<Id>,
    pub depot: Option<Id>,
    pub wagon: Option<Id>,
    pub porter: Option<Id>,
    pub shop: Option<Id>,
    pub(super) closed: bool,
    suspended: bool,
    entries: Vec<Entry>,
    forge: Option<Forge>,
}

impl Trade {
    pub(super) fn detour_completed(&self) -> bool {
        self.entries.last().is_some_and(|e| {
            e.detour
                && e.settled()
                && e.treasury() == 9
                && e.guild() == 2
                && e.custody() == [0, 0, 4, 0, 0, 8]
        })
    }
    fn current(&self) -> Option<&Entry> {
        self.entries.last().filter(|e| !e.settled())
    }
    pub fn border_closed(&self) -> bool {
        self.closed
    }
    pub fn rebate_suspended(&self) -> bool {
        self.suspended
    }
    pub fn wagon_loaded(&self) -> bool {
        self.current().is_some_and(|e| e.custody()[1] > 0)
    }
    pub fn lookup_trade(&self, query: &str) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.phase >= Assessed)
            .filter_map(|e| {
                let line = format!(
                    "Mira / Copperdeep / gate {} / treaty {} / E{} tools v1 / {} due / {} paid",
                    e.gate,
                    if e.rebate == Some(true) {
                        "Oak"
                    } else {
                        "Base"
                    },
                    e.number,
                    e.due(),
                    e.treasury()
                );
                line.to_ascii_lowercase()
                    .contains(&query.to_ascii_lowercase())
                    .then_some(line)
            })
            .collect()
    }
}

impl City {
    pub fn trade_protected(&self, id: Id) -> bool {
        id < SIZE
            && self
                .world
                .trade
                .forge
                .as_ref()
                .is_some_and(|f| f.sold.is_none() && self.root(id) == f.site)
    }
    fn workplace(&self, id: Id, kind: Use) -> bool {
        self.world
            .lots
            .get(&id)
            .is_some_and(|l| l.kind == kind && l.built())
            && self.world.plots.contains_key(&id)
            && !self.extraction(id)
    }
    pub fn trade_action(&mut self, id: Id, a: TradeAction) -> Result<(), String> {
        if self.world.independent {
            return Err("Use the regional map to connect towns".into());
        }
        use TradeAction::*;
        if id >= SIZE {
            return Err("Pick a tile first".into());
        }
        let root = self.root(id);
        let mut t = self.world.trade.clone();
        let now = self.world.ticks;
        match a {
            Gate | Depot => {
                if t.current().is_some() {
                    return Err("Finish the current journey first".into());
                }
                if self.castle_reserved(id) || self.network[id as usize] == SIZE {
                    return Err("Select a road tile".into());
                }
                if a == Gate {
                    t.gate = Some(id)
                } else {
                    t.depot = Some(id)
                }
                if t.gate == t.depot {
                    return Err("Pick two distinct road tiles".into());
                }
            }
            Shop => {
                if !self.workplace(root, Commerce) {
                    return Err("Select a built shop".into());
                }
                if let Some(e) = t.entries.last_mut().filter(|e| !e.settled()) {
                    if e.phase >= Sold {
                        return Err("Wait for the wagon to return".into());
                    }
                    e.shop = root;
                }
                t.shop = Some(root)
            }
            Dispatch => {
                if t.current().is_some() {
                    return Err("Wagon already dispatched".into());
                }
                let (Some(gate), Some(depot), Some(shop)) = (t.gate, t.depot, t.shop) else {
                    return Err("Set gate, depot and shop first".into());
                };
                if !self.workplace(shop, Commerce)
                    || [gate, depot]
                        .iter()
                        .any(|&i| self.network[i as usize] == SIZE)
                {
                    return Err("Restore roads or reassign sites".into());
                }
                t.entries.push(Entry {
                    number: t.entries.len() as u64 + 1,
                    departed: now,
                    gate,
                    depot,
                    shop,
                    first_buyer: None,
                    phase: Reserved,
                    inspector: None,
                    rebate: None,
                    paid_at: None,
                    detour: false,
                });
            }
            Border => t.closed = !t.closed,
            Treaty => t.suspended = !t.suspended,
            Buy => {
                if t.forge.is_some() {
                    return Err("A forge contract already exists".into());
                }
                if !self.workplace(root, Industry) {
                    return Err("Select a built industry".into());
                }
                t.forge = Some(Forge {
                    site: root,
                    bought: now,
                    order: None,
                    sold: None,
                    supplied: 0,
                })
            }
            Sell => {
                let f = t.forge.as_mut().ok_or("Buy a forge first")?;
                if f.order.is_none() {
                    return Err("Staff the forge to fill its order".into());
                }
                if f.sold.is_some() {
                    return Err("Apprentice already owns forge".into());
                }
                f.sold = Some(now)
            }
        }
        self.checkpoint();
        self.world.trade = t;
        Ok(())
    }

    pub fn trade_step(&mut self) {
        if self.world.independent {
            return;
        }
        let mut t = std::mem::take(&mut self.world.trade);
        let cash = if t.current().is_some_and(|e| e.phase == Assessed) {
            20 + t.accounts().merchant
        } else {
            0
        };
        let now = self.world.ticks;
        if let Some(f) = &mut t.forge {
            if (f.order.is_none() || (f.sold.is_some() && now.is_multiple_of(720)))
                && self.workplace(f.site, Industry)
                && self.staffed(f.site)
            {
                if f.order.is_none() {
                    f.order = Some(now)
                } else {
                    f.supplied += 1
                }
            }
        }
        if let Some(e) = t.entries.last_mut().filter(|e| !e.settled()) {
            let gate_open = !self.world.frontier.blocked()
                && !self.world.alliances.excluded(1)
                && !t.closed
                && self.network[e.gate as usize] != SIZE
                && self.cart_open(e.gate);
            match e.phase {
                Reserved => {
                    e.phase = Loaded;
                    t.wagon = Some(e.gate)
                }
                Loaded if gate_open => e.phase = Queue,
                Queue if gate_open => {
                    let district = self.network[e.gate as usize];
                    let castle_staff = self.estate_workers();
                    // Inspector is a local resident available for gate duty.
                    if let Some((&worker, _)) =
                        self.world.economy.residents.iter().find(|(i, r)| {
                            !self.on_duty(**i)
                                && !castle_staff.contains(*i)
                                && r.job.is_none()
                                && self.district(r.home) == Some(district)
                        })
                    {
                        e.inspector = Some(worker);
                        e.rebate = Some(!t.suspended);
                        e.phase = Assessed;
                    }
                }
                Assessed
                    if !self.world.frontier.blocked()
                        && !self.world.alliances.excluded(1)
                        && !t.closed =>
                {
                    e.settle(now, cash);
                }
                Paid if gate_open && self.route_step(e.gate, e.depot, true).is_some() => {
                    e.phase = Admitted
                }
                Admitted | Returning => {
                    let to = if e.phase == Returning {
                        e.gate
                    } else {
                        e.depot
                    };
                    let from = t.wagon.expect("validated wagon");
                    if from == to && self.network[to as usize] != SIZE && self.cart_open(to) {
                        if e.phase == Admitted {
                            e.phase = Unloaded
                        } else if gate_open {
                            e.phase = Home;
                            t.wagon = None
                        }
                    } else if let Some(next) = self.route_step(from, to, true) {
                        if adjacent(from)
                            .any(|n| self.network[n as usize] != SIZE && !self.cart_open(n))
                        {
                            e.detour = true
                        }
                        t.wagon = Some(next);
                    }
                }
                Unloaded if self.network[e.depot as usize] != SIZE => {
                    t.porter = Some(e.depot);
                    e.phase = Porters
                }
                Porters | HalfSold if self.workplace(e.shop, Commerce) => {
                    if let Some(to) = self.door(e.shop) {
                        let from = t.porter.expect("validated porters");
                        if from == to && self.staffed(e.shop) {
                            if e.phase == Porters {
                                e.first_buyer = Some(e.shop);
                                e.phase = HalfSold
                            } else {
                                e.phase = Sold;
                                t.porter = None
                            }
                        } else if let Some(next) = self.route_step(from, to, false) {
                            t.porter = Some(next)
                        }
                    }
                }
                Sold => e.phase = Returning,
                _ => {}
            }
        }
        self.world.trade = t;
    }

    pub fn valid_trade(&self) -> bool {
        let t = &self.world.trade;
        let now = self.world.ticks;
        if [t.gate, t.depot, t.wagon, t.porter, t.shop]
            .into_iter()
            .flatten()
            .any(|id| id >= SIZE)
            || (t.gate.is_some() && t.gate == t.depot)
        {
            return false;
        }
        if let Some(f) = &t.forge {
            if f.site >= SIZE
                || f.bought > now
                || f.order.is_some_and(|tick| tick <= f.bought || tick > now)
                || f.sold
                    .is_some_and(|tick| tick > now || f.order.is_none_or(|d| tick < d))
                || f.supplied > f.sold.map_or(0, |s| (now - s) / 720 + 1)
            {
                return false;
            }
        }
        for (i, e) in t.entries.iter().enumerate() {
            if e.number != i as u64 + 1
                || e.departed > now
                || e.gate == e.depot
                || [e.gate, e.depot, e.shop].iter().any(|&id| id >= SIZE)
                || e.first_buyer.is_some() != (e.phase >= HalfSold)
                || e.first_buyer.is_some_and(|i| i >= SIZE)
                || e.inspector.is_some() != (e.phase >= Assessed)
                || e.rebate.is_some() != (e.phase >= Assessed)
                || e.paid_at.is_some() != (e.phase >= Paid)
                || e.paid_at.is_some_and(|d| d < e.departed + 4 || d > now)
                || (i > 0 && t.entries[i - 1].paid_at.is_none_or(|d| d >= e.departed))
                || (!e.settled()
                    && (i + 1 != t.entries.len()
                        || t.gate != Some(e.gate)
                        || t.depot != Some(e.depot)
                        || t.shop != Some(e.shop)))
            {
                return false;
            }
        }
        let Some(e) = t.current() else {
            return t.wagon.is_none() && t.porter.is_none();
        };
        t.porter.is_some() == matches!(e.phase, Porters | HalfSold)
            && match e.phase {
                Reserved => t.wagon.is_none(),
                Loaded | Queue | Assessed | Paid => t.wagon == Some(e.gate),
                Admitted | Returning => t.wagon.is_some(),
                _ => t.wagon == Some(e.depot),
            }
    }

    pub fn trade_info(&self, _id: Id) -> Vec<String> {
        let t = &self.world.trade;
        let place = |id: Option<Id>| id.map_or_else(|| "-".into(), |i| format!("{}", i));
        let mut lines = vec![
            format!(
                "Gate {} / Depot {} / Shop {}",
                place(t.gate),
                place(t.depot),
                place(t.shop)
            ),
            format!(
                "Border {} / Oak rebate {}",
                if self.world.frontier.blocked() {
                    "siege"
                } else if self.world.alliances.excluded(1) {
                    "dispute"
                } else if t.closed {
                    "closed"
                } else {
                    "open"
                },
                if t.suspended { "off" } else { "40%" }
            ),
        ];
        if let Some(e) = t.entries.last() {
            let [src, load, store, res, hand, sold] = e.custody();
            lines.push(format!("Mira / Copperdeep E{} / {:?}", e.number, e.phase));
            lines.push(match e.phase {
                Reserved => "12 tools reserved at Copperdeep".into(),
                Loaded => "Bridge / need open gate road".into(),
                Queue if t.closed || !self.cart_open(e.gate) => "0 ahead / reopen gate road".into(),
                Queue => "Tool lane / 0 ahead / need free worker".into(),
                Paid => "Paid / waiting for open cart route".into(),
                Admitted | Returning
                    if t.wagon.is_some_and(|from| {
                        let to = if e.phase == Returning {
                            e.gate
                        } else {
                            e.depot
                        };
                        let district = self.freight_net[from as usize];
                        district == SIZE || district != self.freight_net[to as usize]
                    }) =>
                {
                    "Blocked / restore a cart route".into()
                }
                Porters | HalfSold if !self.workplace(e.shop, Commerce) => {
                    "Shop gone / choose a new shop".into()
                }
                Porters | HalfSold
                    if t.porter.is_some_and(|at| {
                        self.district(e.shop) != Some(self.network[at as usize])
                    }) =>
                {
                    "Porters need a path to the shop".into()
                }
                Porters | HalfSold if !self.staffed(e.shop) => {
                    "Shop needs staff / reassign shop".into()
                }
                Admitted | Returning => format!(
                    "Cart {} > {} / {}",
                    place(t.wagon),
                    if e.phase == Returning {
                        e.gate
                    } else {
                        e.depot
                    },
                    if e.detour { "detour" } else { "road" }
                ),
                Porters | HalfSold => {
                    format!("Porters {} > staffed shop {}", place(t.porter), e.shop)
                }
                Home => format!("Cloth -50 / sale +200 / net +{}", e.merchant()),
                _ => format!(
                    "Inspector {} / cloth {}",
                    e.inspector.unwrap_or_default(),
                    e.cloth()
                ),
            });
            lines.push(format!(
                "12x25 / 5% {} - {} {} / net {}",
                e.gross(),
                if e.rebate == Some(true) {
                    "Oak"
                } else {
                    "Base"
                },
                e.credit(),
                e.due()
            ));
            lines.push(format!(
                "Guild {} + city {} = {} fees",
                e.guild(),
                e.treasury(),
                e.guild() + e.treasury()
            ));
            lines.push(format!(
                "Owner Mira {} / shops {}   Cloth {}",
                12 - sold,
                sold,
                e.cloth()
            ));
            if let Some(first) = e.first_buyer {
                lines.push(if sold == 8 {
                    format!("Received 4 at {first} / 4 at {}", e.shop)
                } else {
                    format!("Received 4 at {first} / 4 pending")
                });
            } else if let Some(tick) = e.paid_at {
                lines.push(format!("Receipt E{}   Paid at tick {tick}", e.number));
            }
            lines.push(if src > 0 {
                "Source 12 reserved / 0 available".into()
            } else {
                format!(
                    "Cart {} / depot {}+{} / hand {} / sold {}",
                    load, store, res, hand, sold
                )
            });
        } else {
            lines.extend(
                [
                    "Select roads for gate and depot",
                    "Pick a built shop, then dispatch",
                    "Gate needs a spare local worker",
                    "Mira imports 12 tools from Copperdeep",
                    "Bridge 2 / duty 5% of 300",
                ]
                .map(str::to_string),
            )
        }
        if let Some(f) = &t.forge {
            lines.push(format!(
                "Forge {} / debt 90 / order {}",
                f.site,
                if f.order.is_some() { "+25" } else { "pending" }
            ));
            lines.push(format!("Smith > City 600 at tick {}", f.bought));
            lines.push(f.sold.map_or_else(
                || "Sell 600 / daily supply covenant".into(),
                |s| format!("Apprentice 600 t{s} / +{}", f.supplied * 25),
            ));
        } else {
            lines.extend(
                [
                    "Select built industry for forge",
                    "Buy 600 / assume 90 debt",
                    "Pending tool order pays 25",
                ]
                .map(str::to_string),
            )
        }
        lines
    }
}

impl Entry {
    fn settle(&mut self, now: u64, purse: i128) -> Option<u64> {
        if self.phase == Assessed && purse >= i128::from(self.due()) {
            self.paid_at = Some(now);
            self.phase = Paid;
        }
        self.paid_at
    }
}

// Net movements relative to opening balances, including private traders.
#[derive(Debug, Default, Serialize)]
pub struct Accounts {
    merchant: i128,
    guild: i128,
    pub(super) treasury: i128,
    shops: i128,
    weaver: i128,
    municipal_business: i128,
    smith: i128,
    apprentice: i128,
    customer: i128,
    forge_debt: i128,
}
impl Trade {
    pub fn accounts(&self) -> Accounts {
        let mut a = Accounts::default();
        for e in &self.entries {
            a.merchant += i128::from(e.merchant());
            a.guild += i128::from(e.guild());
            a.treasury += i128::from(e.treasury());
            a.shops -= i128::from(e.custody()[5]) * 25;
            a.weaver += i128::from(e.cloth()) * 50;
        }
        if let Some(f) = &self.forge {
            a.forge_debt = 90;
            a.smith = 600;
            a.municipal_business -= 600;
            if f.order.is_some() {
                a.customer -= 25;
                a.municipal_business += 25
            }
            if f.sold.is_some() {
                a.municipal_business += 600;
                a.apprentice = i128::from(f.supplied) * 25 - 600;
                a.customer -= i128::from(f.supplied) * 25;
            }
        }
        a
    }
}

pub fn trade_fixture() -> City {
    let mut c = neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..18 {
        c.step();
    }
    let site = |k| {
        c.world
            .plots
            .keys()
            .find(|&&id| c.workplace(id, k))
            .copied()
            .expect("built fixture site")
    };
    let forge = site(Industry);
    let shop = site(Commerce);
    for (id, a) in [
        (tile(41, 48).unwrap(), TradeAction::Gate),
        (tile(51, 48).unwrap(), TradeAction::Depot),
        (shop, TradeAction::Shop),
        (forge, TradeAction::Buy),
    ] {
        c.trade_action(id, a).unwrap();
    }
    c
}

fn replay(live: &City) -> Result<(), String> {
    let bytes = live.encode()?;
    let mut uninterrupted = live.clone();
    let mut reload = City::new(live.world.seed, live.capacity);
    reload.restore(&bytes)?;
    let mut again = City::new(live.world.seed, live.capacity);
    again.restore(&reload.encode()?)?;
    if again.restore(&bytes[..bytes.len() / 2]).is_ok() || again.world != live.world {
        return Err("Partial save displaced live ledger".into());
    }
    for _ in 0..5 {
        for _ in 0..4 {
            uninterrupted.step();
            reload.step();
        }
        // Fast-forward in four-tick batches, independent from any viewer.
        for _ in 0..4 {
            again.step();
        }
        if again.world != uninterrupted.world || reload.world != uninterrupted.world {
            return Err("Customs replay diverged".into());
        }
    }
    Ok(())
}

// Exercise the same freight at each hand-off. Once admitted, a border
// closure must permit unloading but prevent the empty cart from leaving.
fn interrupted_trade(live: &City) -> Result<(), String> {
    for border in [true, false] {
        let mut c = live.clone();
        let entry = &live.world.trade.entries[0];
        if border {
            c.trade_action(0, TradeAction::Border)?;
        } else if c.edit(entry.shop, entry.shop, Erase) == 0 {
            return Err("Shop fault was not applied".into());
        }
        for _ in 0..60 {
            c.step();
        }
        let e = &c.world.trade.entries[0];
        let expected = match (border, entry.phase) {
            (true, Assessed | Paid) => entry.phase,
            (true, _) => Returning,
            (false, HalfSold) => HalfSold,
            (false, _) => Porters,
        };
        if e.phase != expected
            || !c.valid_trade()
            || c.world.finance.unlimited
            || e.custody().iter().sum::<u32>() != 12
        {
            return Err(format!(
                "Custody after {:?} expected {expected:?}, got {e:?}",
                entry.phase
            ));
        }
        c.restore(&c.encode()?)?;
        if border {
            c.trade_action(0, TradeAction::Border)?;
        } else {
            let other = c
                .world
                .plots
                .keys()
                .copied()
                .find(|&id| id != entry.shop && c.workplace(id, Commerce) && c.staffed(id))
                .ok_or("No replacement buyer")?;
            c.trade_action(other, TradeAction::Shop)?;
        }
        for _ in 0..60 {
            c.step();
        }
        let final_entry = &c.world.trade.entries[0];
        if !final_entry.settled()
            || final_entry.custody() != [0, 0, 4, 0, 0, 8]
            || (entry.phase == HalfSold && final_entry.first_buyer != entry.first_buyer)
        {
            return Err("Trade failed to recover or lost first buyer".into());
        }
        let a = c.world.trade.accounts();
        if a.treasury != 9 || a.guild != 2 || c.world.trade.entries.len() != 1 {
            return Err("Interrupted sale changed assessment".into());
        }
    }
    Ok(())
}

fn market_remedies() -> Result<(), String> {
    let mut c = trade_fixture();
    let a = tile(46, 48).unwrap();
    let b = tile(48, 48).unwrap();
    c.street_action(a, b, StreetAction::Designate)?;
    while c.minute() < 550 {
        c.step();
    }
    c.trade_action(0, TradeAction::Dispatch)?;
    for _ in 0..8 {
        c.step();
    }
    if c.world.trade.entries[0].phase != Paid || c.cart_open(a) {
        return Err("Market failed to hold cart".into());
    }
    let checkpoint = c.encode()?;
    for bypass in [false, true] {
        c.restore(&checkpoint)?;
        if bypass {
            c.edit(a - 1 - SIDE, b + 1 - SIDE, Road);
        } else {
            c.street_action(a, b, StreetAction::Repair)?;
            while c.minute() < 1080 {
                c.step();
            }
        }
        for _ in 0..96 {
            c.step();
        }
        let e = &c.world.trade.entries[0];
        let accounts = c.world.trade.accounts();
        if !e.settled()
            || e.detour != bypass
            || e.custody() != [0, 0, 4, 0, 0, 8]
            || accounts.treasury != 9
            || accounts.guild != 2
            || c.world.finance.unlimited
            || !c.valid_finance()
        {
            return Err(format!("Market remedy bypass={bypass} failed: {e:?}"));
        }
    }
    Ok(())
}

pub fn trade_check() -> Result<serde_json::Value, String> {
    let mut c = trade_fixture();
    market_remedies()?;
    // A parallel lane keeps the depot reachable during the street market.
    let a = tile(46, 48).unwrap();
    let b = tile(48, 48).unwrap();
    c.edit(a - 1 - SIDE, b + 1 - SIDE, Road);
    c.street_action(a, b, StreetAction::Designate)?;
    while c.minute() < 526 {
        c.step();
    }
    c.trade_action(0, TradeAction::Dispatch)?;
    let mut checks = 0;
    for _ in 0..96 {
        let e = &c.world.trade.entries[0];
        if c.trade_info(0).iter().any(|line| line.len() > 42) {
            return Err("Trade panel overflow".into());
        }
        if !c.valid_trade() || e.custody().iter().sum::<u32>() != 12 {
            return Err("Invalid custody".into());
        }
        match e.phase {
            Assessed | Paid | Unloaded | HalfSold => {
                replay(&c)?;
                interrupted_trade(&c)?;
                checks += 1;
                if e.phase == Paid {
                    c.trade_action(0, TradeAction::Treaty)?;
                    c.trade_action(0, TradeAction::Border)?;
                    c.step();
                    if c.world.trade.entries[0].phase != Paid {
                        return Err("Closed border released wagon".into());
                    }
                    c.trade_action(0, TradeAction::Border)?;
                    c.trade_action(0, TradeAction::Sell)?;
                } else if e.phase == Unloaded {
                    let mut fault = c.clone();
                    fault.edit(e.shop, e.shop, Erase);
                    for _ in 0..16 {
                        fault.step();
                    }
                    if fault.world.trade.entries[0].phase != Porters {
                        return Err("Missing shop accepted tools".into());
                    }
                }
            }
            Home => break,
            _ => {}
        }
        c.step();
    }
    let t = &c.world.trade;
    let a = t.accounts();
    let e = &t.entries[0];
    if checks != 4
        || !e.detour
        || !e.settled()
        || e.custody() != [0, 0, 4, 0, 0, 8]
        || a.guild != 2
        || a.treasury != 9
        || a.merchant != 139
        || a.municipal_business != 25
        || a.smith != 600
        || a.apprentice != -600
        || a.forge_debt != 90
        || a.shops != -200
        || a.weaver != 50
        || a.customer != -25
    {
        return Err(format!("V05 mismatch {a:?}, {e:?}"));
    }
    for key in ["Mira", "gate", "E1", "Oak"] {
        if t.lookup_trade(key).len() != 1 {
            return Err("Missing assessment index".into());
        }
    }
    Ok(
        serde_json::json!({"reload_boundaries":checks,"fault_branches":checks*2,"market_remedies":2,"entry":e,"shop":8,"stored":4,"fees":11,"accounts":a,"forge":t.forge}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn east_gate_matrix() {
        trade_check().unwrap();
    }
    #[test]
    fn second_entry_and_covenant() {
        let mut c = trade_fixture();
        let site = c.world.trade.forge.as_ref().unwrap().site;
        assert_eq!(c.edit(site, site, Erase), 0);
        assert!(c.trade_action(site, TradeAction::Sell).is_err());
        for _ in 0..2 {
            c.trade_action(0, TradeAction::Dispatch).unwrap();
            assert!(c.trade_action(0, TradeAction::Dispatch).is_err());
            for _ in 0..50 {
                c.step();
            }
            c.trade_action(0, TradeAction::Treaty).unwrap();
        }
        assert_eq!(c.world.trade.accounts().treasury, 24);
        c.trade_action(site, TradeAction::Sell).unwrap();
        c.world.ticks = 719;
        c.step();
        let a = c.world.trade.accounts();
        assert_eq!(a.apprentice, -575);
        assert_eq!(a.municipal_business, 25);
        assert!(c.valid_trade());
        let mut bad = c.clone();
        bad.world.trade.entries[0].paid_at = None;
        let before = c.world.clone();
        assert!(c.restore(&bad.encode().unwrap()).is_err());
        assert_eq!(before, c.world);
    }
    #[test]
    fn hold_and_retry() {
        let mut c = trade_fixture();
        c.trade_action(0, TradeAction::Dispatch).unwrap();
        for _ in 0..3 {
            c.step();
        }
        let e = &mut c.world.trade.entries[0];
        assert_eq!(e.settle(24, 8), None);
        assert_eq!(e.treasury(), 0);
        assert_eq!(e.settle(25, 9), Some(25));
        assert_eq!(e.settle(26, 9), Some(25));
        assert_eq!(e.treasury(), 9);
    }
}
