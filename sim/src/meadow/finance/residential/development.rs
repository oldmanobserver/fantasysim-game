//! Household purchases and outside mortgage syndicate settlement.
use super::*;

impl City {
    pub fn development_policy(&mut self) -> &'static str {
        self.checkpoint();
        let m = self
            .world
            .finance
            .housing
            .get_or_insert_with(Default::default);
        m.development = !m.development;
        m.active |= m.development;
        if m.development {
            "Development starts at live midnight."
        } else {
            "New projects paused. Existing contracts continue."
        }
    }
}
impl Tenure {
    pub(super) fn valid_loan(&self) -> bool {
        (0..=LIMIT).contains(&self.debt)
            && self.cooldown <= 30
            && if self.debt == 0 {
                self.payment == 0 && self.late == 0
            } else {
                self.owned
                    && self.cooldown == 0
                    && self.late < 7
                    && (1..=LIMIT).contains(&self.payment)
            }
    }

    pub(super) fn purchase(
        &mut self,
        a: &mut Account,
        people: i64,
        develop: bool,
        outside: &mut i64,
    ) -> bool {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return false;
        }
        let savings = a.cash - people * 30 - 14 * self.rent;
        let down = (self.price + 3) / 4;
        let pay = if savings >= self.price {
            self.price
        } else {
            // 25% down, five percent financing charge and 180 daily instalments.
            let principal = self.price - down;
            let balance = principal + (principal + 19) / 20;
            let due = (balance + 179) / 180;
            if !develop || savings < down || self.missed > 0 || a.wages < 3 * due || due == 0 {
                return false;
            }
            self.debt = balance;
            self.payment = due;
            down
        };
        a.cash -= pay;
        *outside += pay;
        self.owned = true;
        self.missed = 0;
        true
    }
    pub(super) fn service(&mut self, a: &mut Account, outside: &mut i64) -> bool {
        if self.debt == 0 {
            return false;
        }
        let due = self.debt.min(self.payment);
        let paid = a.cash.min(due);
        a.cash -= paid;
        *outside += paid;
        self.debt -= paid;
        if self.debt == 0 {
            self.payment = 0;
        }
        self.late = if paid < due { self.late + 1 } else { 0 };
        if self.late < 7 {
            return false;
        }
        // Non-recourse sale. The lender absorbs negative equity and the
        // household gets any surplus, then remains in place as a renter.
        let proceeds = (self.price * 9 / 10 - self.debt).max(0);
        *outside -= proceeds;
        a.cash += proceeds;
        self.release();
        true
    }
    pub(super) fn release(&mut self) {
        self.owned = false;
        self.debt = 0;
        self.payment = 0;
        self.late = 0;
        self.cooldown = 30;
    }
}

impl HousingMarket {
    pub(in crate::meadow) fn invested(&self, id: Id) -> bool {
        self.rentals.values().any(|&i| i == id)
    }
    pub(super) fn valid_rentals(&self) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        (0..=LIMIT).contains(&self.local_rent)
            && self.rentals.iter().all(|(&owner, &unit)| {
                seen.insert(unit)
                    && self
                        .contracts
                        .get(&owner)
                        .is_some_and(|t| t.owned && t.debt == 0)
                    && self.contracts.get(&unit).is_some_and(|t| !t.owned)
            })
    }
    pub(super) fn invest(
        &mut self,
        accounts: &mut BTreeMap<Id, Account>,
        outside: &mut i64,
        branches: &BTreeMap<Id, u64>,
    ) {
        let mut held = self.landlords(branches);
        // One additional rental per owner. Match cheapest occupied units
        // to the most liquid owners, retaining a 500 crown cash cushion.
        let taken: std::collections::BTreeSet<_> = self.rentals.values().copied().collect();
        let mut buyers = Vec::new();
        let mut units = Vec::new();
        for (&id, t) in &self.contracts {
            let Some(a) = accounts.get(&id) else { continue };
            if t.owned && t.debt == 0 && a.cash > 500 && !self.rentals.contains_key(&id) {
                buyers.push((std::cmp::Reverse(a.cash), id));
            } else if !t.owned
                && t.missed == 0
                && t.cooldown == 0
                && !taken.contains(&id)
                && t.price <= t.rent * 240
            {
                units.push((t.price, id));
            }
        }
        buyers.sort_unstable();
        units.sort_unstable();
        let mut units = units.into_iter().peekable();
        for (std::cmp::Reverse(cash), buyer) in buyers {
            let Some(&(price, unit)) = units.peek() else {
                break;
            };
            let family = branches[&buyer];
            if held.get(&family).copied().unwrap_or(0) >= 2 {
                continue;
            }
            if cash < price + 500 {
                break;
            }
            units.next();
            *held.entry(family).or_default() += 1;
            accounts.get_mut(&buyer).unwrap().cash -= price;
            *outside += price;
            self.rentals.insert(buyer, unit);
            self.investments = self.investments.saturating_add(1);
        }
    }
}
impl City {
    pub fn sell_home(&mut self, selected: Option<Id>) -> &'static str {
        let Some(id) = selected.filter(|&i| i < SIZE).map(|i| self.root(i)) else {
            return "Inspect an owned home first.";
        };
        let f = &self.world.finance;
        let Some(m) = f
            .housing
            .as_ref()
            .filter(|m| m.active && m.development && m.owns(id) && f.households.contains_key(&id))
        else {
            return "Select an owner with development enabled.";
        };
        let unit = m.rentals.get(&id).copied().unwrap_or(id);
        let t = &m.contracts[&unit];
        let proceeds = t.price * 9 / 10 - t.debt;
        if proceeds < 0 {
            return "Offer below outstanding mortgage.";
        }
        self.checkpoint();
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        m.rentals.remove(&id);
        m.contracts.get_mut(&unit).unwrap().release();
        m.resales = m.resales.saturating_add(1);
        f.households.get_mut(&id).unwrap().cash += proceeds;
        f.outside -= proceeds;
        if id == unit {
            m.deeds.remove(&id);
            m.orders.remove(&id);
            "Home sold. Family remains as tenants."
        } else {
            "Rental sold. Tenants remain."
        }
    }
}

impl City {
    pub fn property_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let mut rows = vec![];
        if let Some(m) = &f.housing {
            let loans = m.contracts.values().filter(|t| t.debt > 0).count();
            let upgrades = m
                .improvements
                .values()
                .map(|&n| usize::from(n))
                .sum::<usize>();
            rows.push(format!(
                "{}   Upgrades {upgrades}",
                if !m.active {
                    "Market paused"
                } else if m.development {
                    "Developing"
                } else {
                    "Projects off"
                }
            ));
            rows.push(format!("Loans {loans} active   {} issued", m.loans));
            rows.push(format!(
                "Rentals {}   Resales {}",
                m.rentals.len(),
                m.resales
            ));
            rows.push(format!("Local rent {} crowns today", m.local_rent));
            rows.push(format!(
                "Repairs {} · Refits {} · Jobs {}",
                m.repairs, m.redeveloped, m.commissions
            ));
            if let Some((&id, t)) = selected
                .filter(|&i| i < SIZE)
                .and_then(|i| m.contracts.get_key_value(&self.root(i)))
            {
                rows.push(format!(
                    "Home {id}  {}  Wear {}/6",
                    if t.owned { "Owner" } else { "Tenant" },
                    m.wear(id)
                ));
                rows.push(format!(
                    "Appeal {}/100   {}",
                    m.rating(id),
                    self.home_name(id)
                ));
                let kin = self.estate_branches(id);
                if !kin.is_empty() {
                    rows.push(format!("Nearby family homes {}", kin.len()));
                }
                if let Some(deed) = m.deeds.get(&id) {
                    rows.push(format!(
                        "Since {} · {} transfers · prestige +{}",
                        deed.since,
                        deed.transfers,
                        m.prestige(id)
                    ));
                }
                if m.historic(id, self.day()) {
                    rows.push("Historic residence · 25+ years".into());
                }
                let p = self.world.plots[&id];
                rows.push(format!(
                    "{}×{} · {} floors · upkeep {}/month",
                    p.width,
                    p.depth,
                    self.home_storeys(id),
                    4 * i64::from(m.grade(id).saturating_sub(2)).pow(2)
                ));
                if m.has_storehouse(id) {
                    rows.push("Repair store · saves 2 cr per repair".into());
                }
                if let Some(&(day, grade)) = m.building_log.get(&id).and_then(|v| v.last()) {
                    rows.push(format!("Day {day} · {}", self.grade_name(id, grade)));
                }
                if let Some(&(day, old, new)) = m.deeds.get(&id).and_then(|d| d.history.last()) {
                    rows.push(format!("Day {day} · #{old} to #{new}"));
                }
                if let Some(end) = m.projects.get(&id) {
                    rows.push(format!(
                        "Building {} · day {end}",
                        self.grade_name(id, m.grade(id) + 1)
                    ));
                }
                rows.push(format!(
                    "Residents {}   Beds {}",
                    self.family(id).0,
                    self.room(id)
                ));
                rows.push(format!(
                    "Value {}   Cash {}",
                    t.price,
                    f.households.get(&id).map_or(0, |a| a.cash)
                ));
                if t.owned {
                    rows.push(format!(
                        "Debt {}   Due {} / day",
                        t.debt,
                        t.payment.min(t.debt)
                    ));
                    rows.push(format!("Late {} / 7   Equity {}", t.late, m.equity(id)));
                    let unit = m.rentals.get(&id).copied().unwrap_or(id);
                    if unit != id {
                        rows.push(format!(
                            "Rental {unit}   {} crowns per day",
                            m.contracts[&unit].rent
                        ));
                    }
                    let target = &m.contracts[&unit];
                    rows.push(format!(
                        "Sale {unit}   Net {} crowns",
                        target.price * 9 / 10 - target.debt
                    ));
                } else {
                    let owner = m
                        .rentals
                        .iter()
                        .find(|(_, u)| **u == id)
                        .map_or("Outside".to_string(), |(i, _)| format!("Home {i}"));
                    rows.push(format!("Landlord   {owner}"));
                    rows.push(format!("Rent {}   Deposit {}", t.rent, (t.price + 3) / 4));
                    if t.cooldown > 0 {
                        rows.push(format!("Rebuy wait {} days", t.cooldown));
                    }
                }
            } else if let Some(id) = selected
                .filter(|&i| i < SIZE)
                .map(|i| self.root(i))
                .filter(|i| m.turnover.contains_key(i))
            {
                let days = m.turnover[&id]
                    .saturating_sub(self.world.ticks)
                    .div_ceil(720);
                rows.push(format!("Home {id}   Vacant"));
                rows.push(if self.district(id).is_none() {
                    "Reconnect the street.".into()
                } else if days > 3 {
                    format!("Boarded   Reopens in {days} d")
                } else {
                    format!("Renovating   {days} d left")
                });
            } else {
                rows.push("Inspect a private home.".into());
            }
        }
        rows.extend(
            [
                "25% down plus reserves",
                "5% loan fee, up to 180 days",
                "7 missed payments force sale",
                "Sell rental before own home",
                "Sales keep tenants in place",
            ]
            .map(String::from),
        );
        rows
    }
}
