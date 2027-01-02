//! Demand is a planning estimate. Investors can bid beyond it.
use super::*;

fn draw(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capital {
    pub(super) projects: BTreeMap<Id, Project>,
    day: u64,
    committed: [u32; 3],
    #[serde(default)]
    subscribed: [u32; 3],
    #[serde(default)]
    exports: [Option<(Id, u64)>; 3],
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Project {
    investor: usize,
    cost: i64,
    #[serde(default)]
    pub(super) initial_area: Option<u8>,
    equity: i64,
    loan: bool,
    settled: bool,
    #[serde(default)]
    regional: bool,
}
impl Capital {
    pub(super) fn settle(
        &mut self,
        id: Id,
        day: u64,
        bank: &mut banking::Banking,
        frozen: bool,
    ) -> i64 {
        let Some(p) = self.projects.get_mut(&id) else {
            return 300;
        };
        if p.loan && !p.settled && !frozen && bank.can_borrow(id) {
            bank.startup_note(id, day);
        } else {
            p.loan = false;
        }
        p.settled = true;
        p.equity + 100 * i64::from(p.loan)
    }
}
const BUDGET: [u32; 3] = [1200, 1800, 2400];
impl City {
    pub(super) fn record_export(&mut self, i: usize, market: Id) {
        self.world.capital.exports[i] = Some((market, self.day()));
    }
    pub(super) fn regional_bid(&self, id: Id, i: usize) -> bool {
        let Some((shop, day)) = self.world.capital.exports[i] else {
            return false;
        };
        !self.world.trade.closed
            && self.world.finance.exports
            && !self.world.society.embargo()
            && self.day().saturating_sub(day) < 7
            && self
                .world
                .lots
                .get(&shop)
                .is_some_and(|l| l.built() && l.kind == Commerce)
            && self
                .freight_district(shop)
                .is_some_and(|net| self.freight_district(id) == Some(net))
    }
    pub(super) fn export_interest(&self, i: usize) -> bool {
        self.world.capital.exports[i].is_some_and(|(shop, _)| self.regional_bid(shop, i))
    }
    pub(super) fn valid_capital(&self) -> bool {
        let c = &self.world.capital;
        c.exports
            .iter()
            .flatten()
            .all(|&(id, day)| id < SIZE && day > 0 && day <= self.day())
            && c.day <= self.day()
            && (0..3).all(|i| c.committed[i] <= BUDGET[i] && c.subscribed[i] <= BUDGET[i])
            && c.projects.iter().all(|(id, p)| {
                p.investor < 3
                    && matches!(p.equity, 200 | 300)
                    && (!p.loan || p.equity == 200)
                    && self.world.lots.get(id).is_some_and(|l| {
                        matches!(l.kind, Farms | Industry | Commerce) && l.progress > 0
                    })
                    && self.world.plots.get(id).is_some_and(|s| {
                        let area = p.initial_area.unwrap_or(s.width * s.depth);
                        area > 0 && area <= s.width * s.depth && p.cost == 4 * i64::from(area)
                    })
            })
    }
    fn investor(&self, id: Id) -> usize {
        (draw(self.investment_seed(id) ^ self.day()) % 3) as usize
    }
    pub(super) fn underwrite(&mut self, id: Id, k: Use, net: Id, p: Plot) -> bool {
        let d = &self.districts[&net];
        let i = k.service().unwrap();
        let speculative = if self.extraction(id) {
            d.extractors >= d.people.div_ceil(self.effective_capacity(2).max(1))
        } else {
            d.needs[i] == 0
        };
        let investor = if self.world.settlement_source.is_some() {
            let Ok(owner) = self.business_case(id, k, d, p) else {
                return false;
            };
            owner
        } else {
            self.investor(id)
        };
        let loan = speculative
            && investor == 2
            && !self.world.cycles.frozen()
            && self.world.banking.can_borrow(id);
        let equity = if loan { 200 } else { 300 };
        let day = self.day();
        let regional = speculative && self.regional_bid(id, i);
        let capital = &mut self.world.capital;
        if capital.day != day {
            capital.day = day;
            capital.committed = [0; 3];
        }
        // Ordinary demand attracts individual incoming operators. Speculative
        // projects compete for each syndicate's daily subscriptions.
        if self.world.settlement_source.is_some() {
            if !capital.subscribe(investor, equity) {
                return false;
            }
        } else if speculative && !regional {
            if capital.committed[investor] + equity > BUDGET[investor] {
                return false;
            }
            capital.committed[investor] += equity;
        }
        if regional {
            // One introduction to an outside backer per completed export.
            // Use the regular startup settlement, with no additional grant.
            capital.exports[i] = None;
        }
        capital.projects.insert(
            id,
            Project {
                investor,
                initial_area: None,
                cost: 4 * i64::from(p.width) * i64::from(p.depth),
                equity: i64::from(equity),
                loan,
                settled: false,
                regional,
            },
        );
        true
    }

    fn investment_seed(&self, id: Id) -> u64 {
        draw((u64::from(self.world.seed) << 16) | u64::from(id))
    }
    fn market_signal(&self, i: usize, d: &District) -> i64 {
        let local = d.returns[i] / i64::from(d.open[i].max(1));
        let f = &self.world.finance;
        let orders = f.market.as_ref().map_or(0, |m| {
            let unsold = m.supply[i].saturating_sub(m.sold[i]);
            m.price[i] - 14 - i64::from(unsold.min(12))
        });
        (local + orders).clamp(-24, 24)
    }
    fn interest(&self, id: Id, i: usize, d: &District) -> i64 {
        let supply = d.open[i] + d.pending[i];
        let excess = supply
            .saturating_mul(self.effective_capacity(i))
            .saturating_sub(d.people);
        let risk = [0, 10, 20][self.investor(id)];
        let food = if i < 2 && d.food_gap { 52 } else { 0 };
        let labour = if d.people == 0 {
            -12
        } else if d.staffed[i] < d.open[i] {
            -9
        } else {
            5
        };
        let regional = if self.regional_bid(id, i) {
            let weight = self
                .world
                .finance
                .market
                .as_ref()
                .map_or(2, |m| m.focus.orders([2, 2, 2])[i]);
            12 * i64::from(weight)
        } else {
            0
        };
        let outlook = self.world.cycles.confidence();
        (12 + risk + food + labour + regional + self.market_signal(i, d) + outlook
            - i64::from(excess.min(80)) / 3
            - i64::from(self.world.finance.tax) / 2)
            .clamp(2, 95)
    }

    pub fn investment_badge(&self, id: Id) -> Option<String> {
        let l = self.world.lots.get(&id)?;
        let i = l.kind.service().filter(|&i| i < 3)?;
        if l.built() {
            if !self.world.enterprises.open(id) {
                return Some("Shut".into());
            }
            if self.business_stage(id).1 {
                return Some("Grow".into());
            }
            return self
                .world
                .finance
                .firms
                .get(&id)
                .map(|a| format!("{:+}", a.profit()));
        }
        if l.progress > 0 {
            return Some("Build".into());
        }
        let d = self.districts.get(&self.district(id)?)?;
        let plot = self.placement(id, l.kind)?;
        if self.world.settlement_source.is_some() {
            return Some(
                self.business_case(id, l.kind, d, plot)
                    .map_or_else(str::to_owned, |_| "Funded bid".into()),
            );
        }
        let needed = if self.extraction(id) {
            d.extractors < d.people.div_ceil(self.effective_capacity(2).max(1))
        } else {
            d.needs[i] > 0
        };
        if needed {
            Some("Need".into())
        } else {
            Some(format!("{}%", self.interest(id, i, d)))
        }
    }
    pub fn investment_report(&self, id: Id) -> Vec<String> {
        let Some(l) = self.world.lots.get(&id) else {
            return vec![];
        };
        let Some(i) = l.kind.service().filter(|&i| i < 3) else {
            return vec![];
        };
        let Some(d) = self.district(id).and_then(|net| self.districts.get(&net)) else {
            return vec!["Connect a road to this site".into()];
        };
        let mut out = vec![];
        if let Some(p) = self.world.capital.projects.get(&id) {
            let owner = self.world.banking.title(id).unwrap_or_else(|| {
                if p.regional {
                    "Regional backer".into()
                } else {
                    ["Cautious fund", "Merchant fund", "Venture fund"][p.investor].into()
                }
            });
            out.push(format!("Owner   {owner}"));
            out.push(format!(
                "Equity {}   Loan {}   Build {}",
                p.equity,
                100 * i64::from(p.loan),
                p.cost
            ));
        } else if l.progress == 0 {
            let Some(badge) = self.investment_badge(id) else {
                return vec!["Extend the plot at the road".into()];
            };
            out.push(if !self.finance_allows(l.kind) {
                "High taxes delay new bids".into()
            } else if self.world.settlement_source.is_some() {
                format!("Proposal   {badge}")
            } else if badge == "Need" {
                "Local demand / priority bid".into()
            } else {
                format!("Speculative bid   {badge} per review")
            });
            out.push(
                if d.food_gap && i < 2 {
                    "Missed meals / faster reviews"
                } else if self.regional_bid(id, i) {
                    "Regional backer interested"
                } else if d.people == 0 {
                    "Add homes for local workers"
                } else if d.staffed[i] < d.open[i] {
                    "Some sites lack workers"
                } else if self.market_signal(i, d) < 0 {
                    "Low returns deter investors"
                } else {
                    "Investors review frontage daily"
                }
                .into(),
            );
        }
        out.push(format!(
            "District   {} people   {} sites",
            d.people, d.open[i]
        ));
        out.push(format!(
            "Staffed {}   Building {}",
            d.staffed[i], d.pending[i]
        ));
        out
    }
    pub(super) fn investment_review(&self, id: Id, k: Use, d: &District) -> bool {
        if k == Homes {
            if self.world.society.awaiting() || d.people < 18 {
                return true;
            }
            let outlook = self.world.cycles.confidence();
            if d.vacancies > 0 || outlook < -7 {
                let risk = [0, 10, 20][self.investor(id)];
                let score = (45 + risk + outlook - 10 * i64::from(d.vacancies.min(4))).clamp(3, 95);
                return self.world.ticks % 720 == self.investment_seed(id) % 720
                    && draw(self.investment_seed(id) ^ self.day()) % 100 < score as u64;
            }
            return d.needs[..2] == [0, 0] || self.world.ticks.is_multiple_of(5);
        }
        let Some(i) = k.service() else { return false };
        if i < 3 && self.world.settlement_source.is_some() {
            return self
                .placement(id, k)
                .is_some_and(|p| self.business_case(id, k, d, p).is_ok());
        }
        let needed = if self.extraction(id) {
            d.people.div_ceil(self.effective_capacity(2).max(1)) > d.extractors
        } else {
            d.needs[i] > 0
        };
        if needed || i >= 3 {
            return needed;
        }
        // One review per frontage per day, accelerated while households miss meals.
        let period = if i < 2 && d.food_gap { 24 } else { 720 };
        let seed = self.investment_seed(id);
        let tick = self.world.ticks;
        // Rotate the order across days so simultaneous bids do not always
        // lose to the same four earlier addresses. Keep tax windows reachable.
        let slot = (draw(seed.wrapping_add(tick / period)) % period) / 12 * 12;
        tick % period == slot
            && (draw(seed ^ (tick / period)) % 100) < self.interest(id, i, d) as u64
    }
}

#[test]
fn private_development_competition() {
    let c = City::new(46, [36, 12, 16, 250, 100]);
    let mut d = District {
        people: 12,
        open: [0, 1, 0, 0, 0],
        staffed: [0, 1, 0, 0, 0],
        returns: [0, 10, 0],
        ..Default::default()
    };
    let healthy = c.interest(1, 1, &d);
    d.open[1] = 6;
    d.returns[1] = -60;
    assert!(c.interest(1, 1, &d) < healthy);
    assert!(c.interest(1, 1, &d) > 0);
}
#[test]
fn private_development_borrowing() {
    let mut pool = Capital::default();
    let mut bank = banking::Banking::default();
    for id in [1, 2] {
        pool.projects.insert(
            id,
            Project {
                initial_area: None,
                investor: 2,
                cost: 12,
                equity: 200,
                loan: true,
                settled: false,
                regional: false,
            },
        );
    }
    assert_eq!(pool.settle(1, 1, &mut bank, false), 300);
    assert!(!bank.can_borrow(1));
    assert_eq!(pool.settle(2, 1, &mut bank, true), 200);
    assert!(bank.can_borrow(2));
}
#[test]
fn private_development_without_residents() {
    let mut c = City::new(46, [36, 12, 16, 250, 100]);
    c.edit(124, 163, Road);
    c.edit(248, 287, Commerce);
    assert!(c.investment_report(248)[0].contains("Speculative"));
    assert!(c.investment_badge(248).unwrap().ends_with('%'));
    for _ in 0..1440 {
        c.step();
    }
    assert_eq!(c.total.people, 0);
    assert!(c.total.open[1] > 0);
    assert_eq!(c.total.needs[1], 0);
    assert!(c.valid_finance() && c.valid_banking() && c.valid_capital());
    let mut other = City::new(46, c.capacity);
    other.restore(&c.encode().unwrap()).unwrap();
    for _ in 0..24 {
        c.step();
        other.step();
    }
    assert_eq!(c.encode().unwrap(), other.encode().unwrap());
}

impl Capital {
    pub(super) fn renovate(&mut self, site: Id, cost: i64) -> bool {
        let Ok(amount) = u32::try_from(cost) else {
            return false;
        };
        let preferred = self
            .projects
            .get(&site)
            .map_or(usize::from(site) % 3, |p| p.investor);
        (0..3)
            .map(|i| (preferred + i) % 3)
            .any(|owner| self.subscribe(owner, amount))
    }
    fn room(&self, owner: usize) -> u32 {
        BUDGET[owner].saturating_sub(self.subscribed[owner])
    }
    pub(super) fn subscribe(&mut self, owner: usize, amount: u32) -> bool {
        if amount > self.room(owner) {
            return false;
        }
        self.subscribed[owner] += amount;
        true
    }
}
impl City {
    fn business_case(&self, id: Id, k: Use, d: &District, p: Plot) -> Result<usize, &'static str> {
        let i = k.service().ok_or("No market")?;
        let net = self.district(id).ok_or("No road")?;
        if d.people == 0 || (d.needs[i] == 0 && !self.regional_bid(id, i) && !(i < 2 && d.food_gap))
        {
            return Err("No orders");
        }
        if self.world.lots.iter().any(|(&site, lot)| {
            lot.kind == k
                && lot.built()
                && self.district(site) == Some(net)
                && self.world.enterprises.for_sale(site, self.world.ticks)
                && !self
                    .world
                    .finance
                    .leases
                    .get(&site)
                    .is_some_and(|l| l.defaulted())
        }) {
            return Err("Reuse vacant premises");
        }
        if d.pending[i] > 0 || d.staffed[i] < d.open[i] {
            return Err("Use existing sites");
        }
        if i > 0 && d.staffed[i - 1] == 0 && !self.regional_bid(id, i) {
            return Err("No supplier");
        }
        let wage = self.world.enterprises.base_wage(id, k);
        let cost = 4 * i64::from(p.width) * i64::from(p.depth) + 7 * wage;
        let commute = self
            .world
            .economy
            .residents
            .iter()
            .filter_map(|(&who, r)| {
                if r.job.is_some()
                    || self.district(r.home) != Some(net)
                    || !self.can_work(who, r.ancestry)
                    || self.recovering(who)
                {
                    return None;
                }
                Some(
                    1 + i64::from(
                        (r.home % SIDE).abs_diff(id % SIDE)
                            + (r.home / SIDE % SIDE).abs_diff(id / SIDE % SIDE),
                    ) / 10,
                )
            })
            .min()
            .ok_or("No operator")?;
        if cost + 7 * commute > 300 {
            return Err("Costs exceed funds");
        }
        let first = self.investor(id);
        (0..3)
            .map(|offset| (first + offset) % 3)
            .find(|&owner| self.world.capital.room(owner) >= 300)
            .ok_or("No capital")
    }
}
#[test]
fn phase383_finite_subscriptions() {
    let mut c = Capital::default();
    for _ in 0..4 {
        assert!(c.subscribe(0, 300))
    }
    c.day += 1;
    assert!(!c.subscribe(0, 300));
    assert!(c.subscribe(1, 300));
    assert_eq!(c.room(1), 1500);
}

#[test]
fn phase384_reuse_draws_only_shortfall() {
    let mut c = Capital::default();
    assert!(!c.renovate(3, -1));
    assert!(!c.renovate(3, 3000));
    assert!(c.renovate(3, 32));
    assert_eq!(c.subscribed, [32, 0, 0]);
    assert!(c.renovate(4, 16));
    assert_eq!(c.subscribed, [32, 16, 0]);
}

#[test]
fn phase388_decline_an_empty_street() {
    let mut c = City::new(46, [36, 12, 16, 250, 100]);
    c.edit(124, 163, Road);
    c.edit(248, 287, Commerce);
    let p = c.placement(248, Commerce).unwrap();
    let mut d = District::default();
    assert_eq!(c.business_case(248, Commerce, &d, p), Err("No orders"));
    d.people = 12;
    d.needs[1] = 1;
    d.open[1] = 1;
    assert_eq!(
        c.business_case(248, Commerce, &d, p),
        Err("Use existing sites")
    );
    d.open[1] = 0;
    assert_eq!(c.business_case(248, Commerce, &d, p), Err("No supplier"));
    d.staffed[0] = 1;
    assert_eq!(c.business_case(248, Commerce, &d, p), Err("No operator"));
    assert_eq!(c.world.capital.subscribed, [0; 3]);
}
