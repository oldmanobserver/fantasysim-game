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
