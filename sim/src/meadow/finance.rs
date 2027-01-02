//! Crown accounts. Internal transfers conserve cash against the outside economy.
//! Settle each day, including projected days, before the next policy decision.
use super::*;
#[path = "competition.rs"]
mod competition;
mod leases;
mod residential;
pub use residential::HousingMarket;
mod market;
mod services_market;
pub use market::Market;
// Scratch space for one uninterrupted projection. Only the street layout,
// staff and district memberships stay fixed. Never persist across edits.
#[derive(Default)]
pub(super) struct Projection {
    roads: i64,
    budget: Option<i64>,
    upkeep: i64,
    jobs: Vec<(Id, Id, i64)>,
    workers: Vec<u64>,
    village_posts: std::collections::BTreeSet<usize>,
    shops: Vec<Id>,
    districts: Vec<Id>,
    mouths: BTreeMap<Id, i64>,
    auction: competition::Auction,
    baskets: Vec<([Option<Id>; 2], [i64; 2])>,
}
fn no_comforts(v: &[u8; 2]) -> bool {
    *v == [0; 2]
}
fn is_zero(n: &i64) -> bool {
    *n == 0
}
/// Daily averages in crowns. Residuals include rounding, later dividends and policy adjustments.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Statement {
    pub homes: i64,
    pub firms: [i64; 3],
    pub rent: i64,
    pub licenses: i64,
    pub duties: i64,
    pub payroll: i64,
    pub maintenance: i64,
    pub institutions: i64,
    pub administration: i64,
    pub imports: i64,
    pub events: i64,
    pub tourism: i64,
    pub exchange: i64,
}
impl Statement {
    pub fn income(&self) -> i64 {
        self.homes
            + self.firms.iter().sum::<i64>()
            + self.rent
            + self.licenses
            + self.duties
            + self.events
            + self.tourism
            + self.exchange
    }
    pub fn costs(&self) -> i64 {
        self.payroll + self.maintenance + self.institutions + self.administration + self.imports
    }
    fn valid(&self) -> bool {
        [
            self.homes,
            self.rent,
            self.licenses,
            self.duties,
            self.payroll,
            self.maintenance,
            self.institutions,
            self.administration,
            self.imports,
            self.events,
            self.tourism,
            self.exchange,
        ]
        .iter()
        .chain(&self.firms)
        .all(|v| (0..=LIMIT).contains(v))
    }
}
const CREDIT: i64 = 6000;
const OPENING: i64 = 20000;
pub(super) const LIMIT: i64 = 1_000_000_000_000_000;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Sector { industry: bool, raise: bool },
    Allocation(budgets::Action),
    TaxUp,
    TaxDown,
    FundingUp,
    FundingDown,
    Borrow,
    Bond,
    Repay,
    Relief,
    Trade,
    Unlimited,
    FairPrice,
    Hiring,
    Markets,
}
pub fn cost(k: Use) -> i64 {
    match k {
        Road => 2,
        Stone => 5,
        Clinic => 300,
        School => 450,
        _ => 0,
    }
}
#[derive(Clone, Default, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    /// Regional guests represented by the daily posting, already paid.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(in crate::meadow) guest_count: i64,
    #[serde(default)]
    trading_days: u8,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(in crate::meadow) bid: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(in crate::meadow) carts: i64,
    // Daily spending on entertainment and furnishings, respectively.
    #[serde(default, skip_serializing_if = "no_comforts")]
    pub(in crate::meadow) comforts: [u8; 2],
    #[serde(default)]
    pub(in crate::meadow) domestic: u8,
    pub cash: i64,
    pub value: i64,
    pub wages: i64,
    pub levy: i64,
    pub sales: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(in crate::meadow) overhead: i64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(in crate::meadow) emergency_due: i64,
    // Seller's quote in hundredths of a crown, and orders in the last statement.
    levy_fraction: i64,
    quote: i64,
    orders: u32,
    receipts: i64,
    // Household's last suppliers and fractional balance carried to tomorrow.
    pub(super) suppliers: [Option<Id>; 2],
    fraction: i64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finance {
    #[serde(default)]
    pub(super) pending_gate: i64,
    #[serde(default)]
    pub breakdown: Statement,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub housing: Option<HousingMarket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<Market>,
    #[serde(
        default,
        alias = "village",
        deserialize_with = "connected::members",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub councils: Vec<connected::Council>,
    pub cash: i64,
    pub net: i64,
    recent: VecDeque<i64>,
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    pub receipts: VecDeque<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sector_rates: Option<[u32; 2]>,
    pub debt: i64,
    pub price: i64,
    pub tax: u32,
    pub funding: u32,
    pub unlimited: bool,
    pub(in crate::meadow) leases: BTreeMap<Id, leases::Lease>,
    pub households: BTreeMap<Id, Account>,
    pub firms: BTreeMap<Id, Account>,
    pub exports: bool,
    fixed: bool,
    last_fixed: bool,
    pub bonds: i64,
    pub arrears: i64,
    pub revenue: i64,
    pub spending: i64,
    pub wages: i64,
    pub interest: i64,
    pub hardship: u32,
    pub construction: i64,
    pub customs: i64,
    pub(super) outside: i64,
    through: u64,
    // Last closed payroll only. Record actual transfers, including zero pay.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    payslips: BTreeMap<u64, (Id, Id, i64)>,
    bank: bool,
}
impl Default for Finance {
    fn default() -> Self {
        Self {
            pending_gate: 0,
            breakdown: Statement::default(),
            councils: vec![],
            market: None,
            cash: OPENING,
            net: 0,
            recent: VecDeque::new(),
            debt: 0,
            price: 3,
            sector_rates: None,
            receipts: VecDeque::new(),
            tax: 10,
            funding: 100,
            unlimited: false,
            housing: None,
            leases: BTreeMap::new(),
            households: BTreeMap::new(),
            firms: BTreeMap::new(),
            exports: true,
            fixed: false,
            last_fixed: false,
            bonds: 0,
            arrears: 0,
            revenue: 0,
            spending: 0,
            wages: 0,
            interest: 0,
            hardship: 0,
            construction: 0,
            customs: 0,
            outside: 0,
            through: 0,
            payslips: BTreeMap::new(),
            bank: false,
        }
    }
}
impl Account {
    pub fn qualifying_days(&self) -> u8 {
        self.trading_days
    }
    pub fn trading_margin(&self) -> i64 {
        self.profit()
    }
    fn license(&self, days: i64) -> i64 {
        if self.trading_days < 7 {
            return 0;
        }
        let property = (self.value / 500).clamp(1, 3) * days;
        property
            .min(self.profit().max(0) / 5)
            .min((self.cash - 2 * self.wages - 60).max(0))
    }
    fn assess(&mut self, base: i64, tax: u32) -> i64 {
        let charge = base * i64::from(tax) + self.levy_fraction;
        self.levy_fraction = charge % 100;
        charge / 100
    }
}
impl Account {
    pub(in crate::meadow) fn net_sales(&self) -> i64 {
        self.sales - self.overhead
    }
    pub(in crate::meadow) fn profit(&self) -> i64 {
        self.net_sales() - self.wages - self.levy
    }
    pub(in crate::meadow) fn emergency_bill(&mut self, cost: i64, defer: bool) -> i64 {
        let paid = self.cash.min(cost);
        self.cash -= paid;
        if defer {
            self.emergency_due = (self.emergency_due + cost - paid).min(60);
        }
        paid
    }
    fn repay_emergency(&mut self, days: i64) -> i64 {
        let paid = self
            .emergency_due
            .min(2 * days)
            .min((self.cash - 30).max(0));
        self.cash -= paid;
        self.emergency_due -= paid;
        paid
    }
    fn arriving_cash(area: i64, workers: Option<u8>) -> i64 {
        // Newcomers with confirmed posts can bring larger deposits.
        let capital = workers.map_or(95, |n| 40 + 45 * i64::from(n.min(3)));
        (capital - 4 * area).max(0)
    }
    fn pay_overhead(&mut self, area: i64, days: i64) {
        // Premises and consumables are paid after wages, before profit tax.
        self.overhead = (days * (1 + area / 6) + self.sales / 10).min(self.cash);
        self.cash -= self.overhead;
    }
}
#[test]
fn emergency_bills_protect_reserves_and_stop_at_the_limit() {
    let mut home = Account {
        cash: 1,
        ..Default::default()
    };
    assert_eq!(home.emergency_bill(2, true), 1);
    assert_eq!(home.emergency_due, 1);
    home.emergency_bill(60, true);
    assert_eq!(home.emergency_due, 60);
    home.cash = 31;
    assert_eq!(home.repay_emergency(7), 1);
    home.cash = 50;
    assert_eq!(home.repay_emergency(1), 2);
    assert_eq!((home.emergency_due, home.cash), (57, 48));
}
#[test]
fn starting_reserves_follow_jobs_and_plot_costs() {
    assert_eq!(Account::arriving_cash(3, None), 83);
    assert_eq!(Account::arriving_cash(3, Some(0)), 28);
    assert_eq!(Account::arriving_cash(3, Some(2)), 118);
    assert_eq!(Account::arriving_cash(3, Some(6)), 163);
}
#[test]
fn operating_costs_are_cash_limited_and_reduce_profit() {
    let mut firm = Account {
        cash: 40,
        sales: 60,
        wages: 30,
        levy: 2,
        ..Default::default()
    };
    firm.pay_overhead(6, 1);
    assert_eq!((firm.cash, firm.overhead, firm.profit()), (32, 8, 20));
    firm.cash = 1;
    firm.sales = 0;
    firm.pay_overhead(6, 1);
    assert_eq!((firm.cash, firm.overhead), (0, 1));
}
impl Finance {
    // The projection shows operating cash flow. Construction and borrowing
    // are one-off balance changes, outside this estimate.
    pub fn booked_day(&self) -> u64 {
        self.through
    }
    pub fn daily_balances(&self) -> impl DoubleEndedIterator<Item = i64> + '_ {
        self.recent.iter().copied()
    }
    pub fn weekly_net(&self) -> i64 {
        let recent = self.recent.iter().rev().take(6);
        (self.net + recent.clone().sum::<i64>()) * 7 / (1 + recent.count() as i64)
    }
    pub fn monthly_net(&self) -> i64 {
        (self.net + self.recent.iter().sum::<i64>()) * 30 / (1 + self.recent.len() as i64)
    }
    fn cottage_pay(&self, delta: i64, hiring: bool, embargo: bool) -> i64 {
        let income = self.cottage_income() + delta;
        // Small home orders supplement wages while the market is open.
        let income = income
            + i64::from(
                ((hiring && self.market.is_some())
                    || self.housing.as_ref().is_some_and(|m| m.active))
                    && !self.unlimited
                    && self.exports
                    && !embargo
                    && self.tax <= 15,
            );
        if hiring && self.market.is_some() && !self.unlimited && (!self.exports || embargo) {
            income / 3
        } else {
            income
        }
    }
    fn cottage_income(&self) -> i64 {
        7 - i64::from(self.tax.saturating_sub(15) / 5)
    }
    pub fn available(&self) -> i64 {
        if self.unlimited {
            LIMIT
        } else {
            self.cash
        }
    }
    pub fn condition(&self) -> &'static str {
        if self.unlimited {
            "Unlimited"
        } else if self.arrears >= 1500 {
            "Insolvent"
        } else if self.arrears > 0 {
            "Missed payments"
        } else if self.monthly_net() < 0 {
            "Deficit"
        } else {
            "Balanced"
        }
    }
    pub(super) fn clear(&mut self) {
        let paid = self.cash.min(self.arrears);
        self.arrears -= paid;
        self.cash -= paid;
        self.outside += paid;
    }
    fn reconciled(&self) -> bool {
        self.households
            .values()
            .chain(self.firms.values())
            .map(|a| i128::from(a.cash))
            .sum::<i128>()
            + self
                .councils
                .iter()
                .map(|v| i128::from(v.cash))
                .sum::<i128>()
            + i128::from(self.cash)
            + i128::from(self.outside)
            == i128::from(OPENING)
    }
}
impl City {
    pub fn municipal_leases(&self) -> usize {
        self.world.finance.leases.len()
    }
    pub fn visitors_blocked(&self) -> bool {
        self.world.trade.closed || self.world.society.embargo()
    }
    pub fn commissions_blocked(&self) -> bool {
        self.world.trade.closed
    }
    pub fn licensing_active(&self) -> bool {
        let w = &self.world;
        let f = &w.finance;
        !f.unlimited
            && (f.housing.as_ref().is_some_and(|m| m.active)
                || (f.market.is_some() && w.enterprises.hiring))
    }
    /// Last settled shops and workshops grouped by current license readiness.
    /// Never infer an individual payment from the combined levy.
    pub fn license_readiness(&self) -> [usize; 5] {
        let w = &self.world;
        let f = &w.finance;
        let enabled = self.licensing_active();
        let mut counts = [0; 5];
        for (&id, a) in &f.firms {
            let sector = match w.lots.get(&id).map(|l| l.kind) {
                Some(Commerce) => 0,
                Some(Industry) => 1,
                _ => continue,
            };
            let rate = f
                .councils
                .iter()
                .find(|v| v.contains(id))
                .map_or(f.sector_rates.unwrap_or([f.tax; 2])[sector], |v| v.tax);
            let group = if !enabled || rate == 0 || !w.enterprises.open(id) {
                4
            } else if a.trading_days < 7 {
                0
            } else if a.wages == 0 || a.profit() < 5 {
                1
            } else if a.cash <= 2 * a.wages + 60 {
                2
            } else {
                3
            };
            counts[group] += 1;
        }
        counts
    }
    pub fn finance_action(&mut self, action: Action) -> Result<&'static str, String> {
        use Action::*;
        let f = &self.world.finance;
        if let Allocation(a) = action {
            return self.budget_action(a);
        }
        match action {
            Borrow | Bond if self.world.banking.receivership(self.day()) => {
                return Err("Court supervision. See Banking for the credit reopening day.".into())
            }
            Borrow | Bond if f.debt >= CREDIT => {
                return Err("Credit limit reached. Repay 500 crowns.".into())
            }
            Repay if f.debt < 500 || f.cash < 500 => {
                return Err("Repayment requires 500 crowns and outstanding debt.".into())
            }
            Relief if f.cash < 250 && !f.unlimited => {
                return Err("Need 250 crowns for targeted aid.".into())
            }
            Relief if f.households.is_empty() => {
                return Err("Advance one day to enroll households.".into())
            }
            _ => {}
        }
        self.checkpoint();
        if matches!(action, Hiring | Markets) {
            for a in self.world.finance.firms.values_mut() {
                a.bid = 0;
            }
        }
        if action == Hiring {
            self.world.enterprises.hiring = !self.world.enterprises.hiring;
            self.rebuild();
            return Ok(if self.world.enterprises.hiring {
                "Firms can hire local crews."
            } else {
                "One post per workplace."
            });
        }
        let f = &mut self.world.finance;
        let msg = match action {
            Allocation(_) | Hiring => unreachable!(),
            Sector { industry, raise } => {
                let rate = &mut f.sector_rates.get_or_insert([f.tax; 2])[usize::from(industry)];
                *rate = if raise {
                    (*rate + 5).min(30)
                } else {
                    rate.saturating_sub(5)
                };
                "Sector levy applies from the next settlement."
            }
            Markets => {
                if f.market.take().is_some() {
                    "Standard export income restored."
                } else {
                    f.market = Some(Market::default());
                    "Regional markets on. Export orders are limited."
                }
            }
            TaxUp | TaxDown => {
                f.tax = if action == TaxUp {
                    (f.tax + 5).min(30)
                } else {
                    f.tax.saturating_sub(5)
                };
                if f.tax >= 25 {
                    "High levies cut cottage income and delay new businesses."
                } else if f.tax > 15 {
                    "High levies cut cottage income at settlement."
                } else {
                    "New rate applies at settlement."
                }
            }
            FundingUp | FundingDown => {
                f.funding = if action == FundingUp {
                    (f.funding + 25).min(125)
                } else {
                    (f.funding - 25).max(50)
                };
                "Service capacity and payroll adjusted."
            }
            Borrow | Bond => {
                let n = if action == Bond {
                    (CREDIT - f.debt).min(2000)
                } else {
                    500
                };
                if action == Bond {
                    f.bonds += n
                }
                f.debt += n;
                f.cash += n;
                f.outside -= n;
                f.clear();
                "Funds drawn. Overdue expenses settled first."
            }
            Repay => {
                if f.debt == f.bonds {
                    f.bonds -= 500
                }
                f.debt -= 500;
                f.cash -= 500;
                f.outside += 500;
                "Repaid 500 crowns. Loans first."
            }
            Relief => {
                let mut poor = f.households.values_mut().collect::<Vec<_>>();
                poor.sort_by_key(|a| a.cash);
                let n = poor.len().min(10);
                for (i, a) in poor.into_iter().take(n).enumerate() {
                    a.cash += (250 / n + usize::from(i < 250 % n)) as i64
                }
                if !f.unlimited {
                    f.cash -= 250
                } else {
                    f.outside -= 250
                }
                "250 crowns shared among the poorest homes."
            }
            FairPrice => {
                f.fixed = !f.fixed;
                if f.fixed {
                    "Next settlement pays two crowns per local supplier."
                } else {
                    "Local sellers will compete on price again."
                }
            }
            Trade => {
                f.exports = !f.exports;
                "Export permissions changed."
            }
            Unlimited => {
                f.unlimited = !f.unlimited;
                self.world.objectives.assisted = true;
                "Unlimited mode covers expenses and public works."
            }
        };
        self.census();
        self.service_staff();
        Ok(msg)
    }
    pub fn finance_budget(&self) -> u32 {
        let f = &self.world.finance;
        if !f.unlimited && (f.arrears > 0 || self.world.banking.receivership(self.day())) {
            50
        } else {
            f.funding
        }
    }
    pub fn finance_allows(&self, k: Use) -> bool {
        let f = &self.world.finance;
        if f.unlimited {
            return true;
        }
        match k {
            Industry | Commerce
                if f.sector_rates
                    .map_or(f.tax, |r| r[usize::from(k == Industry)])
                    >= 25 =>
            {
                self.world.ticks.is_multiple_of(12)
            }
            Clinic | School => f.arrears < 1500,
            _ => true,
        }
    }
    pub fn finance_charge(&mut self, cost: i64) -> bool {
        let f = &mut self.world.finance;
        if cost < 0 || cost > f.available() {
            return false;
        }
        if !f.unlimited {
            f.cash -= cost;
            f.outside += cost;
            f.construction += cost
        }
        true
    }
    pub fn finance_day(&mut self) {
        self.post_finance(&mut Projection::default());
    }
    pub(super) fn post_finance(&mut self, plan: &mut Projection) {
        let day = self.day();
        let f = &self.world.finance;
        if f.through >= day {
            return;
        }
        let days = (day - f.through) as i64;
        let guests = self.visitor_orders(day);
        let exchange = self.staffed_count(services::Kind::Exchange) > 0;
        let (institutions, bank) = self.institution_costs();
        let share = i64::from(self.village_shift());
        use services::Kind::{Bank, Guild, TownHall};
        let effect = |kind, style| u64::from(self.service_effect(kind, style));
        let [admin, maintenance, credit, investment, business, artisan] = [
            effect(TownHall, 1),
            effect(TownHall, 2),
            effect(Bank, 1),
            effect(Bank, 3),
            effect(Guild, 1),
            effect(Guild, 3),
        ];
        let extra = |base: i64, pct| specialties::distributed(base.max(0) as u64, pct, day) as i64;
        let budget = i64::from(self.finance_budget());
        let guards = plan.budget.is_none().then(|| {
            let mut guards = self.estate_workers();
            guards.extend(
                self.world
                    .services
                    .sites
                    .values()
                    .flat_map(|s| s.workers.iter().copied()),
            );
            guards
        });
        let w = &mut self.world;
        let f = &mut w.finance;
        // Store previous statements only. A late banking adjustment
        // remains part of the current statement until tomorrow.
        if f.through > 0 {
            if f.recent.len() == 29 {
                f.recent.pop_front();
            }
            f.recent.push_back(f.net);
            if f.receipts.len() == 29 {
                f.receipts.pop_front();
            }
            f.receipts.push_back(f.revenue);
        }
        f.through = day;
        f.bank = bank;
        let mut payroll = 0;
        f.last_fixed = f.fixed;
        if let Some(previous) = plan.budget.replace(budget) {
            for a in f.households.values_mut().chain(f.firms.values_mut()) {
                a.value += budget - previous;
                a.domestic = 0;
                a.comforts = [0; 2];
                a.overhead = 0;
                a.sales = 0;
                a.guest_count = 0;
                a.receipts = 0;
                a.wages = 0;
            }
        } else {
            let guards = guards.unwrap();
            let mut roads = 0;
            let mut keep = 1200 * w.castle.estates.len() as i64;
            let staffed = w
                .economy
                .residents
                .values()
                .filter_map(|r| r.job)
                .collect::<std::collections::BTreeSet<_>>();

            let mut earners = BTreeMap::<Id, u8>::new();
            let varied = f.market.is_some() && w.enterprises.hiring && !f.unlimited;
            if varied {
                for (&rid, r) in &w.economy.residents {
                    if r.job.is_some() || guards.contains(&rid) {
                        *earners.entry(r.home).or_default() += 1;
                    }
                }
            }
            let mut homes = BTreeMap::new();
            let mut firms = BTreeMap::new();
            for (&id, l) in &w.lots {
                if !l.built() {
                    continue;
                }
                if l.kind.road() {
                    roads += if l.kind == Stone { 2 } else { 1 };
                    continue;
                }
                let Some(plot) = w.plots.get(&id) else {
                    continue;
                };
                let plots = i64::from(plot.width) * i64::from(plot.depth);
                let connected = self.network[plot.front as usize] != SIZE;
                let value = plots * 85 + if connected { 125 } else { 0 } + budget;
                if matches!(l.kind, School | Clinic) {
                    keep += 5 * i64::from(w.budgets.civic(l.kind));
                    continue;
                }
                let household = l.kind == Homes;
                let old = if household {
                    f.households.remove(&id)
                } else {
                    f.firms.remove(&id)
                };
                let trading_days = old.as_ref().map_or(0, |a| a.trading_days);
                let levy_fraction = old.as_ref().map_or(0, |a| a.levy_fraction);
                let bid = old.as_ref().map_or(0, |a| a.bid);
                let mut emergency_due = old.as_ref().map_or(0, |a| a.emergency_due);
                let delivered = old.as_ref().map_or(0, |a| a.carts);
                let prior = old.as_ref().map_or(0, |a| a.quote);
                let fraction = old.as_ref().map_or(0, |a| a.fraction);
                let cash = if let Some((n, bills)) =
                    household.then(|| w.society.take_purse(id)).flatten()
                {
                    emergency_due = bills;
                    f.outside += old.as_ref().map_or(0, |a| a.cash) - n;
                    n
                } else {
                    old.map_or_else(
                        || {
                            // Arriving capital pays the private builder. Only retained cash enters the city.
                            let retained = if household {
                                Account::arriving_cash(
                                    plots,
                                    varied.then(|| earners.get(&id).copied().unwrap_or_default()),
                                )
                            } else {
                                // The syndicate sends the net proceeds. A leveraged bid
                                // includes 100 borrowed crowns, never a second cash grant.
                                w.capital.settle(id, day, &mut w.banking, w.cycles.frozen())
                                    - plots * 4
                            };
                            f.outside -= retained;
                            retained
                        },
                        |a| a.cash,
                    )
                };
                let acct = Account {
                    trading_days,
                    emergency_due,
                    bid,
                    sales: delivered,
                    cash,
                    value,
                    fraction,
                    levy_fraction,
                    ..Default::default()
                };
                if household {
                    homes.insert(id, acct);
                    plan.districts.push(self.network[plot.front as usize]);
                } else {
                    firms.insert(id, acct);
                }
                if connected
                    && w.society.open(id)
                    && w.enterprises.open(id)
                    && matches!(l.kind, Farms | Commerce)
                {
                    plan.shops.push(id);
                    if staffed.contains(&id) {
                        if l.kind == Commerce && w.enterprises.maintenance(id) > 0 {
                            plan.auction
                                .counters
                                .insert(id, w.enterprises.maintenance(id));
                        }
                        if w.enterprises.expanded(id) {
                            plan.auction.expanded.insert(id);
                        }
                        plan.auction
                            .register(self.network[plot.front as usize], l.kind, id, prior);
                    }
                }
            }
            for gone in f.households.values().chain(f.firms.values()) {
                f.outside += gone.cash
            }
            f.households = homes;
            f.firms = firms;
            let mut primary = std::collections::BTreeSet::new();
            let mut shifts = std::collections::BTreeSet::new();
            for s in w
                .services
                .sites
                .values()
                .filter(|s| s.staff > 0 && s.kind.local_shift())
            {
                if primary.insert(s.kind) {
                    shifts.extend(s.workers.iter().copied());
                }
            }
            let mut primary_care = std::collections::BTreeSet::new();
            for (&rid, r) in &w.economy.residents {
                if (r.job.is_none() && guards.contains(&rid) && shifts.contains(&rid))
                    || r.job.is_some_and(|j| {
                        w.lots[&j].kind.special() && primary_care.insert(w.lots[&j].kind == School)
                    })
                {
                    plan.village_posts.insert(plan.jobs.len());
                }
                if w.enterprises.hiring && f.market.is_some() && !f.unlimited {
                    *plan.mouths.entry(r.home).or_default() += 1;
                }
                if let Some(j) = r.job {
                    if w.enterprises.hiring && w.lots[&j].kind == Commerce {
                        *plan.auction.staff.entry(j).or_default() += 1;
                    }
                    plan.workers.push(rid);
                    plan.jobs
                        .push((j, r.home, w.careers.premium(rid, w.lots[&j].kind)))
                } else if guards.contains(&rid) {
                    plan.workers.push(rid);
                    plan.jobs.push((SIZE, r.home, 0))
                }
            }
            plan.roads = (roads + 7) / 8;
            plan.upkeep = keep + 100 * plan.roads;
        }
        let stock: i64 = plan
            .shops
            .iter()
            .filter_map(|id| w.economy.stock.get(id))
            .map(|&n| i64::from(n))
            .sum();
        let desired = if stock < f.households.len() as i64 {
            7
        } else if stock > 4 * f.households.len() as i64 {
            2
        } else {
            4
        };
        let surcharge = f
            .market
            .as_ref()
            .and_then(|m| m.cycle.as_ref())
            .map_or(0, |c| i64::from((100 - c.crop()) / 50));
        f.price += ((desired + surcharge).min(7) - f.price).signum();
        // A deterministic auction produces the same assignments until a
        // quote changes. Granaries can still change stock every day.
        if plan.auction.publish(f, &w.economy.stock) || plan.baskets.len() != f.households.len() {
            plan.baskets.clear();
            for firm in f.firms.values_mut() {
                firm.orders = 0;
            }
            for &district in &plan.districts {
                plan.baskets
                    .push(plan.auction.choose(district, &mut f.firms));
            }
        }
        for (id, sale) in guests.sales {
            if let Some(firm) = f.firms.get_mut(&id) {
                firm.guest_count = sale / if venues::kind(id) == "Inn" { 8 } else { 4 };
                firm.sales += sale;
                firm.cash += sale;
                f.outside -= sale;
            }
        }
        let awards = f.market.as_mut().map(|market| {
            market.clear(
                &plan.jobs,
                &f.firms,
                &w.lots,
                f.households.len(),
                day,
                f.exports && !w.society.embargo(),
            )
        });
        let mut wages = 0;
        let mut posted = std::collections::BTreeSet::new();
        // The simple exchange sells one contract per business. Hiring a
        // crew increases output within a contract, not the number of rival bids.
        let demand = (f.households.len() as i64).max(1);
        let mut bids = [0_i64; 3];
        if awards.is_none() {
            let mut seen = std::collections::BTreeSet::new();
            for &(j, _, _) in &plan.jobs {
                if f.firms.contains_key(&j) && seen.insert(j) {
                    bids[w.lots[&j].kind.service().unwrap()] += 1;
                }
            }
        }
        f.payslips.clear();
        for (index, &(j, h, skill)) in plan.jobs.iter().enumerate() {
            let Some(home) = f.households.get_mut(&h) else {
                continue;
            };
            let paid = if let Some(firm) = f.firms.get_mut(&j) {
                let rate_of_pay = firm.bid + w.enterprises.base_wage(j, w.lots[&j].kind);
                let extra_worker = w.enterprises.hiring && !posted.insert(j);
                let sale = if let Some(prices) = &awards {
                    prices[index] * days
                } else if f.exports && !w.society.embargo() {
                    // Pay the site's export premium only once. Additional workers
                    // sell their own output and retain a smaller margin.
                    let base = if extra_worker {
                        rate_of_pay + 1 + skill * 2
                    } else {
                        13 + 2 * skill
                            + w.enterprises.industry_bonus(j)
                            + i64::from(w.cultures.benefit(0))
                    };
                    let rate = if w.lots[&j].kind == Industry {
                        artisan
                    } else {
                        business
                    };
                    let value = base + extra(base, rate) + extra((base - 11).max(0), investment);
                    let i = w.lots[&j].kind.service().unwrap();
                    value * days * demand / bids[i].max(demand)
                } else {
                    0
                };
                firm.cash += sale;
                firm.sales += sale;
                f.outside -= sale;
                let wage = firm.cash.min(
                    (rate_of_pay
                        + if sale > 0 || w.enterprises.hiring {
                            skill
                        } else {
                            0
                        })
                        * days,
                );
                firm.cash -= wage;
                firm.wages += wage;
                wage
            } else {
                let hours = if plan.village_posts.contains(&index) {
                    share
                } else {
                    100
                };
                let wage = ((12 + skill) * budget / 100 * hours / 100).max(1) * days;
                payroll += wage;
                wage
            };
            home.cash += paid;
            home.wages += paid;
            wages += paid;
            f.payslips.insert(
                plan.workers[index],
                (if f.firms.contains_key(&j) { j } else { SIZE }, h, paid),
            );
        }
        let mut taxes = 0;
        for v in &mut f.councils {
            v.revenue = 0;
        }
        f.hardship = 0;
        let work = f.cottage_pay(
            w.cycles.cottage_delta(),
            w.enterprises.hiring,
            w.society.embargo(),
        ) * days;
        for ((&id, home), &(suppliers, prices)) in f.households.iter_mut().zip(&plan.baskets) {
            // Cottage work earns the household a basic income from outside the settlement.
            f.outside -= work;
            home.cash += work;
            home.suppliers = suppliers;
            let total = prices[0] + prices[1];
            // The household shares staples. Extra portions follow the same
            // supplier prices and split as the original basket.
            let extra = (plan.mouths.get(&id).copied().unwrap_or(1) - 1).max(0);
            let invoice = (total + total * extra / 4) * days + home.fraction;
            home.fraction = invoice % 100;
            let bill = invoice / 100;
            let spent = home.cash.min(bill);
            home.cash -= spent;
            home.sales = spent;
            if spent < bill {
                f.hardship += 1
            }
            let mut rest = spent;
            let grower = (spent * prices[0]
                + if (day ^ u64::from(id)).is_multiple_of(2) {
                    total - 1
                } else {
                    0
                })
                / total;
            for (seller, amount) in suppliers.into_iter().zip([grower, spent - grower]) {
                if let Some(key) = seller {
                    let firm = f.firms.get_mut(&key).unwrap();
                    firm.receipts += amount;
                    firm.cash += amount;
                    firm.sales += amount;
                    rest -= amount
                }
            }
            f.outside += rest;
            // Carry sub-crown assessments forward. Tiny firms and homes
            // should pay the same effective rate as large ones over time.
            let base = home.wages + work + home.value * days / 50;
            let levy = if w.politics.rebellion() {
                0
            } else {
                home.assess(
                    base,
                    f.councils
                        .iter()
                        .find(|v| v.contains(id))
                        .map_or(f.tax, |v| v.tax),
                )
            };
            home.levy = home.cash.min(levy);
            home.cash -= home.levy;
            taxes += home.levy;
            if let Some(v) = f.councils.iter_mut().find(|v| v.contains(id)) {
                taxes -= v.collect(home.levy);
            }
            if home.levy < levy && spent == bill {
                f.hardship += 1
            }
        }
        // Rent is subordinate to food and tax. Post transfers before banking
        // clears the treasury, including every settlement in Ledger.
        let mut statement = Statement {
            homes: taxes / days,
            ..Default::default()
        };
        let rent = f.collect_rent(&w.plots, &self.network, days);
        statement.rent = rent / days;
        taxes += rent;
        for home in f.households.values_mut() {
            f.outside += home.repay_emergency(days);
        }
        if w.enterprises.hiring && f.market.is_some() && !f.unlimited {
            f.local_services(
                plan,
                &w.lots,
                &w.plots,
                &self.network,
                day,
                !w.society.embargo() && !w.trade.closed,
            );
        }
        for (&id, firm) in &mut f.firms {
            let before = taxes;
            let local = f.councils.iter_mut().find(|v| v.contains(id));
            let sector = match (f.sector_rates, w.lots.get(&id).map(|l| l.kind)) {
                (Some(r), Some(Commerce)) => r[0],
                (Some(r), Some(Industry)) => r[1],
                _ => f.tax,
            };
            let rate = local.as_ref().map_or(sector, |v| v.tax);
            let idle_site =
                firm.wages == 0 && firm.sales == 0 && w.capital.projects.contains_key(&id);
            if (idle_site
                || w.enterprises.maintenance(id) > 0
                || (f.market.is_some() && w.enterprises.hiring))
                && !f.unlimited
                && w.enterprises.open(id)
                && matches!(w.lots[&id].kind, Farms | Commerce | Industry)
            {
                let plot = &w.plots[&id];
                if idle_site || (f.market.is_some() && w.enterprises.hiring) {
                    firm.pay_overhead(i64::from(plot.depth) * i64::from(plot.width), days);
                }
                let maintenance = (days * w.enterprises.maintenance(id)).min(firm.cash);
                firm.cash -= maintenance;
                firm.overhead += maintenance;
                f.outside += firm.overhead;
            }
            let levy = firm.assess((firm.net_sales() - firm.wages).max(0), rate);
            firm.levy = levy.min(firm.cash);
            firm.cash -= firm.levy;
            // Compete for tomorrow's crews with a share of realized margin.
            // Keep two payrolls in reserve before promising a premium.
            firm.bid = if f.market.is_some()
                && w.enterprises.hiring
                && firm.wages > 0
                && firm.cash >= 2 * firm.wages
            {
                let profit = firm.profit();
                (profit * 4 / firm.wages).clamp(0, 3)
            } else {
                0
            };
            taxes += firm.levy;
            if let Some(v) = local {
                taxes -= v.collect(firm.levy);
            }
            let sector = match w.lots[&id].kind {
                Farms => 0,
                Commerce => 1,
                _ => 2,
            };
            statement.firms[sector] += taxes - before;
            // Licensed developed premises contribute only from realized margins after tax.
            // Protect food, new entrants and two payrolls. A license is part of the levy for dividends.
            if sector != 0
                && (f.housing.as_ref().is_some_and(|m| m.active)
                    || (f.market.is_some() && w.enterprises.hiring))
                && !f.unlimited
                && rate > 0
                && w.enterprises.open(id)
                && firm.wages > 0
            {
                let fee = firm.license(days);
                firm.levy += fee;
                firm.cash -= fee;
                taxes += fee;
                statement.licenses += fee;
            }
            if firm.wages > 0 && firm.sales > 0 {
                firm.trading_days = firm.trading_days.saturating_add(1).min(7);
            }
        }
        let customs = w.trade.accounts().treasury as i64;
        let duty = customs - f.customs;
        f.customs = customs;
        f.interest = (f.debt - f.bonds) / 500 * if bank { 1 } else { 2 } + f.bonds / 500;
        f.interest -= extra(f.interest, credit);
        let administration = w.budgets.administration(f.households.len());
        let upkeep = w
            .budgets
            .upkeep((plan.upkeep - 100 * plan.roads) * budget / 10000)
            + plan.roads * budget / 100;
        let institutions = w.budgets.upkeep(institutions);
        let adjustment = w.budgets.roads(plan.roads, budget);
        let bills = (upkeep - extra(upkeep, maintenance)
            + adjustment
            + institutions
            + f.interest
            + administration
            - extra(administration, admin))
            * days;
        f.wages = wages / days;
        // Market imports were paid at dispatch. Include them once in the daily statement.
        let imports = std::mem::take(&mut w.economy.relief.unposted);
        statement.firms = statement.firms.map(|v| v / days);
        statement.licenses /= days;
        statement.duties = duty / days;
        statement.payroll = payroll / days;
        statement.maintenance = upkeep - extra(upkeep, maintenance) + adjustment;
        statement.institutions = institutions;
        statement.administration = administration - extra(administration, admin);
        statement.imports = imports / days;
        let gate = std::mem::take(&mut f.pending_gate);
        let commissions = if exchange && !w.trade.closed {
            f.market
                .as_ref()
                .map_or(0, |m| i64::from(m.sold.iter().sum::<u32>()) / 5)
                * days
        } else {
            0
        };
        let foreign = guests.sponsors + guests.fees + commissions;
        statement.events = (gate + guests.sponsors) / days;
        statement.tourism = guests.fees / days;
        statement.exchange = commissions / days;
        f.breakdown = statement;
        f.spending = (bills + payroll + imports) / days;
        f.revenue = (taxes + duty + foreign + gate) / days;
        f.net = f.revenue - f.spending;
        f.cash += taxes + duty + foreign;
        f.outside -= duty + payroll + foreign;
        f.arrears += bills + payroll;
        w.banking.post(f, day, days, &w.enterprises);
        if f.unlimited && f.cash < f.arrears {
            f.outside -= f.arrears - f.cash;
            f.cash = f.arrears
        }
        f.clear();
        debug_assert!(f.reconciled());
    }

    pub fn finance_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let trend = f.monthly_net();
        let outlook = if trend < 0 {
            format!("{} days of reserves", 30 * f.cash / (-trend))
        } else {
            "Reserves stable".into()
        };
        let mut lines = vec![
            format!("{}   /   {} crowns", f.condition(), f.cash),
            if self.world.settlement_source.is_some() && f.through == 0 {
                "First day / books still open".into()
            } else {
                format!("Day {}  Net {:+} per day", f.through, f.net)
            },
            format!("Income {}   Expenses {}", f.revenue, f.spending),
            format!("Levy {}%   Services {}%", f.tax, self.finance_budget()),
            format!("Works {}   Duties {}", f.construction, f.customs),
            format!("Loans {}   Bonds {}", f.debt - f.bonds, f.bonds),
            format!(
                "Credit {}   Interest {}",
                if self.world.banking.receivership(self.day()) {
                    0
                } else {
                    CREDIT - f.debt
                },
                f.interest
            ),
            format!("Unpaid {}   {}", f.arrears, outlook),
            format!("City wages {}   Base basket {}", f.wages, f.price),
            format!(
                "Exports {}   Bank {}",
                if self.world.society.embargo() {
                    "disputed"
                } else if f.exports {
                    "open"
                } else {
                    "held"
                },
                if f.bank { "local" } else { "outside" }
            ),
            format!("Homes {}   At risk {}", f.households.len(), f.hardship),
            if self.world.settlement_source.is_some() && f.through == 0 {
                format!("Businesses {}   Awaiting close", f.firms.len())
            } else {
                format!("Businesses {}   Settled day {}", f.firms.len(), f.through)
            },
        ];
        if let Some(id) = selected.filter(|&i| i < SIZE).map(|i| self.root(i)) {
            let home = f.households.get(&id);
            if let Some(a) = home.or_else(|| f.firms.get(&id)) {
                if self.world.settlement_source.is_some() && home.is_none() {
                    let stock: u64 = self
                        .world
                        .economy
                        .production
                        .available_lots()
                        .filter(|l| l.place == id)
                        .map(|l| u64::from(l.units))
                        .sum();
                    lines.push(format!(
                        "Now   Stock {stock}   Debt {}   Cash {}",
                        self.world.banking.firm_debt(id),
                        a.cash
                    ));
                    if f.through > 0 {
                        lines.push(format!(
                            "D{}   Sales {} less costs {}   Margin {:+}",
                            f.through,
                            a.sales,
                            a.overhead + a.wages + a.levy,
                            a.trading_margin()
                        ));
                    }
                }
                lines.extend([
                    format!(
                        "{} {}  Value {}",
                        if home.is_some() { "Home" } else { "Firm" },
                        id,
                        a.value
                    ),
                    format!("Cash {}   Tax {}", a.cash, a.levy),
                    format!(
                        "Wages {}   {} {}",
                        a.wages,
                        if home.is_some() { "Spent" } else { "Sales" },
                        a.sales
                    ),
                ]);
            }
        }
        if lines.len() == 12 {
            lines.push("Inspect a home or business after day 1.".into())
        }
        lines.push(format!("{}d trend / 30 days  {trend:+}", f.through.min(30)));
        lines.push(format!(
            "Cottage work  {} crowns per home",
            f.cottage_pay(
                self.world.cycles.cottage_delta(),
                self.world.enterprises.hiring,
                self.world.society.embargo()
            )
        ));
        lines.push("Above 15% slows cottage trade.".into());
        lines
    }
    pub fn wage_receipt(&self, id: u64) -> Option<String> {
        let f = &self.world.finance;
        let &(site, _, paid) = f.payslips.get(&id)?;
        let payer = if site == SIZE {
            "City".to_string()
        } else {
            format!("Firm #{site}")
        };
        Some(format!(
            "Day {} / {payer} paid {paid} to household",
            f.through
        ))
    }
    pub fn valid_finance(&self) -> bool {
        let f = &self.world.finance;
        (0..=LIMIT).contains(&f.pending_gate)
            && f.breakdown.valid()
            && f.market.as_ref().is_none_or(Market::valid)
            && f.councils.iter().all(|v| v.valid())
            && self.valid_leases()
            && self.valid_residential()
            && f.payslips.iter().all(|(&id, &(site, home, paid))| {
                id > 0 && site <= SIZE && home < SIZE && (0..=LIMIT).contains(&paid)
            })
            && f.through <= self.day()
            && f.through == self.world.archive.through
            && f.recent.len() == f.through.saturating_sub(1).min(29) as usize
            && f.recent.iter().all(|v| (-LIMIT..=LIMIT).contains(v))
            && matches!(f.funding, 50 | 75 | 100 | 125)
            && f.receipts.len() <= f.recent.len()
            && f.receipts.iter().all(|v| (0..=LIMIT).contains(v))
            && f.sector_rates
                .is_none_or(|r| r.iter().all(|v| *v <= 30 && v.is_multiple_of(5)))
            && f.tax <= 30
            && f.tax.is_multiple_of(5)
            && (2..=7).contains(&f.price)
            && (0..=CREDIT).contains(&f.debt)
            && (0..=f.debt).contains(&f.bonds)
            && f.bonds % 500 == 0
            && f.debt % 500 == 0
            && [
                f.cash,
                f.arrears,
                f.construction,
                f.interest,
                f.revenue,
                f.spending,
                f.wages,
                f.customs,
            ]
            .iter()
            .all(|n| (0..=LIMIT).contains(n))
            && f.net == f.revenue - f.spending
            && f.customs as i128 <= self.world.trade.accounts().treasury
            && f.households.iter().chain(f.firms.iter()).all(|(&i, a)| {
                i < SIZE
                    && a.trading_days <= 7
                    && (0..100).contains(&a.levy_fraction)
                    && (0..=3).contains(&a.bid)
                    && (a.bid == 0 || (f.market.is_some() && self.world.enterprises.hiring))
                    && [
                        a.cash, a.levy, a.sales, a.wages, a.value, a.carts, a.overhead,
                    ]
                    .iter()
                    .all(|n| (0..=LIMIT).contains(n))
            })
            && f.households.values().all(|h| {
                let [a, b] = h.comforts;
                (0..=60).contains(&h.emergency_due)
                    && h.overhead == 0
                    && h.domestic <= a.max(b)
                    && (a == 0 || b == 0)
                    && a.max(b) <= 64
                    && i64::from(a.max(b)) <= h.sales
            })
            && f.firms
                .values()
                .all(|a| a.emergency_due == 0 && a.domestic == 0 && a.comforts == [0; 2])
            && f.valid_competition()
            && f.reconciled()
    }
}
pub fn finance_check() -> Result<serde_json::Value, String> {
    let mut c = layered_town(46, [36, 12, 16, 30, 24])?;
    c.project(1, None);
    let f = &c.world.finance;
    if f.households.is_empty() || f.firms.is_empty() || !f.reconciled() {
        return Err("Missing finance accounts".into());
    }
    c.finance_action(Action::Borrow)?;
    c.finance_action(Action::Bond)?;
    c.finance_action(Action::Repay)?;
    c.finance_action(Action::Relief)?;
    c.finance_action(Action::TaxDown)?;
    c.finance_action(Action::FundingDown)?;
    c.finance_action(Action::Trade)?;
    c.finance_action(Action::Sector {
        industry: true,
        raise: true,
    })?;
    c.finance_action(Action::Allocation(budgets::Action::Care))?;
    if c.world.finance.sector_rates != Some([5, 10]) || c.allocations()[1] != 50 {
        return Err("Independent policy controls failed".into());
    }
    c.project(3, None);
    let save = c.encode()?;
    let mut replay = c.clone();
    replay.restore(&save)?;
    for city in [&mut c, &mut replay] {
        city.project(35, None);
    }
    if replay.world != c.world || !c.valid_finance() {
        return Err("Financial replay diverged".into());
    }
    let f = &c.world.finance;
    Ok(
        serde_json::json!({"balanced":true,"tax":f.tax,"debt":f.debt,"households":f.households.len(),"firms":f.firms.len(),"rate":f.interest,"wages":f.wages}),
    )
}
#[test]
fn wage_receipts_balance_once_after_restore() -> Result<(), String> {
    let mut c = layered_town(46, [36, 12, 16, 30, 24])?;
    c.project(2, None);
    let f = &c.world.finance;
    assert!(!f.payslips.is_empty());
    assert_eq!(f.payslips.values().map(|x| x.2).sum::<i64>(), f.wages);
    let id = *f.payslips.keys().next().unwrap();
    let slip = c.wage_receipt(id).unwrap();
    let bytes = c.encode()?;
    c.restore(&bytes)?;
    c.finance_day();
    assert_eq!(c.wage_receipt(id), Some(slip));
    assert_eq!(bytes, c.encode()?);
    Ok(())
}
#[test]
fn reconciliation_and_replay() {
    finance_check().unwrap();
}
#[test]
fn recover_with_credit() {
    let mut c = City::new(46, [12; 5]);
    c.edit(100, 108, Road);
    assert!(c.finance_charge(c.world.finance.cash));
    assert!(!c.finance_charge(1));
    c.project(3, None);
    assert!(c.world.finance.arrears > 0);
    c.finance_action(Action::Borrow).unwrap();
    assert_eq!(c.world.finance.arrears, 0);
    assert!(c.valid_finance());
}

#[test]
fn late_bonds_never_reprice_previous_days() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.project(148, None);
    assert_eq!(c.world.finance.through, 149);
    c.finance_action(Action::Bond).unwrap();
    let before = c.world.finance.cash;
    c.project(1, None);
    let f = &c.world.finance;
    assert_eq!(before - f.cash, f.interest);
    assert_eq!(f.interest, 4);
    assert_eq!(f.monthly_net(), -4);
    assert!(c.valid_finance());
}
#[test]
fn licenses_protect_startups_and_payroll() {
    let mut firm = Account {
        cash: 200,
        value: 1100,
        sales: 30,
        wages: 12,
        levy: 3,
        ..Default::default()
    };
    assert_eq!(firm.license(1), 0);
    firm.trading_days = 7;
    assert_eq!(firm.license(1), 2);
    firm.cash = 84;
    assert_eq!(firm.license(1), 0);
    firm.cash = 200;
    firm.sales = 14;
    assert_eq!(firm.license(1), 0);
}
#[test]
fn small_profits_pay_fractional_tax_over_time() {
    let mut acct = Account::default();
    assert_eq!((0..30).map(|_| acct.assess(2, 10)).sum::<i64>(), 6);
    assert_eq!(acct.levy_fraction, 0);
}
#[test]
fn village_first_fortnight() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    while c.day() < 15 {
        c.step();
        assert_eq!(c.world.economy.relief.missed, 0);
    }
    let f = &c.world.finance;
    assert!(!f.unlimited && f.cash > OPENING && f.hardship == 0 && f.arrears == 0);
    assert!(c.world.economy.conserved() && c.valid_finance());
    assert!(c.world.legacy.honors().any(|(_, name)| name == "Borough"));
    c.restore(&c.encode().unwrap()).unwrap();
}

#[test]
fn phase386_close_and_reload() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.start_frontier().unwrap();
    assert!(c.finance_lines(None)[1].contains("still open"));
    for _ in 0..721 {
        c.step();
    }
    let before = c.finance_lines(None);
    assert!(c.world.finance.booked_day() > 0);
    assert!(!before[1].contains("still open"));
    let data = c.encode().unwrap();
    c.restore(&data).unwrap();
    assert_eq!(before, c.finance_lines(None));
    let a = Account {
        sales: 50,
        overhead: 7,
        wages: 13,
        levy: 4,
        ..Default::default()
    };
    assert_eq!(a.trading_margin(), 26);
}
