//! Connected town policy is saved with its map and runs on the shared clock.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct TownPlan {
    pub growth: bool,
    // Same point each shared day, before the local dividend. Borrowing
    // cannot disguise a cash shortfall.
    #[serde(default)]
    balances: std::collections::VecDeque<i64>,
    #[serde(default)]
    pub specialty: Specialty,
    #[serde(default)]
    pub dividend: bool,
    #[serde(default)]
    pub paid: i64,
    #[serde(default)]
    pub rebates: i64,
    #[serde(default)]
    pub assisted: u32,
    pub note: String,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Specialty {
    #[default]
    Mixed,
    Grain,
    Tools,
}
impl Specialty {
    // Regional buyers favour the town's chosen trade. Shift the split of
    // the existing farm and craft orders without creating extra customers.
    pub(in crate::meadow) fn orders(self, mut bids: [u32; 3]) -> [u32; 3] {
        let (src, dst) = match self {
            Self::Mixed => return bids,
            Self::Grain => (2, 0),
            Self::Tools => (0, 2),
        };
        let shift = bids[src] / 2;
        bids[src] -= shift;
        bids[dst] += shift;
        bids
    }
    pub fn next(self) -> Self {
        match self {
            Self::Mixed => Self::Grain,
            Self::Grain => Self::Tools,
            Self::Tools => Self::Mixed,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Mixed => "Mixed",
            Self::Grain => "Agriculture",
            Self::Tools => "Workshops",
        }
    }
    pub fn details(self) -> &'static str {
        match self {
            Self::Mixed => "2 tools per industry / Equip one farm for 4 grain",
            Self::Grain => "Import tools / Equip up to four farms for 8 grain each",
            Self::Tools => "3 tools per industry / Equip one farm for 2 grain",
        }
    }
}
impl City {
    pub fn labour(&self) -> (u32, u32) {
        let (n, homes) = self.workforce();
        (n, homes.len() as u32)
    }
    pub(in crate::meadow) fn workforce(&self) -> (u32, Vec<Id>) {
        let estate = self.estate_workers();
        let mut adults = 0;
        let mut idle = Vec::new();
        for (&id, r) in &self.world.economy.residents {
            if self.can_work(id, r.ancestry) {
                adults += 1;
                if r.job.is_none()
                    && !self.on_duty(id)
                    && !estate.contains(&id)
                    && self.institution_job(id).is_none()
                    && !self
                        .world
                        .finance
                        .councils
                        .iter()
                        .any(|v| v.governor == Some(id))
                {
                    idle.push(r.home);
                }
            }
        }
        (adults, idle)
    }
}
pub(super) fn needs(c: &City, d: &District, k: Use) -> bool {
    if let Some(i) = k.service() {
        return d.needs[i] > 0 || (i < 3 && c.export_interest(i));
    }
    (0..2).all(|i| d.staffed[i] * c.effective_capacity(i) >= d.people)
}
impl TownPlan {
    pub(super) fn valid_balances(&self) -> bool {
        self.balances.len() <= 29
            && self
                .balances
                .iter()
                .all(|n| (-2 * finance::LIMIT..=finance::LIMIT).contains(n))
    }
    pub fn cash_trend(&self) -> i64 {
        self.balances.back().copied().unwrap_or(0) - self.balances.front().copied().unwrap_or(0)
    }
    pub(super) fn retrenching(&self) -> bool {
        self.balances.len() >= 8 && self.cash_trend() < 0
    }
    pub(super) fn close_day(&mut self, c: &mut City, elected: bool) {
        let f = &c.world.finance;
        if self.balances.len() == 29 {
            self.balances.pop_front();
        }
        self.balances.push_back(f.cash - f.debt - f.arrears);
        self.distribute(c, elected);
    }
    fn distribute(&mut self, c: &mut City, elected: bool) {
        self.paid = 0;
        self.rebates = 0;
        self.assisted = 0;
        let f = &c.world.finance;
        if !self.dividend || f.unlimited || f.net <= 0 || f.arrears > 0 {
            return;
        }
        // Retain at least a month of operating expenses and all debt principal.
        let reserve = 500.max(30 * f.spending) + f.debt;
        let conserve = elected && (self.retrenching() || f.cash < 2 * reserve);
        let mut budget = (if conserve { f.net / 5 } else { f.net * 4 / 5 }).min(f.cash - reserve);
        if budget <= 0 {
            return;
        }
        let mut idle = BTreeMap::<Id, i64>::new();
        for h in c.workforce().1 {
            *idle.entry(h).or_default() += 1;
        }
        let mut rebates = Vec::new();
        let mut homes: Vec<_> = f
            .households
            .iter()
            .filter_map(|(&h, a)| {
                if f.councils
                    .iter()
                    .any(|v| v.independent.is_some() && v.contains(h))
                {
                    return None;
                }
                // Refund only the parent town's share of a working home's last levy.
                if !conserve && c.world.enterprises.hiring && a.wages > 0 && a.levy > 0 {
                    let share = if f.councils.iter().any(|v| v.contains(h)) {
                        a.levy - a.levy / 2
                    } else {
                        a.levy
                    };
                    rebates.push((a.cash, h, share.min(a.wages)));
                }
                let hungry = c.hungry(h);
                if conserve && !hungry && a.cash >= 7 * f.price {
                    return None;
                }
                let n = idle.get(&h).copied().unwrap_or(0);
                let cap = 2 * n + if hungry { 6 } else { 0 };
                (cap > 0).then_some((!hungry, a.cash, h, cap))
            })
            .collect();
        homes.sort_unstable();
        let mut recipients = std::collections::BTreeSet::new();
        let f = &mut c.world.finance;
        for (_, cash, h, cap) in homes {
            if budget <= 0 {
                break;
            }
            let grant = budget.min(cap).min(1_000_000_000_000_000 - cash);
            if grant <= 0 {
                continue;
            }
            f.households.get_mut(&h).unwrap().cash += grant;
            recipients.insert(h);
            self.paid += grant;
            budget -= grant;
        }
        if budget > 0 {
            rebates.sort_unstable();
            for (_, h, limit) in rebates {
                if budget == 0 {
                    break;
                }
                let account = f.households.get_mut(&h).unwrap();
                let refund = budget.min(limit).min(1_000_000_000_000_000 - account.cash);
                if refund <= 0 {
                    continue;
                }
                account.cash += refund;
                self.rebates += refund;
                self.paid += refund;
                budget -= refund;
                recipients.insert(h);
            }
        }
        self.assisted = recipients.len() as u32;
        f.cash -= self.paid;
        f.spending += self.paid;
        f.net -= self.paid;
    }
}
// Existing road, demand, plot and treasury checks still govern approval.
fn project_order(specialty: Specialty, job_gap: bool, shops: usize, workshops: usize) -> [Use; 4] {
    if job_gap {
        if shops < workshops {
            [Commerce, Industry, Farms, Homes]
        } else {
            [Industry, Commerce, Farms, Homes]
        }
    } else if specialty == Specialty::Tools {
        [Industry, Farms, Commerce, Homes]
    } else {
        [Farms, Commerce, Industry, Homes]
    }
}

impl Frontier {
    pub(super) fn develop_town(&mut self, c: &mut City) {
        let (adults, idle) = c.labour();
        let hungry = c.world.finance.households.keys().any(|&h| c.hungry(h));
        let mut count = 0;
        let mut reason = "Extend roads or restore staffing";
        let limit = c.total.people.div_ceil(250).clamp(1, 6);
        let mut plan = c.clone();
        plan.undo.clear();
        plan.redo.clear();
        let job_gap = !hungry
            && idle > 0
            && c.world.enterprises.hiring
            && c.world.finance.market.is_some()
            && idle > c.vacancies().values().sum::<u32>();
        let mut shops = 0;
        let mut workshops = 0;
        if job_gap {
            for lot in c.world.lots.values() {
                shops += usize::from(lot.kind == Commerce);
                workshops += usize::from(lot.kind == Industry);
            }
        }
        let uses = project_order(self.plan.specialty, job_gap, shops, workshops);
        for k in uses {
            if k == Homes && (hungry || idle * 10 > adults * 9 || c.world.society.awaiting()) {
                reason = "Housing paused / check food, jobs and waiting families";
                break;
            }
            while count < limit {
                let price = if k == Homes { 12 } else { 24 };
                let f = &plan.world.finance;
                if f.unlimited || f.cash - f.arrears < price + 500 {
                    reason = "Needs funded treasury and 500 in reserve";
                    break;
                }
                let Some((a, b)) = self.frontage(&plan, k, true) else {
                    break;
                };
                if plan.edit(a, b, k) != area(a, b, k).len()
                    || plan.placement(a, k).is_none()
                    || !plan.finance_charge(price)
                {
                    self.plan.note = "Check zoning and funds".into();
                    return;
                }
                plan.undo.clear();
                count += 1;
                // Demand changes only when construction starts.
                if k != Homes {
                    break;
                }
            }
        }
        self.plan.note = if count == 0 {
            reason.into()
        } else {
            *c = plan;
            format!("Approved {count} roadside projects this week")
        };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Release trial with three two-level towns"]
    fn planning_metros() -> Result<(), String> {
        metro_trial(false)
    }
    #[test]
    #[ignore = "Regional markets and crew hiring"]
    fn market_metros() -> Result<(), String> {
        metro_trial(true)
    }
    #[test]
    fn new_employers_prioritize_the_smaller_sector() {
        assert_eq!(project_order(Specialty::Mixed, true, 2, 3)[0], Commerce);
        assert_eq!(project_order(Specialty::Grain, true, 3, 2)[0], Industry);
        assert_eq!(project_order(Specialty::Grain, false, 3, 2)[0], Farms);
        assert_eq!(project_order(Specialty::Tools, false, 2, 3)[0], Industry);
    }

    #[test]
    fn regional_focus() {
        let bids = [21, 12, 17];
        assert_eq!(Specialty::Mixed.orders(bids), bids);
        assert_eq!(Specialty::Grain.orders(bids), [29, 12, 9]);
        assert_eq!(Specialty::Tools.orders(bids), [11, 12, 27]);
    }
    #[test]
    #[ignore = "Six metropolitan economies over three full daily settlements"]
    fn sustained_industry() -> Result<(), String> {
        let mut city = metro(19)?;
        city.finance_action(finance::Action::Hiring)?;
        city.finance_action(finance::Action::Markets)?;
        for _ in 0..2 * DAY {
            city.step();
        }
        assert!(city.total.people >= 10000);
        let mut w = Realm::create(477);
        for i in 0..6 {
            w.add(city.clone(), None)?;
            w.book.members[i].frontier.plan.specialty =
                [Specialty::Mixed, Specialty::Grain, Specialty::Tools][i % 3];
        }
        for i in 0..6 {
            let k = Key {
                from: i + 1,
                to: (i + 1) % 6 + 1,
                cargo: if i % 3 == 2 {
                    Cargo::Tools
                } else {
                    Cargo::Grain
                },
            };
            for j in [i, (i + 1) % 6] {
                w.book.active = j as usize;
                w.book.adjust(k, 0, 10)?;
            }
            w.book.adjust(k, 1, 3)?;
        }
        let (mut w, mut live) = w.activate(0)?;
        let mut samples = Vec::new();
        let mut midnight = Vec::new();
        for t in 1..=3 * DAY {
            let start = std::time::Instant::now();
            w.step(&mut live);
            let us = start.elapsed().as_micros();
            if t % DAY == 0 {
                midnight.push(us);
            }
            samples.push(us);
        }
        samples.sort_unstable();
        println!(
            "2160 ticks total ms {} median us {} p95 us {} max us {} midnight us {:?}",
            samples.iter().sum::<u128>() / 1000,
            samples[1080],
            samples[2051],
            samples[2159],
            midnight
        );
        let (again, other) = w.stage(&live)?.activate(4)?;
        for i in 0..6 {
            let c = w.town(&live, i);
            assert!(c.valid_finance() && c.world.economy.conserved());
            assert!(c.world == again.town(&other, i).world);
            println!(
                "town {i} people {} treasury {} tools {} sales {:?}",
                c.total.people,
                c.world.finance.cash,
                c.world.economy.spares,
                c.world.finance.market.as_ref().unwrap().sold
            );
        }
        Ok(())
    }
    fn metro_trial(markets: bool) -> Result<(), String> {
        let mut c = metro(2)?;
        for _ in 0..1440 {
            c.step();
        }
        let (_, baseline) = c.labour();
        c.finance_action(finance::Action::Hiring)?;
        if markets {
            c.finance_action(finance::Action::Markets)?;
        }
        let mut w = Realm::create(204);
        for specialty in [Specialty::Mixed, Specialty::Grain, Specialty::Tools] {
            w.add(c.clone(), None)?;
            let plan = &mut w.book.members.last_mut().unwrap().frontier.plan;
            plan.specialty = specialty;
            plan.dividend = true;
            plan.growth = true;
        }
        let k = Key {
            from: 3,
            to: 2,
            cargo: Cargo::Tools,
        };
        for i in [1, 2] {
            w.book.active = i;
            w.book.adjust(k, 0, 40)?;
        }
        if markets {
            let grain = Key {
                from: 2,
                to: 3,
                cargo: Cargo::Grain,
            };
            for i in [1, 2] {
                w.book.active = i;
                w.book.adjust(grain, 0, 40)?;
            }
            w.book.adjust(grain, 1, 3)?;
        }
        let (mut w, mut live) = w.activate(0)?;
        let start = live.total.people;
        assert!(start >= 1000);
        for _ in 0..8 * DAY {
            w.step(&mut live);
        }
        let (w, live) = w.stage(&live)?.activate(1)?;
        for (i, m) in w.book.members.iter().enumerate() {
            let c = w.town(&live, i);
            let (adults, idle) = c.labour();
            assert!(c.valid_finance() && c.world.economy.conserved() && idle <= adults);
            if markets {
                let m = c.world.finance.market.as_ref().unwrap();
                println!(
                    "Orders {:?}, offered {:?}, sold {:?}, prices {:?}",
                    m.bids, m.supply, m.sold, m.price
                );
                assert!(m.sold.iter().sum::<u32>() > 0);
            }
            assert!(idle < baseline && c.world.enterprises.hiring);
            println!(
                "Baseline idle {baseline}, open jobs {}, wages {}",
                c.vacancies().values().sum::<u32>(),
                c.world.finance.wages
            );
            println!("{}: start {start}, end {}, adults {adults}, idle {idle}, cash {}, tools {}, aid {}, {}",m.frontier.plan.specialty.name(),c.total.people,c.world.finance.cash,c.world.economy.spares,m.frontier.plan.paid,m.frontier.plan.note);
        }
        if markets {
            assert!(w.book.members[2].away.incoming > 0);
            let stats = |i| w.town(&live, i).world.finance.market.as_ref().unwrap();
            println!(
                "Last workshop shifts, grain, parts and output {:?}",
                stats(2).mill
            );
            assert!(stats(2).mill[0] > 0);
            assert!(stats(1).bids[0] > stats(0).bids[0] && stats(2).bids[2] > stats(0).bids[2]);
            assert!(stats(1).sold[0] > stats(2).sold[0] && stats(2).sold[2] > stats(1).sold[2]);
        }
        assert!(w.book.members[2].away.outgoing > 0);
        Ok(())
    }
    #[test]
    fn planning_cash_trend_tracks_debt_and_recovers() {
        let mut c = super::super::trade::tests::village();
        let mut p = TownPlan::default();
        for day in 0..8 {
            c.world.finance.cash = 1000 + day;
            c.world.finance.debt = day * 2;
            p.close_day(&mut c, true);
        }
        assert!(p.retrenching());
        assert_eq!(p.cash_trend(), -7);
        for _ in 0..29 {
            p.close_day(&mut c, true);
        }
        assert!(!p.retrenching() && p.valid_balances());
        p.balances.push_back(0);
        assert!(!p.valid_balances());
    }
    #[test]
    fn labour_rebates() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.finance_action(finance::Action::Hiring)?;
        for _ in 0..1440 {
            c.step();
        }
        let mut plan = TownPlan {
            dividend: true,
            ..Default::default()
        };
        let f = &mut c.world.finance;
        let cap = f
            .households
            .values()
            .filter(|a| a.wages > 0)
            .map(|a| a.levy)
            .sum::<i64>();
        assert!(cap > 0);
        f.revenue = f.spending + 500;
        f.net = 500;
        let cash = f.cash;
        plan.distribute(&mut c, false);
        assert_eq!(cap, plan.rebates);
        assert_eq!(cash - c.world.finance.cash, plan.paid);
        assert!(plan.paid <= 400 && c.valid_finance());
        Ok(())
    }
    #[test]
    fn planning_assistance() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        let mut plan = TownPlan {
            dividend: true,
            ..Default::default()
        };
        let f = &mut c.world.finance;
        f.revenue = f.spending + 10;
        f.net = 10;
        let cash = f.cash;
        let homes = |c: &City| {
            c.world
                .finance
                .households
                .values()
                .map(|a| a.cash)
                .sum::<i64>()
        };
        let before = homes(&c);
        plan.distribute(&mut c, false);
        assert!((1..=8).contains(&plan.paid));
        assert_eq!(cash - c.world.finance.cash, plan.paid);
        assert_eq!(homes(&c) - before, plan.paid);
        assert!(c.valid_finance());
        assert!(c.finance_charge(c.world.finance.cash - 500));
        plan.distribute(&mut c, false);
        assert_eq!(plan.paid, 0);
        let f = &mut c.world.finance;
        f.net = -1;
        f.spending = f.revenue + 1;
        plan.distribute(&mut c, false);
        assert_eq!(plan.paid, 0);
        Ok(())
    }
    #[test]
    fn planning_growth() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.edit(a, tile(82, 46).unwrap(), Road);
        for _ in 0..720 {
            c.step();
        }
        let mut f = Frontier::default();
        let cash = c.world.finance.cash;
        let lots = c.world.lots.len();
        f.develop_town(&mut c);
        assert!(c.world.lots.len() > lots, "{}", f.plan.note);
        assert!(c.world.finance.cash < cash && c.valid_finance());
        let mut poor = c.clone();
        assert!(poor.finance_charge(poor.world.finance.cash - 500));
        f.develop_town(&mut poor);
        assert_eq!(poor.world.finance.cash, 500);
        Ok(())
    }
}
