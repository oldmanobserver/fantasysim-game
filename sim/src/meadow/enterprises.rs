//! Operating firms expand with retained earnings. Insolvency pauses production
//! and auctions while preserving the building, inventory and existing debts.
use super::*;
mod development;

fn no_interruptions(n: &u8) -> bool {
    *n == 0
}
const COST: i64 = 120;
const RUN: u8 = 35;
const PAYROLL: i64 = 11;

#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enterprises {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hiring: bool,
    books: BTreeMap<Id, Book>,
    last_tick: u64,
    opened: u64,
    pub(in crate::meadow) expansions: u64,
    #[serde(default)]
    pub household_investments: u64,
    #[serde(default)]
    pub distributions: u64,
    #[serde(default)]
    pub reinvested: u64,
    #[serde(default)]
    pub bonuses: u64,
    #[serde(default)]
    vacated: u64,
    failures: u64,
    rescues: u64,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    kind: Use,
    founded: u64,
    #[serde(default)]
    building: development::Building,
    #[serde(default)]
    normal_sales: i64,
    #[serde(default)]
    repeat_sales: u8,
    #[serde(default)]
    training: u8,
    profitable: u8,
    short: u8,
    expanded: bool,
    #[serde(default)]
    large: bool,
    #[serde(default)]
    growth: u8,
    #[serde(default)]
    losses: u8,
    #[serde(default, skip_serializing_if = "no_interruptions")]
    interrupted: u8,
    #[serde(default, skip_serializing_if = "no_interruptions")]
    wear: u8,
    // Retain built space even after a loss of operating capacity.
    #[serde(default, skip_serializing_if = "no_interruptions")]
    floors_added: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    cooperative: bool,
    bankrupt: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stake: Option<Stake>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stake {
    home: Id,
    remaining: i64,
}
impl Book {
    fn new(kind: Use, day: u64) -> Self {
        Book {
            kind,
            founded: day,
            building: Default::default(),
            normal_sales: 0,
            repeat_sales: 0,
            training: 0,
            profitable: 0,
            short: 0,
            expanded: false,
            large: false,
            growth: 0,
            losses: 0,
            interrupted: 0,
            wear: 0,
            floors_added: 0,
            cooperative: false,
            bankrupt: None,
            stake: None,
        }
    }
}
impl Stake {
    fn dividend(&mut self, profit: i64, spare: i64) -> i64 {
        let paid = (profit.max(0) / 4).min(spare.max(0)).min(self.remaining);
        self.remaining -= paid;
        paid
    }
}
// Bridge a quiet day only when a week of payroll is already in the bank.
fn stable_jobs(normal: i64, cash: i64, wage: i64) -> i64 {
    (normal / wage).min(cash / (7 * wage))
}

#[test]
fn workforce_buffer_respects_both_demand_and_cash() {
    assert_eq!(stable_jobs(60, 210, 10), 3);
    assert_eq!(stable_jobs(20, 700, 10), 2);
    assert_eq!(stable_jobs(0, 700, 10), 0);
}

// Two weeks of equipment servicing and cross-training, including worker stipends.
fn renewal_price(staff: i64, cash: i64, payroll: i64, profit: i64) -> Option<i64> {
    let cost = 14 * (3 + staff);
    (staff >= 2 && profit > 0 && cash >= cost + 2 * COST + 7 * payroll).then_some(cost)
}

#[test]
fn renewal_protects_unprofitable_and_cash_poor_crews() {
    assert_eq!(renewal_price(3, 555, 33, 1), Some(84));
    assert_eq!(renewal_price(3, 554, 33, 1), None);
    assert_eq!(renewal_price(3, 555, 33, 0), None);
    assert_eq!(renewal_price(1, 555, 11, 20), None);
}

impl Book {
    fn fitout(&self, district: bool) -> i64 {
        let base = if self.cooperative { COST / 2 } else { COST };
        base - if district { 20 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Premises {
    pub grade: u8,
    pub wear: u8,
    pub closed: bool,
    pub cooperative: bool,
    pub district: bool,
}

impl Enterprises {
    pub(super) fn base_wage(&self, id: Id, kind: Use) -> i64 {
        if !self.hiring {
            return PAYROLL;
        }
        let rate = match kind {
            Farms => 10,
            Industry => 12,
            _ => PAYROLL,
        };
        rate + i64::from(self.expanded(id))
    }
    pub fn health(&self) -> (usize, usize, usize) {
        (
            self.books.len(),
            self.books.values().filter(|b| b.interrupted == 3).count(),
            self.books.values().filter(|b| b.bankrupt.is_some()).count(),
        )
    }
    pub(super) fn for_sale(&self, id: Id, tick: u64) -> bool {
        self.books
            .get(&id)
            .and_then(|b| b.bankrupt)
            .is_some_and(|since| (tick + 240) / 720 >= since + 4)
    }
    pub(super) fn open(&self, id: Id) -> bool {
        self.books
            .get(&id)
            .is_none_or(|b| b.bankrupt.is_none() && b.interrupted < 3)
    }
    pub(super) fn storage_bonus(&self, id: Id) -> u32 {
        self.books
            .get(&id)
            .map_or(0, |b| 6 * u32::from(b.building.grade))
    }
    pub(super) fn maintenance(&self, id: Id) -> i64 {
        self.books
            .get(&id)
            .map_or(0, |b| i64::from(b.building.grade) / 3)
    }
    pub(super) fn expanded(&self, id: Id) -> bool {
        self.books.get(&id).is_some_and(|b| b.expanded)
    }
    pub(super) fn industry_bonus(&self, id: Id) -> i64 {
        if self
            .books
            .get(&id)
            .is_some_and(|b| b.kind == Industry && b.expanded)
        {
            3
        } else {
            0
        }
    }
    pub(super) fn retain_sites(&mut self, sites: &BTreeMap<Id, Use>) {
        self.books.retain(|id, b| {
            if b.stake
                .as_ref()
                .is_some_and(|s| sites.get(&s.home) != Some(&Homes))
            {
                b.stake = None;
            }
            sites.get(id) == Some(&b.kind)
        });
    }
}

impl City {
    /// Two thriving peers within six tiles on the same road network
    /// share fitting costs. Snapshot before daily reviews to avoid ID bias.
    pub fn premises(&self, id: Id) -> Premises {
        let w = &self.world;
        let Some(b) = w.enterprises.books.get(&id) else {
            return Premises::default();
        };
        let closed = !w.enterprises.open(id) || !w.society.open(id);
        let district = !closed
            && matches!(b.kind, Commerce | Industry)
            && self.district(id).is_some_and(|net| {
                let x = i32::from(id % SIDE);
                let z = i32::from(id % PLANE / SIDE);
                let mut peers = 0;
                for dz in -6i32..=6 {
                    let radius = 6 - dz.abs();
                    // Only scan roots in this row, never count every cell of a shop.
                    let layer = floor(id) * PLANE;
                    let Some(left) = tile((x - radius).max(0), z + dz) else {
                        continue;
                    };
                    let right = tile((x + radius).min(i32::from(SIDE) - 1), z + dz).unwrap();
                    for (&other, peer) in w.enterprises.books.range(left + layer..=right + layer) {
                        if other != id
                            && peer.kind == b.kind
                            && peer.expanded
                            && peer.wear < 2
                            && w.enterprises.open(other)
                            && w.society.open(other)
                            && self.district(other) == Some(net)
                            && w.finance.firms.get(&other).is_some_and(|a| a.profit() > 0)
                        {
                            peers += 1;
                            if peers == 2 {
                                return true;
                            }
                        }
                    }
                }
                false
            });
        Premises {
            grade: b.floors_added,
            wear: b.wear,
            closed,
            cooperative: b.cooperative,
            district,
        }
    }

    /// Open, funded positions by road district. Count each firm only once.
    pub fn vacancies(&self) -> BTreeMap<Id, u32> {
        let w = &self.world;
        let mut occupied = BTreeMap::<Id, u32>::new();
        for j in w.economy.residents.values().filter_map(|r| r.job) {
            *occupied.entry(j).or_default() += 1;
        }
        let mut net = BTreeMap::<Id, u32>::new();
        for &id in w.finance.firms.keys() {
            if !w
                .lots
                .get(&id)
                .is_some_and(|l| l.built() && matches!(l.kind, Farms | Commerce | Industry))
                || !w.enterprises.open(id)
                || !w.society.open(id)
            {
                continue;
            }
            if let Some(d) = self.district(id) {
                *net.entry(d).or_default() += (self.job_limit(id) as u32)
                    .saturating_sub(occupied.get(&id).copied().unwrap_or(0));
            }
        }
        net
    }
    /// Installed positions remain even when cash or a policy limits hiring.
    pub fn work_posts(&self, id: Id) -> usize {
        let w = &self.world;
        let Some(plot) = w.plots.get(&id) else {
            return 0;
        };
        let Some(lot) = w.lots.get(&id) else {
            return 0;
        };
        if let Some(t) = self.taproom(id) {
            return (1 + usize::from(t.wide)) * (1 + usize::from(t.deep));
        }
        let area = usize::from(plot.width) * usize::from(plot.depth);
        let base = site_jobs(lot.kind, area);
        let stage = w
            .enterprises
            .books
            .get(&id)
            .map_or(0, |b| usize::from(b.expanded) + usize::from(b.large));
        let fitted = base + stage * base.div_ceil(2);
        if matches!(lot.kind, Commerce | Industry) && !self.extraction(id) {
            // Four separate approaches per staffed shop or workshop floor.
            fitted.min(4 * self.workplace_storeys(id))
        } else {
            fitted
        }
    }
    pub fn job_limit(&self, id: Id) -> usize {
        let w = &self.world;
        if !w.enterprises.hiring {
            return 1;
        }
        if !w.plots.contains_key(&id) {
            return 1;
        };

        let funded = w.finance.firms.get(&id).map_or(1, |a| {
            let wage = a.bid + w.enterprises.base_wage(id, w.lots[&id].kind);
            let funding = (a.cash / (2 * wage)).clamp(1, 24) as usize;
            // Local receipts must support the extra payroll if exports stop.
            if w.finance.market.is_some() {
                // Let a profitable site try one extra hire. Unsold output
                // cannot finance a whole crew out of accumulated reserves.
                let buffered = w.enterprises.books.get(&id).map_or(0, |b| {
                    let jobs = stable_jobs(b.normal_sales, a.cash, wage);
                    // A trained relief worker can stay on during a dip, within cash limits.
                    jobs + i64::from(b.training > 0 && jobs > 0 && a.cash >= 7 * wage * (jobs + 1))
                });
                let current = a.net_sales().max(0) / wage + i64::from(a.profit() > 0);
                funding.min(current.max(buffered).clamp(1, 24) as usize)
            } else if w.finance.exports && !w.society.embargo() {
                funding
            } else {
                funding.min((a.sales / wage).clamp(1, 24) as usize)
            }
        });
        self.work_posts(id).min(funded)
    }

    pub(in crate::meadow) fn idle_districts(&self) -> std::collections::BTreeSet<Id> {
        self.workforce()
            .1
            .into_iter()
            .filter_map(|home| self.district(home))
            .collect()
    }

    pub(super) fn enterprises_day(&mut self) {
        let day = self.day();
        let w = &self.world;
        if w.ticks % 720 != 480 || w.enterprises.last_tick >= w.ticks {
            return;
        }
        if w.finance
            .housing
            .as_ref()
            .is_some_and(|m| m.active && m.development)
            && w.enterprises
                .books
                .keys()
                .any(|&id| w.enterprises.for_sale(id, w.ticks))
        {
            self.family_offer(true);
        }
        let w = &self.world;
        let idle = if w.enterprises.hiring && w.finance.market.is_some() && !w.finance.unlimited {
            self.idle_districts()
        } else {
            Default::default()
        };
        let discounts: std::collections::BTreeSet<_> = w
            .enterprises
            .books
            .iter()
            .filter(|(id, b)| !b.expanded && b.profitable >= 20 && self.premises(**id).district)
            .map(|(&id, _)| id)
            .collect();
        let w = &mut self.world;
        let mut staffed = BTreeMap::<Id, i64>::new();
        for j in w.economy.residents.values().filter_map(|r| r.job) {
            *staffed.entry(j).or_default() += 1;
        }
        // Count occupied addresses once, only while a private site awaits reuse.
        let mut homes = BTreeMap::<Id, usize>::new();
        if w.enterprises.books.values().any(|b| b.bankrupt.is_some()) {
            for &id in w.finance.households.keys() {
                if let Some(p) = w.plots.get(&id) {
                    *homes.entry(self.network[p.front as usize]).or_default() += 1;
                }
            }
        }
        let mut rebuild = false;
        let roll = &mut w.enterprises;
        roll.last_tick = w.ticks;
        let now = (w.ticks + 240) / 720;
        let f = &mut w.finance;
        for (&id, account) in &mut f.firms {
            let Some(lot) = w
                .lots
                .get(&id)
                .filter(|l| l.built() && matches!(l.kind, Farms | Commerce | Industry))
            else {
                continue;
            };
            let book = roll.books.entry(id).or_insert_with(|| {
                roll.opened += 1;
                Book::new(lot.kind, day)
            });
            if book.training > 0 {
                book.training -= 1;
                rebuild |= book.training == 0;
            }
            // Private firms furlough staff after three loss-making reviews
            // in their affected sector. A cash failure still takes priority.
            let shock = f
                .market
                .as_ref()
                .and_then(|m| m.cycle.as_ref())
                .is_some_and(|c| match lot.kind {
                    Farms => c.crop() == 0,
                    _ => c.demand() == 20,
                })
                && !w.banking.city_owned(id);
            book.normal_sales = if roll.hiring
                && f.market.is_some()
                && !f.unlimited
                && !shock
                && book.bankrupt.is_none()
            {
                (6 * book.normal_sales + account.net_sales().clamp(0, 10000)) / 7
            } else {
                0
            };
            let repeat = w.settlement_source.is_none()
                || book.sales_window(
                    account.profit() > 0
                        && account.net_sales() > 0
                        && staffed.contains_key(&id)
                        && book.bankrupt.is_none(),
                );
            let commercial = matches!(book.kind, Commerce | Industry);
            if commercial || book.building.grade > 0 {
                if book.bankrupt.is_some()
                    || book.interrupted == 3
                    || account.profit() < 0
                    || account.cash < PAYROLL
                {
                    book.wear = (book.wear + 1).min(6);
                } else if account.profit() > 0 {
                    book.wear = book.wear.saturating_sub(1);
                }
            }
            if book.interrupted == 3 {
                if !shock {
                    book.interrupted = 0;
                    rebuild = true;
                }
                continue;
            }
            if let Some(since) = book.bankrupt {
                // Underwriters advance four payrolls after seven idle days
                // only if exports and road access have returned.
                let connected = w
                    .plots
                    .get(&id)
                    .is_some_and(|p| self.network[p.front as usize] != SIZE);
                // A vacant shell needs a local workforce before outside owners
                // will refinance. Opening exports alone cannot fund an empty town.
                let occupied =
                    connected && homes.contains_key(&self.network[w.plots[&id].front as usize]);
                let refinance = f.exports
                    && !w.society.embargo()
                    && !w.cycles.frozen()
                    && occupied
                    && now - since >= 7;
                // A local tenant can take over once per address. Retain the
                // plot, stock and liabilities and account for outside capital.
                let convert = roll.hiring
                    && commercial
                    && !book.cooperative
                    && !refinance
                    && !shock
                    && connected
                    && !w.banking.city_owned(id)
                    && w.society.open(id)
                    && account.cash < 4 * PAYROLL
                    && now - since >= 14
                    && homes
                        .get(&self.network[w.plots[&id].front as usize])
                        .copied()
                        .unwrap_or(0)
                        >= 4;
                let bridge = (refinance || convert)
                    && account.cash < 4 * PAYROLL
                    && !w.banking.city_owned(id);
                if bridge && w.settlement_source.is_some() {
                    if f.leases.get(&id).is_some_and(|l| l.defaulted())
                        || !w.capital.renovate(id, 4 * PAYROLL - account.cash)
                    {
                        continue;
                    }
                    book.wear = 0;
                }
                if convert {
                    book.cooperative = true;
                    book.founded = day;
                    book.wear = 0;
                    roll.opened += 1;
                }
                if bridge {
                    let investment = 4 * PAYROLL - account.cash;
                    f.outside -= investment;
                    account.cash += investment;
                }
                if (account.cash >= 4 * PAYROLL || w.banking.city_owned(id))
                    && !f.leases.get(&id).is_some_and(|l| l.defaulted())
                {
                    book.building.vacant = false;
                    book.bankrupt = None;
                    roll.rescues += 1;
                    rebuild = true;
                }
                continue;
            }
            let short = account.cash < PAYROLL
                && account.sales < PAYROLL
                && !w.banking.city_owned(id)
                && (staffed.contains_key(&id)
                    || book.short > 0
                    || !w.society.open(id)
                    || w.capital.projects.contains_key(&id));
            book.short = if short { book.short + 1 } else { 0 };
            if book.short == 3 || f.leases.get(&id).is_some_and(|l| l.defaulted()) {
                book.interrupted = 0;
                book.training = 0;
                book.repeat_sales = 0;
                book.bankrupt = Some(now);
                book.stake = None;
                if commercial || book.building.grade > 0 {
                    book.wear = 6;
                }
                book.short = 0;
                book.expanded = false;
                book.large = false;
                book.growth = 0;
                book.losses = 0;
                book.profitable = 0;
                roll.failures += 1;
                rebuild = true;
                continue;
            }
            if shock && account.net_sales() < account.wages && staffed.contains_key(&id) {
                book.interrupted += 1;
                if book.interrupted == 3 {
                    book.short = 0;
                    book.growth = 0;
                    if !book.expanded {
                        book.profitable = 0;
                    }
                    rebuild = true;
                    continue;
                }
            } else {
                book.interrupted = 0;
            }
            let staff = staffed.get(&id).copied().unwrap_or(0);
            let payroll = account.wages.max(staff * PAYROLL);
            let reserve = if roll.hiring {
                (payroll * 3).max(10 * PAYROLL)
            } else {
                10 * PAYROLL
            };
            // Bring a funded expansion forward when the area has job seekers.
            let progress = if !shock
                && account.cash >= reserve + COST
                && !w.banking.city_owned(id)
                && w.plots
                    .get(&id)
                    .is_some_and(|p| idle.contains(&self.network[p.front as usize]))
            {
                2
            } else {
                1
            };
            if let Some(stake) = &mut book.stake {
                if let Some(home) = f.households.get_mut(&stake.home) {
                    let amount = stake.dividend(account.profit(), account.cash - reserve);
                    home.cash += amount;
                    account.cash -= amount;
                    roll.distributions = roll.distributions.saturating_add(amount as u64);
                    rebuild |= amount > 0;
                }
                if stake.remaining == 0 || !f.households.contains_key(&stake.home) {
                    book.stake = None;
                }
            }
            if book.training == 0
                && roll.hiring
                && f.market.is_some()
                && !f.unlimited
                && !shock
                && !w.banking.city_owned(id)
                && w.society.open(id)
                && now.is_multiple_of(7)
            {
                if let Some(cost) = renewal_price(staff, account.cash, payroll, account.profit()) {
                    let mut paid = 0;
                    for worker in w.economy.residents.values().filter(|r| r.job == Some(id)) {
                        if let Some(home) = f.households.get_mut(&worker.home) {
                            home.cash += 2;
                            paid += 2;
                        }
                    }
                    account.cash -= cost;
                    f.outside += cost - paid;
                    roll.reinvested = roll.reinvested.saturating_add(cost as u64);
                    roll.bonuses = roll.bonuses.saturating_add(paid as u64);
                    book.training = 14;
                    book.wear = book.wear.saturating_sub(2);
                    rebuild = true;
                }
            }
            if book.expanded && roll.hiring {
                let profit = account.profit();
                book.losses = if profit < 0 || staff == 0 {
                    book.losses + 1
                } else {
                    0
                };
                if book.losses >= 7 {
                    if book.large {
                        book.large = false;
                    } else {
                        book.expanded = false;
                        book.profitable = 0;
                    }
                    book.losses = 0;
                    book.growth = 0;
                    rebuild = true;
                    continue;
                }
                book.growth = if repeat && !book.large && profit > 0 && staff >= 3 {
                    (book.growth + progress).min(RUN)
                } else if f.market.is_some() && staff >= 3 {
                    book.growth.saturating_sub(2)
                } else {
                    0
                };
                if book.growth == RUN && account.cash >= 2 * COST + reserve {
                    account.cash -= 2 * COST;
                    f.outside += 2 * COST;
                    book.large = true;
                    if commercial {
                        book.floors_added = 2;
                    }
                    book.growth = 0;
                    roll.expansions += 1;
                    rebuild = true;
                }
            }
            if !book.expanded {
                if repeat && account.profit() > 0 && staffed.contains_key(&id) {
                    book.profitable = (book.profitable + progress).min(RUN);
                } else if roll.hiring && f.market.is_some() && staffed.contains_key(&id) {
                    // A quiet day delays investment without wiping out weeks of gains.
                    book.profitable = book.profitable.saturating_sub(2);
                } else {
                    book.profitable = 0;
                }
                let cost = book.fitout(discounts.contains(&id));
                // A worker household can accelerate the first fit-out.
                // Its claim belongs to the home and ends on default or demolition.
                if (21..RUN).contains(&book.profitable)
                    && book.stake.is_none()
                    && roll.hiring
                    && f.market.is_some()
                    && !f.unlimited
                    && !shock
                    && !w.banking.city_owned(id)
                    && account.profit() > 0
                    && account.cash >= reserve + cost / 2
                {
                    let investor = w
                        .economy
                        .residents
                        .values()
                        .filter(|r| r.job == Some(id))
                        .filter_map(|r| f.households.get(&r.home).map(|h| (h.cash, r.home)))
                        .filter(|(cash, _)| *cash >= 1000 + cost / 2)
                        .max();
                    if let Some((_, home)) = investor {
                        let principal = cost / 2;
                        f.households.get_mut(&home).unwrap().cash -= principal;
                        account.cash += principal;
                        book.stake = Some(Stake {
                            home,
                            remaining: principal + principal / 4,
                        });
                        book.profitable = RUN;
                        roll.household_investments = roll.household_investments.saturating_add(1);
                    }
                }
                if book.profitable == RUN && account.cash >= cost + reserve {
                    account.cash -= cost;
                    f.outside += cost;
                    book.expanded = true;
                    if commercial {
                        book.floors_added = book.floors_added.max(1);
                    }
                    rebuild |= roll.hiring;
                    roll.expansions += 1;
                }
            }
        }
        if self.develop_businesses(&staffed) || rebuild {
            self.rebuild();
        }
    }
    pub(super) fn valid_enterprises(&self) -> bool {
        let w = &self.world;
        let r = &w.enterprises;
        let reviews = r.last_tick.saturating_add(240) / 720;
        let events = reviews.saturating_mul(u64::from(SIZE));
        r.last_tick <= w.ticks
            && (r.last_tick == 0 || r.last_tick % 720 == 480)
            && r.opened <= events
            && r.bonuses <= r.reinvested / 7
            && r.expansions <= events
            && r.household_investments <= r.expansions
            && r.distributions <= r.household_investments.saturating_mul(75)
            && r.failures <= events
            && r.vacated <= events
            && r.rescues <= r.failures.saturating_add(r.vacated)
            && r.books.len() as u64 <= r.opened
            && r.books.iter().all(|(&id, b)| {
                id < SIZE
                    && matches!(b.kind, Farms | Commerce | Industry)
                    && w.lots
                        .get(&id)
                        .is_some_and(|l| l.built() && l.kind == b.kind)
                    && (1..=self.day()).contains(&b.founded)
                    && b.stake.as_ref().is_none_or(|s| {
                        b.bankrupt.is_none()
                            && (1..=75).contains(&s.remaining)
                            && w.lots
                                .get(&s.home)
                                .is_some_and(|l| l.kind == Homes && l.built())
                            && w.finance.households.contains_key(&s.home)
                    })
                    && b.building.valid(id, b.kind, self.day())
                    && b.training <= 14
                    && (b.training == 0 || b.bankrupt.is_none())
                    && b.floors_added <= 2
                    && b.wear <= 6
                    && (!b.building.vacant || b.bankrupt.is_some())
                    && (b.kind != Farms
                        || (!b.cooperative
                            && (b.building.grade > 0 || b.wear == 0)
                            && b.floors_added == 0))
                    && b.interrupted <= 3
                    && (b.interrupted == 0 || b.bankrupt.is_none())
                    && b.short < 3
                    && b.losses < 7
                    && b.repeat_sales < 128
                    && (0..=10000).contains(&b.normal_sales)
                    && b.growth <= RUN
                    && (b.expanded || (!b.large && b.growth == 0 && b.losses == 0))
                    && (!b.large || b.growth == 0)
                    && b.profitable <= RUN
                    && (!b.expanded || b.profitable == RUN)
                    && b.bankrupt.is_none_or(|since| {
                        (1..=reviews).contains(&since)
                            && !b.expanded
                            && b.short == 0
                            && b.profitable == 0
                    })
            })
    }
    pub fn enterprise_lines(&self, selected: Option<Id>) -> Vec<String> {
        let r = &self.world.enterprises;
        let closed = r.books.values().filter(|b| b.bankrupt.is_some()).count();
        let mut out = vec![
            format!("Sites {}   Closed {closed}", r.books.len()),
            format!("Founded {}   Expanded {}", r.opened, r.expansions),
            format!("Failures {}   Restarts {}", r.failures, r.rescues),
            format!("Reinvested {} / staff {}", r.reinvested, r.bonuses),
        ];
        if let Some(m) = &self.world.finance.market {
            out.extend((0..3).map(|i| m.line(i)));
        }
        let focus = selected
            .filter(|&i| i < SIZE)
            .and_then(|h| r.books.get_key_value(&self.root(h)))
            .or_else(|| {
                r.books
                    .iter()
                    .find(|(_, b)| b.interrupted == 3 || b.bankrupt.is_some() || b.short > 0)
            })
            .or_else(|| r.books.iter().next());
        if let Some((&id, b)) = focus {
            if selected.is_some_and(|i| i < SIZE && self.root(i) == id) {
                out = self.building_report(id, b);
            }
            let label = match b.kind {
                Farms => "Farm",
                Commerce => "Market",
                _ => "Workshop",
            };
            let district = self.district(id);
            let rivals = r
                .books
                .iter()
                .filter(|(i, p)| {
                    **i != id
                        && p.kind == b.kind
                        && district.is_some()
                        && self.district(**i) == district
                        && p.bankrupt.is_none()
                        && p.interrupted < 3
                        && self.world.society.open(**i)
                })
                .count();
            out.push(format!("{label} {id}   Founded Day {}", b.founded));
            out.extend(self.investment_report(id).into_iter().take(2));
            if b.training > 0 {
                out.push(format!("Cross-training {}d left", b.training));
            }
            let site = self.premises(id);
            let area = if !site.district {
                "Local"
            } else if b.kind == Commerce {
                "Merchant row"
            } else {
                "Craft quarter"
            };
            out.push(format!("{area}  Rivals {rivals}  Wear {}/6", b.wear));
            if let Some(s) = &b.stake {
                out.push(format!("Home {} / {} crowns left", s.home, s.remaining));
            }
            if b.cooperative {
                out.push("Local cooperative".into());
            }
            if r.hiring {
                let jobs = self
                    .world
                    .economy
                    .residents
                    .values()
                    .filter(|p| p.job == Some(id))
                    .count();
                out.push(format!(
                    "Staff {jobs} / {} funded posts",
                    self.job_limit(id)
                ));
                let bid = self.world.finance.firms.get(&id).map_or(0, |a| a.bid);
                out.push(format!(
                    "Wage {} + {bid} bid + skill",
                    r.base_wage(id, b.kind)
                ));
            }
            if let Some(a) = self.world.finance.firms.get(&id) {
                out.push(format!("Cash {}   Sales {}", a.cash, a.sales));
                out.push(format!("Costs {}   Net {:+}", a.overhead, a.profit()));
                out.push(format!("Pay {}   Levy {}", a.wages, a.levy));
            }
            if b.interrupted == 3 {
                out.push("Closed during crisis".into());
                out.push("Reopens in recovery".into());
            } else if let Some(since) = b.bankrupt {
                let n = 7u64.saturating_sub((self.world.ticks + 240) / 720 - since);
                out.push(
                    if b.building.vacant {
                        "Vacant after relocation"
                    } else {
                        "Bankrupt / payroll failed"
                    }
                    .into(),
                );
                out.push("Restart needs 44 crowns or city".into());
                out.push("Try Bank credit or exports".into());
                out.push(format!("Trade review in {n} live days"));
                if r.hiring && !b.cooperative && b.kind != Farms {
                    out.push("Day 14 co-op needs 4 homes + road".into());
                } else {
                    out.push("Restore road and trade".into());
                }
            } else {
                out.push(
                    if !self.world.society.open(id) {
                        "Strike"
                    } else if !self.staffed(id) {
                        "Waiting for staff"
                    } else if b.large {
                        "Large business"
                    } else if b.expanded {
                        "Expanded"
                    } else {
                        "Trading"
                    }
                    .into(),
                );
                out.push(format!("Payroll risk {} / 3 days", b.short));
                if b.expanded {
                    if r.hiring {
                        if !b.large {
                            out.push(format!("Growth {} / 35   Staff 3+", b.growth));
                            out.push("240 + payroll reserve".into());
                        }
                        out.push(format!("Loss or idle {} / 7 days", b.losses));
                    }
                    out.push(
                        if b.kind == Industry && self.world.finance.market.is_some() {
                            "Limited export orders"
                        } else if b.kind == Industry {
                            "Export premium +3 crowns"
                        } else if b.kind == Farms {
                            "Harvest and storage improvements"
                        } else {
                            "Shorter customer queues"
                        }
                        .into(),
                    )
                } else {
                    out.push(format!("Profit run {} / 35 days", b.profitable));
                    let cost = b.fitout(site.district);
                    out.push(format!("{cost} crowns + payroll reserve"));
                }
            }
        } else {
            out.push("Zone farms, shops or industry".into());
            out.push("Books open at live midnight".into());
        }
        if let Some(id) = selected.filter(|&id| id < SIZE) {
            let id = self.root(id);
            if self
                .world
                .lots
                .get(&id)
                .is_some_and(|l| !l.built() && matches!(l.kind, Farms | Commerce | Industry))
            {
                out.truncate(4);
                out.extend(self.investment_report(id));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn investment_pays_only_from_profit_above_payroll() {
        let mut stake = Stake {
            home: 1,
            remaining: 75,
        };
        assert_eq!(stake.dividend(-1, 100), 0);
        assert_eq!(stake.dividend(40, -1), 0);
        assert_eq!(stake.dividend(40, 8), 8);
        assert_eq!(stake.dividend(400, 500), 67);
        assert_eq!(stake.dividend(400, 500), 0);
    }
    #[test]
    fn nearby_peers_reduce_investment() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (x, z, u, v, k) in [
            (1, 5, 20, 5, Road),
            (1, 6, 10, 8, Homes),
            (12, 3, 19, 4, Industry),
        ] {
            c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
        }
        for _ in 0..38 * 720 {
            c.step();
        }
        let id = *c
            .world
            .enterprises
            .books
            .keys()
            .find(|&&i| c.premises(i).district && c.staffed(i))
            .unwrap();
        let b = c.world.enterprises.books.get_mut(&id).unwrap();
        b.expanded = false;
        b.profitable = RUN - 1;
        let a = c.world.finance.firms.get_mut(&id).unwrap();
        a.cash = 210;
        a.sales = 50;
        c.world.ticks += 720 - c.world.ticks % 720 + 480;
        c.enterprises_day();
        assert_eq!(c.world.finance.firms[&id].cash, 110);
        assert_eq!(c.premises(id).grade, 1);
        for (&other, b) in &mut c.world.enterprises.books {
            if other != id {
                b.wear = 2;
            }
        }
        assert!(!c.premises(id).district);
    }
    #[test]
    fn labour_expansion() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (x, z, u, v, k) in [
            (1, 5, 20, 5, Road),
            (1, 6, 10, 8, Homes),
            (12, 3, 16, 4, Industry),
        ] {
            c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
        }
        c.finance_action(finance::Action::Hiring)?;
        for _ in 0..720 {
            c.step();
        }
        let id = *c.world.finance.firms.keys().next().unwrap();
        let start = c.job_limit(id);
        for _ in 0..80 * 720 {
            c.step();
        }
        assert!(
            c.world.enterprises.books[&id].large,
            "{:?}",
            c.world.enterprises.books[&id]
        );
        assert!(c.job_limit(id) > start);
        assert!(c.valid_finance());
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        for town in [&mut c, &mut copy] {
            town.finance_action(finance::Action::Trade)?;
            for _ in 0..16 * 720 {
                town.step();
            }
            assert!(!town.world.enterprises.books[&id].expanded);
            assert!(town.valid_finance());
        }
        assert!(c.world == copy.world);
        Ok(())
    }
    #[test]
    fn labour_payroll() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        c.finance_action(finance::Action::Hiring)?;
        for _ in 0..720 {
            c.step();
        }
        let f = &c.world.finance;
        assert!(f.firms.values().any(|a| a.wages >= 20));
        assert_eq!(
            f.firms.values().map(|a| a.wages).sum::<i64>(),
            f.households.values().map(|a| a.wages).sum::<i64>()
        );
        assert!(c.valid_finance() && c.world.economy.conserved());
        let before = c.labour().1;
        c.finance_action(finance::Action::Trade)?;
        for _ in 0..1440 {
            c.step();
        }
        assert!(c.labour().1 > before);
        assert!(c.valid_finance() && c.world.economy.conserved());
        Ok(())
    }
    #[test]
    fn market_payroll() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.finance_action(finance::Action::Hiring)?;
        c.finance_action(finance::Action::Markets)?;
        for _ in 0..720 * 4 {
            c.step();
        }
        assert!(c.world.finance.firms.values().any(|a| a.bid > 0));
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        for town in [&mut c, &mut copy] {
            for _ in 0..720 {
                town.step();
            }
            let f = &town.world.finance;
            assert_eq!(
                f.firms.values().map(|a| a.wages).sum::<i64>(),
                f.households.values().map(|a| a.wages).sum::<i64>()
            );
            assert!(town.valid_finance());
        }
        assert!(c.world == copy.world);
        c.finance_action(finance::Action::Trade)?;
        for _ in 0..1440 {
            c.step();
        }
        for (&id, a) in &c.world.finance.firms {
            if a.sales == 0 {
                assert_eq!(a.bid, 0);
                assert_eq!(c.job_limit(id), 1);
            }
        }
        Ok(())
    }
    #[test]
    fn labour_roster() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        let original = c.labour();
        let staffed = c.total.staffed;
        c.finance_action(finance::Action::Hiring)?;
        assert!(c.labour().1 < original.1);
        assert_eq!(staffed, c.total.staffed);
        for (&id, r) in &c.world.economy.residents {
            if let Some(j) = r.job {
                assert!(c.working_age(id));
                assert_eq!(c.district(r.home), c.district(j));
                assert!(
                    c.world
                        .economy
                        .residents
                        .values()
                        .filter(|p| p.job == Some(j))
                        .count()
                        <= c.job_limit(j)
                );
            }
        }
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        assert!(c.world == copy.world);
        c.finance_action(finance::Action::Hiring)?;
        assert_eq!(c.labour(), original);
        Ok(())
    }
    #[test]
    fn private_development_vacant_shell() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 250, 100]);
        c.edit(124, 163, Road);
        c.edit(248, 287, Commerce);
        for _ in 0..1440 {
            c.step();
        }
        let id = *c.world.finance.firms.keys().next().unwrap();
        let plot = c.world.plots[&id];
        let f = &mut c.world.finance;
        f.outside += std::mem::take(&mut f.firms.get_mut(&id).unwrap().cash);
        for _ in 0..11 * 720 {
            c.step();
        }
        assert!(c.premises(id).closed);
        c.restore(&c.encode()?)?;
        c.edit(1, 20, Homes);
        for _ in 0..1440 {
            c.step();
        }
        assert!(!c.premises(id).closed);
        assert_eq!(plot, c.world.plots[&id]);
        assert!(c.valid_finance());
        Ok(())
    }

    #[test]
    fn trading_workshop_expands_fails_and_restarts() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (x, z, u, v, k) in [
            (1, 5, 20, 5, Road),
            (1, 6, 8, 8, Homes),
            (12, 3, 16, 4, Industry),
        ] {
            assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
        }
        while c.day() < 38 {
            c.step();
        }
        let id = *c.world.finance.firms.keys().next().unwrap();
        assert!(c.world.enterprises.expanded(id));
        assert!(c.world.finance.firms[&id].sales >= 16);
        c.finance_action(finance::Action::Trade)?;
        while c.day() < 105 && c.world.enterprises.open(id) {
            c.step();
        }
        assert!(!c.world.enterprises.open(id) && !c.staffed(id));
        assert_eq!(c.world.enterprises.books[&id].wear, 6);
        assert_eq!(c.premises(id).grade, 1);
        let bytes = c.encode()?;
        let mut local = City::new(46, c.capacity);
        local.restore(&bytes)?;
        local.finance_action(finance::Action::Hiring)?;
        for _ in 0..13 * 720 {
            local.step();
        }
        assert!(!local.world.enterprises.open(id));
        for _ in 0..720 {
            local.step();
        }
        let tenant = &local.world.enterprises.books[&id];
        assert!(tenant.cooperative && local.world.enterprises.open(id));
        assert_eq!((tenant.wear, tenant.fitout(false)), (0, 60));
        assert_eq!(local.premises(id).grade, 1);
        assert!(!tenant.expanded);
        assert!(local.valid_finance());
        let mut restored = City::new(46, c.capacity);
        restored.restore(&local.encode()?)?;
        assert!(local.world == restored.world);
        let mut copy = City::new(46, c.capacity);
        copy.restore(&bytes)?;
        for city in [&mut c, &mut copy] {
            city.finance_action(finance::Action::Trade)?;
            for _ in 0..24 * 720 {
                city.step();
            }
            assert!(city.world.enterprises.open(id) && city.staffed(id));
            assert!(!city.world.enterprises.expanded(id));
            assert!(city.valid_enterprises() && city.valid_finance());
            assert!(city.world.finance.cash > 0 && !city.world.finance.unlimited);
        }
        assert!(copy.world == c.world);
        Ok(())
    }
}

fn site_jobs(kind: Use, area: usize) -> usize {
    match kind {
        Farms => 2 + area / 2,
        Commerce => 2 + area,
        Industry => 3 + area,
        _ => 1,
    }
}
#[test]
fn premises_capacity_baseline() {
    for (kind, small, large) in [(Farms, 5, 10), (Commerce, 8, 18), (Industry, 9, 19)] {
        assert_eq!(site_jobs(kind, 6), small);
        assert_eq!(site_jobs(kind, 16), large);
    }
}

impl Book {
    fn sales_window(&mut self, viable: bool) -> bool {
        self.repeat_sales = ((self.repeat_sales << 1) | u8::from(viable)) & 127;
        self.repeat_sales.count_ones() >= 4
    }
}
#[test]
fn phase387_a_rush_cannot_fund_an_expansion() {
    let mut book = Book::new(Commerce, 1);
    for _ in 0..3 {
        assert!(!book.sales_window(true));
    }
    assert!(book.sales_window(true));
    for _ in 0..3 {
        assert!(book.sales_window(false));
    }
    assert!(!book.sales_window(false));
    for _ in 0..7 {
        assert!(!book.sales_window(false));
    }
    assert_eq!(book.repeat_sales, 0);
}
