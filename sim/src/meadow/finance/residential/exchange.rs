//! A seller accepts a smaller suitable house and the price difference in cash.
use super::*;
impl City {
    pub(super) fn trade_homes(&mut self) {
        let f = &self.world.finance;
        let m = f.housing.as_ref().unwrap();
        let eligible = |i: Id| {
            m.contracts.get(&i).is_some_and(|t| t.owned && t.debt == 0)
                && !m.projects.contains_key(&i)
                && !m.rentals.contains_key(&i)
                && m.wear(i) == 0
                && self.district(i).is_some()
                && self.zone_rule(i).mode == 0
                && m.deeds.get(&i).is_some_and(|d| self.day() >= d.since + 90)
        };
        let mut buyers = vec![];
        let mut sellers = vec![];
        for (&i, acct) in &f.households {
            if !eligible(i) {
                continue;
            }
            if acct.cash >= 1000 && m.grade(i) >= 2 {
                buyers.push((acct.cash, i));
            }
            if acct.cash < 120 {
                sellers.push(i);
            }
        }
        buyers.sort_unstable();
        for (cash, a) in buyers.into_iter().rev().take(16) {
            let size = self.property(a).len();
            let offer = sellers
                .iter()
                .copied()
                .filter_map(|b| {
                    if floor(a) != floor(b)
                        || self.district(a) != self.district(b)
                        || self.property(b).len() <= size
                        || self.room(a) < self.family(b).0
                        || self.room(b) < self.family(a).0
                        || m.grade(b) + 1 < m.grade(a)
                    {
                        return None;
                    }
                    let price = (m.contracts[&b].price - m.contracts[&a].price).max(0) + 150;
                    (cash >= price + 600).then_some((price, b))
                })
                .min();
            if let Some((price, b)) = offer {
                self.close_exchange(a, b, price);
                return;
            }
        }
    }
    pub(super) fn close_exchange(&mut self, a: Id, b: Id, price: i64) {
        let day = self.day();
        self.exchange_families(a, b);
        self.world.banking.move_assets(a, b);
        let f = &mut self.world.finance;
        let mut buyer = f.households.remove(&a).unwrap();
        let mut seller = f.households.remove(&b).unwrap();
        buyer.cash -= price;
        seller.cash += price;
        std::mem::swap(&mut buyer.value, &mut seller.value);
        f.households.insert(a, seller);
        f.households.insert(b, buyer);
        let m = f.housing.as_mut().unwrap();
        for id in [a, b] {
            m.deeds.insert(
                id,
                estate::Deed {
                    since: day,
                    ..Default::default()
                },
            );
        }
        m.exchanges = m.exchanges.saturating_add(1);
        m.resales = m.resales.saturating_add(2);
        self.rebuild();
    }
}
