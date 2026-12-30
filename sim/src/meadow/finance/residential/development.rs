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
    fn release(&mut self) {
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
    pub(super) fn invest(&mut self, accounts: &mut BTreeMap<Id, Account>, outside: &mut i64) {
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
        for ((std::cmp::Reverse(cash), buyer), (price, unit)) in buyers.into_iter().zip(units) {
            if cash < price + 500 {
                break;
            }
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
            "Home sold. Family remains as tenants."
        } else {
            "Rental sold. Tenants remain."
        }
    }
}
