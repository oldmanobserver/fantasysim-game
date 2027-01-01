//! Lending, business equity and court-supervised recovery. Crown units.
//! The regional banking syndicate settles through Finance::outside.
//! Local credit and enterprise earnings are transfers within the city.
use super::*;
use finance::Finance;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Lender,
    Credit,
    Repay,
    Transfer,
    Restructure,
    Aid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Note {
    public: bool,
    firm: bool,
    due: i64,
    issued: u64,
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Banking {
    public: bool,
    notes: BTreeMap<Id, Note>,
    barred: BTreeMap<Id, u64>,
    // Absence denotes original outside ownership. None denotes the city.
    equity: BTreeMap<Id, Option<Id>>,
    defaults: u64,
    court_until: u64,
    aid_until: u64,
    filings: u64,
    flow: i64,
}
fn loan_account(f: &mut Finance, id: Id, firm: bool) -> Option<&mut finance::Account> {
    if firm {
        f.firms.get_mut(&id)
    } else {
        f.households.get_mut(&id)
    }
}
impl Banking {
    pub(super) fn household_debt(&self, id: Id) -> i64 {
        self.notes.get(&id).filter(|n| !n.firm).map_or(0, |n| n.due)
    }
    #[cfg(test)]
    pub(super) fn grant_test_note(&mut self, home: Id) {
        self.notes.insert(
            home,
            Note {
                public: false,
                firm: false,
                due: 112,
                issued: 0,
            },
        );
    }
    pub(super) fn firm_debt(&self, id: Id) -> i64 {
        self.notes.get(&id).filter(|n| n.firm).map_or(0, |n| n.due)
    }
    pub(super) fn move_firm(&mut self, old: Id, new: Id) {
        self.move_assets(old, new);
        if let Some(owner) = self.equity.remove(&old) {
            self.equity.insert(new, owner);
        }
    }
    /// The directory links a household stake to the current deed holder.
    /// A missing entry is an outside syndicate. A vacant title belongs to the city.
    pub fn firm_equity(&self, site: Id) -> Option<Option<Id>> {
        self.equity.get(&site).copied()
    }
    pub(super) fn title(&self, id: Id) -> Option<String> {
        self.equity
            .get(&id)
            .map(|owner| owner.map_or_else(|| "City".into(), |h| format!("Home {h}")))
    }
    pub(super) fn can_borrow(&self, id: Id) -> bool {
        !self.notes.contains_key(&id) && !self.barred.contains_key(&id) && !self.city_owned(id)
    }
    pub(super) fn startup_note(&mut self, id: Id, day: u64) {
        self.notes.insert(
            id,
            Note {
                public: false,
                firm: true,
                due: 112,
                issued: day,
            },
        );
    }
    pub(super) fn receivership(&self, day: u64) -> bool {
        self.court_until > day
    }
    pub(super) fn city_owned(&self, id: Id) -> bool {
        self.equity.get(&id) == Some(&None)
    }
    pub(in crate::meadow) fn move_assets(&mut self, a: Id, b: Id) {
        for id in self.equity.values_mut().flatten() {
            if *id == a {
                *id = b
            } else if *id == b {
                *id = a
            }
        }
        fn swap<T>(m: &mut BTreeMap<Id, T>, a: Id, b: Id) {
            let first = m.remove(&a);
            if let Some(v) = m.remove(&b) {
                m.insert(a, v);
            }
            if let Some(v) = first {
                m.insert(b, v);
            }
        }
        swap(&mut self.notes, a, b);
        swap(&mut self.barred, a, b);
    }
    pub(in crate::meadow) fn portfolio(&self, home: Id) -> impl Iterator<Item = Id> + '_ {
        self.equity
            .iter()
            .filter_map(move |(&id, &owner)| (owner == Some(home)).then_some(id))
    }
    pub(in crate::meadow) fn bequeath(&mut self, firm: Id, to: Id) {
        self.equity.insert(firm, Some(to));
    }
    #[cfg(test)]
    pub(super) fn grant_test_firm(&mut self, home: Id, id: Id) {
        self.equity.insert(id, Some(home));
    }
    fn settle(f: &mut Finance, id: Id, n: &mut Note, amount: i64) {
        if let Some(a) = loan_account(f, id, n.firm) {
            let paid = amount.min(n.due).min(a.cash);
            n.due -= paid;
            a.cash -= paid;
            if n.public {
                f.cash += paid
            } else {
                f.outside += paid
            }
        }
    }
    // Called after payroll, sales and taxes. Only earned operating profit
    // is distributed. The original capital remains with the business.
    pub(super) fn post(
        &mut self,
        f: &mut Finance,
        day: u64,
        days: i64,
        enterprises: &enterprises::Enterprises,
    ) {
        self.flow = 0;
        self.barred.retain(|_, until| *until > day);
        self.notes.retain(|&id, n| {
            let elapsed = day.saturating_sub(n.issued).min(days as u64) as i64;
            Self::settle(f, id, n, elapsed * 7);
            if n.due == 0 {
                return false;
            }
            if day >= n.issued + 30 || loan_account(f, id, n.firm).is_none() {
                self.defaults += 1;
                self.barred.insert(id, day + 60);
                return false;
            }
            true
        });
        self.equity.retain(|id, owner| {
            let Some(a) = f.firms.get_mut(id) else {
                return false;
            };
            let profit = a.profit();
            let payout = profit.min(a.cash);
            match owner {
                Some(i) => {
                    let Some(h) = f.households.get_mut(i) else {
                        return false;
                    };
                    // Retain part of a family firm's earnings until the next building is funded.
                    let available = payout.max(0);
                    let savings = if f.unlimited {
                        0
                    } else {
                        enterprises.savings_target(*id, a.wages / days)
                    };
                    let gap = (savings - (a.cash - available)).max(0);
                    let dividend = available - (available / 2).min(gap);
                    a.cash -= dividend;
                    h.cash += dividend;
                }
                None => {
                    a.cash -= payout;
                    self.flow += payout;
                    if payout > 0 {
                        f.cash += payout;
                        f.revenue += payout / days
                    } else {
                        f.arrears -= payout;
                        f.outside += payout;
                        f.spending -= payout / days
                    }
                }
            }
            true
        });
        f.net = f.revenue - f.spending;
    }
}

impl City {
    fn account_root(&self, selected: Option<Id>) -> Option<Id> {
        selected
            .filter(|&i| i < SIZE)
            .map(|i| self.root(i))
            .filter(|i| {
                self.world.lots.get(i).is_some_and(|l| {
                    l.built() && matches!(l.kind, Homes | Industry | Commerce | Farms)
                })
            })
    }
    fn bidder(&self, price: i64) -> Option<Id> {
        self.world
            .finance
            .households
            .iter()
            .filter(|(id, h)| {
                h.cash >= price + 100
                    && !self.world.banking.notes.contains_key(id)
                    && self
                        .world
                        .lots
                        .get(id)
                        .is_some_and(|l| l.built() && l.kind == Homes)
            })
            .max_by_key(|(_, h)| h.cash)
            .map(|(&id, _)| id)
    }
    pub fn banking_action(
        &mut self,
        action: Action,
        selected: Option<Id>,
    ) -> Result<&'static str, String> {
        use self::Action::*;
        let day = self.day();
        let f = &self.world.finance;
        let b = &self.world.banking;
        let id = self.account_root(selected).unwrap_or(SIZE);
        let firm = f.firms.get(&id);
        let account = firm.or_else(|| f.households.get(&id));
        let price = firm.map_or(0, |a| a.value + a.cash);
        let buyer = if action == Transfer && b.city_owned(id) {
            self.bidder(price)
        } else {
            None
        };
        let is_firm = firm.is_some();
        match action {
            Credit if self.world.cycles.frozen() && !b.public => {
                return Err("Private lending frozen. See Economic cycles.".into())
            }
            Transfer if !is_firm => {
                return Err("Inspect an operating business after midnight.".into())
            }
            Transfer if b.notes.contains_key(&id) => {
                return Err("Settle business credit before selling.".into())
            }
            Transfer if b.city_owned(id) && buyer.is_none() => {
                return Err("No household can retain 100 crowns after buying.".into())
            }
            Transfer
                if !b.city_owned(id)
                    && (f.cash < price || f.arrears > 0 || b.receivership(day)) =>
            {
                return Err("Need cash for land and working capital, with clear accounts.".into())
            }
            Credit | Repay if account.is_none() => {
                return Err("Select a home or business after its first settlement.".into())
            }
            Credit if b.city_owned(id) => {
                return Err("Public firms already have city backing.".into())
            }
            Credit if b.notes.contains_key(&id) || b.barred.contains_key(&id) => {
                return Err("Credit unavailable. Check your loan or the next eligible day.".into())
            }
            Credit
                if b.public
                    && (!self.institution_costs().1
                        || f.cash < 100
                        || f.arrears > 0
                        || b.receivership(day)) =>
            {
                return Err(
                    "Public credit needs a staffed bank, clear bills and 100 crowns.".into(),
                )
            }
            Repay if !b.notes.contains_key(&id) || account.unwrap().cash < b.notes[&id].due => {
                return Err("Need a loan and enough borrower cash to settle.".into())
            }
            Restructure if f.arrears < 1500 || b.receivership(day) => {
                return Err("Court opens at 1500 unpaid crowns outside supervision.".into())
            }
            Aid if f.arrears == 0 || b.aid_until > day || self.world.society.embargo() => {
                return Err("Need unpaid bills, open relations and no recent aid.".into())
            }
            _ => {}
        }
        self.checkpoint();
        let b = &mut self.world.banking;
        let f = &mut self.world.finance;
        let msg = match action {
            Lender => {
                b.public = !b.public;
                "New loans use this lender. Existing contracts stay fixed."
            }
            Credit => {
                loan_account(f, id, is_firm).unwrap().cash += 100;
                if b.public {
                    f.cash -= 100
                } else {
                    f.outside -= 100
                }
                b.notes.insert(
                    id,
                    Note {
                        public: b.public,
                        firm: is_firm,
                        due: if b.public { 105 } else { 112 },
                        issued: day,
                    },
                );
                "Advanced 100 crowns. Repay up to seven per day."
            }
            Repay => {
                let mut n = b.notes.remove(&id).unwrap();
                Banking::settle(f, id, &mut n, 112);
                b.barred.insert(id, day + 1);
                "Borrower settled principal and fee."
            }
            Transfer => {
                if let Some(buyer) = buyer {
                    f.households.get_mut(&buyer).unwrap().cash -= price;
                    f.cash += price;
                    f.clear();
                    b.equity.insert(id, Some(buyer));
                    "Sold to a resident household. Profits now pay dividends."
                } else {
                    f.cash -= price;
                    if let Some(h) = b
                        .equity
                        .get(&id)
                        .copied()
                        .flatten()
                        .and_then(|i| f.households.get_mut(&i))
                    {
                        h.cash += price
                    } else {
                        f.outside += price
                    }
                    b.equity.insert(id, None);
                    "City receives profits and covers operating losses."
                }
            }
            Restructure => {
                // Court converts the settlement to senior bonds and writes down the rest.
                let claims = f.debt + f.arrears;
                f.debt = ((claims + 999) / 1000 * 500).min(6000);
                f.bonds = f.debt;
                f.arrears = 0;
                f.funding = 50;
                b.filings += 1;
                b.court_until = day + 90;
                "Claims converted to bonds. Credit frozen for 90 days. Funding set to 50%."
            }
            Aid => {
                let amount = f.arrears.min(1000);
                f.cash += amount;
                f.outside -= amount;
                f.clear();
                b.aid_until = day + 360;
                "Haven paid up to 1000 overdue crowns. Next request in one year."
            }
        };
        self.census();
        Ok(msg)
    }
    pub fn banking_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let b = &self.world.banking;
        let day = self.day();
        let mut lines = vec![
            format!("{}   Cash {}", f.condition(), f.cash),
            format!("30d forecast {:+}", f.cash - f.arrears + f.monthly_net()),
            format!("Debt {}   Unpaid {}", f.debt, f.arrears),
            format!(
                "Bankruptcies {}   Aid Day {}",
                b.filings,
                b.aid_until.max(day)
            ),
            if b.receivership(day) {
                format!("Court order through Day {}", b.court_until - 1)
            } else {
                "Court at 1500 unpaid crowns".into()
            },
            format!(
                "Public firms {}  Net {:+}",
                b.equity.values().filter(|a| a.is_none()).count(),
                b.flow
            ),
            format!("Loans {}   Defaults {}", b.notes.len(), b.defaults),
            if b.public {
                "Local bank 100 + 5 fee".into()
            } else {
                "Private bank 100 + 12 fee".into()
            },
            "7/day. Default after 30 days.".into(),
        ];
        if let Some(i) = self.account_root(selected) {
            let firm = f.firms.get(&i);
            if let Some(a) = firm.or_else(|| f.households.get(&i)) {
                lines.push(format!(
                    "{} {}  Cash {}",
                    if firm.is_some() { "Firm" } else { "Home" },
                    i,
                    a.cash
                ));
                if let Some(n) = b.notes.get(&i) {
                    lines.push(format!(
                        "{} due {} by Day {}",
                        if n.public { "City" } else { "Private" },
                        n.due,
                        n.issued + 30
                    ))
                }
                if let Some(d) = b.barred.get(&i) {
                    lines.push(format!("No credit until Day {d}"))
                }
                if firm.is_some() {
                    let price = a.cash + a.value;
                    lines.push(match b.equity.get(&i) {
                        Some(None) => "Owner   Treasury".into(),
                        Some(Some(h)) => format!("Owner   Home {h}"),
                        None => "Owner   Private syndicate".into(),
                    });
                    if let Some(Some(home)) = b.equity.get(&i) {
                        if let Some(owner) = self.world.lineage.owner(*home) {
                            lines.push(format!("Deed {}", lineage::Lineage::label(owner)));
                        }
                        let p = &self.world.economy.production;
                        let animals = p.herds.get(&i).map_or(0, Vec::len);
                        let inbound = p
                            .lots
                            .values()
                            .filter(|l| l.owner == i && l.place != i)
                            .count();
                        lines.push(format!(
                            "{} vehicles / {animals} animals",
                            self.business_fleet(i)
                        ));
                        lines.push(format!(
                            "{inbound} inbound / {}",
                            if f.leases.contains_key(&i) {
                                "Leased"
                            } else {
                                "No lease"
                            }
                        ));
                    }
                    if b.city_owned(i) {
                        lines.push(self.bidder(price).map_or_else(
                            || format!("No bid at {price}"),
                            |h| format!("Sell to home {h} for {price}"),
                        ));
                    } else {
                        lines.push(format!("Buy for {price} incl. cash"))
                    }
                }
                return lines;
            }
        }
        lines.push("Select a home or business.".into());
        lines
    }
    pub fn valid_banking(&self) -> bool {
        let b = &self.world.banking;
        let f = &self.world.finance;
        let day = self.day();
        b.court_until <= day + 90
            && b.aid_until <= day + 360
            && b.filings <= day
            && b.flow.unsigned_abs() <= 1_000_000_000_000_000
            && b.defaults <= day.saturating_mul(u64::from(SIZE))
            && b.notes.iter().all(|(id, n)| {
                n.issued <= day
                    && day - n.issued < 60
                    && (1..=if n.public { 105 } else { 112 }).contains(&n.due)
                    && !b.barred.contains_key(id)
                    && !b.city_owned(*id)
                    && if n.firm {
                        f.firms.contains_key(id)
                    } else {
                        f.households.contains_key(id)
                    }
            })
            && b.equity.iter().all(|(id, h)| {
                f.firms.contains_key(id) && h.is_none_or(|i| f.households.contains_key(&i))
            })
            && b.barred.iter().all(|(&id, &d)| id < SIZE && d <= day + 60)
    }
}
pub fn banking_check() -> Result<serde_json::Value, String> {
    use self::Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let root = tile(36, 46).unwrap();
    let street = root + 2 * SIDE;
    c.place_service(root, services::Kind::Bank)?;
    c.edit(street, street + 22, Road);
    c.edit(street + SIDE, street + 3 * SIDE + 22, Homes);
    c.edit(root + 4, root + SIDE + 9, Commerce);
    for _ in 0..100 {
        c.step();
    }
    c.project(1, None);
    let home = *c
        .world
        .finance
        .households
        .keys()
        .next()
        .ok_or("Missing home")?;
    let firm = *c
        .world
        .finance
        .firms
        .keys()
        .next()
        .ok_or("Missing business")?;
    c.banking_action(Credit, Some(firm))?;
    c.banking_action(Lender, None)?;
    c.banking_action(Credit, Some(home))?;
    if c.banking_action(Transfer, Some(firm)).is_ok() {
        return Err("Encumbered sale".into());
    }
    c.banking_action(Repay, Some(firm))?;
    if c.banking_action(Credit, Some(firm)).is_ok() {
        return Err("Repeated same-day draw".into());
    }
    c.banking_action(Transfer, Some(firm))?;
    let save = c.encode()?;
    let mut other = c.clone();
    other.restore(&save)?;
    for city in [&mut c, &mut other] {
        city.project(110, None);
        if !city.world.banking.notes.is_empty() || city.world.banking.defaults != 0 {
            return Err("Loan failed to amortize".into());
        }
        city.banking_action(Transfer, Some(firm))?;
        if !city.valid_banking() || !city.valid_finance() {
            return Err("Unbalanced transfer".into());
        }
    }
    if other.world != c.world {
        return Err("Bank replay drift".into());
    }
    let mut court = City::new(46, [36, 12, 16, 30, 24]);
    court.edit(100, 179, Stone);
    court.edit(292, 371, Stone);
    court.finance_charge(court.world.finance.cash);
    court.project(110, None);
    court.banking_action(Restructure, None)?;
    if court.finance_action(finance::Action::Borrow).is_ok() {
        return Err("Credit during receivership".into());
    }
    court.project(10, None);
    court.banking_action(Aid, None)?;
    court.edit(292, 371, Erase);
    court.project(90, None);
    court.finance_action(finance::Action::Bond)?;
    if !court.valid_finance() || court.world.finance.arrears != 0 {
        return Err("Recovery stalled".into());
    }
    Ok(
        serde_json::json!({"replay":true,"loans":2,"sold":firm,"buyer":c.world.banking.equity[&firm],"filings":court.world.banking.filings,"recovered":true}),
    )
}
#[test]
fn recovery_and_transfers() {
    banking_check().unwrap();
}
#[test]
fn defaults_block_new_credit() {
    let mut c = layered_town(46, [36, 12, 16, 30, 24]).unwrap();
    c.project(1, None);
    let id = *c.world.finance.households.keys().next().unwrap();
    c.banking_action(Action::Credit, Some(id)).unwrap();
    let w = &mut c.world;
    let h = w.finance.households.get_mut(&id).unwrap();
    w.finance.outside += h.cash;
    h.cash = 0;
    w.banking.post(&mut w.finance, 32, 30, &w.enterprises);
    assert_eq!(w.banking.defaults, 1);
    assert!(c.banking_action(Action::Credit, Some(id)).is_err());
}

#[test]
fn public_losses_survive_a_failed_payroll_without_touching_private_accounts() {
    let mut city = layered_town(46, [36, 12, 16, 30, 24]).unwrap();
    city.project(1, None);
    let id = *city.world.finance.firms.keys().next().unwrap();
    city.banking_action(Action::Transfer, Some(id)).unwrap();
    let w = &mut city.world;
    let private = w.finance.households.clone();
    let money = w.finance.firms[&id].cash;
    w.finance.outside += w.finance.cash;
    w.finance.cash = 0;
    let a = w.finance.firms.get_mut(&id).unwrap();
    a.sales = 0;
    a.wages = 11;
    a.levy = 0;
    a.cash -= 11;
    w.finance.outside += 11;
    w.banking.post(&mut w.finance, 3, 1, &w.enterprises);
    assert_eq!(w.finance.firms[&id].cash, money);
    assert_eq!(w.finance.households, private);
    assert_eq!(w.finance.arrears, 11);
    assert!(city.valid_finance());
}

impl City {
    // Match a single outside-owned operating business each month. A local
    // employee has priority and the buyer retains a working reserve.
    pub(in crate::meadow) fn family_acquisition(&mut self) {
        self.family_offer(false)
    }
    pub(super) fn family_offer(&mut self, rescue: bool) {
        let w = &self.world;
        let bank = &w.banking;
        let f = &w.finance;
        let Some(m) = &f.housing else { return };
        if f.unlimited || w.cycles.frozen() {
            return;
        }
        let offer = f
            .firms
            .iter()
            .filter(|&(&id, a)| {
                !bank.equity.contains_key(&id)
                    && !bank.notes.contains_key(&id)
                    && self.district(id).is_some()
                    && !self.premises(id).cooperative
                    && if rescue {
                        w.enterprises.for_sale(id, w.ticks)
                            && w.society.open(id)
                            && !bank.barred.contains_key(&id)
                    } else {
                        a.profit() > 0 && !self.premises(id).closed
                    }
            })
            .min_by_key(|&(&i, a)| (a.value + a.cash, i));
        let Some((&firm, account)) = offer else {
            return;
        };
        // Outside owners accept half land value for distressed premises.
        // Four payrolls go into the business and remain on the local ledger.
        let working = if rescue {
            (44 - account.cash).max(0)
        } else {
            0
        };
        let price = if rescue {
            account.value / 2 + account.cash + working
        } else {
            account.value + account.cash
        };
        let families = self.owner_families();
        let mut counts = BTreeMap::<u64, usize>::new();
        for owner in bank.equity.values().flatten() {
            if let Some(&line) = families.get(owner) {
                *counts.entry(line).or_default() += 1;
            }
        }
        let limit = f.firms.len().div_ceil(4).clamp(1, 4);
        let staff: std::collections::BTreeSet<_> = w
            .economy
            .residents
            .values()
            .filter_map(|r| (r.job == Some(firm)).then_some(r.home))
            .collect();
        let Some((&home, _)) = f
            .households
            .iter()
            .filter(|&(&home, a)| {
                m.grade(home) >= 2
                    && a.cash >= price + 900
                    && self.district(home) == self.district(firm)
                    && !bank.notes.contains_key(&home)
                    && !bank.barred.contains_key(&home)
                    && counts.get(&families[&home]).copied().unwrap_or(0) < limit
            })
            .max_by_key(|&(&id, a)| (staff.contains(&id), a.cash, std::cmp::Reverse(id)))
        else {
            return;
        };
        let w = &mut self.world;
        w.finance.households.get_mut(&home).unwrap().cash -= price;
        w.finance.outside += price - working;
        w.finance.firms.get_mut(&firm).unwrap().cash += working;
        w.banking.equity.insert(firm, Some(home));
    }
}
