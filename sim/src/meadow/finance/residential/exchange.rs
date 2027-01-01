//! A seller accepts a smaller suitable house and the price difference in cash.
use super::*;
impl City {
    pub(super) fn trade_homes(&mut self) {
        let f = &self.world.finance;
        let m = f.housing.as_ref().unwrap();
        let eligible = |i: Id| {
            m.contracts.get(&i).is_some_and(|t| t.owned && t.debt == 0)
                && !m.projects.contains_key(&i)
                && !m.orders.contains_key(&i)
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
            let nights = self.crowding(i).0;
            if acct.cash >= 1000 && (m.grade(i) >= 2 || nights > 30) {
                buyers.push((nights > 30, acct.cash, i));
            }
            if acct.cash < 120 {
                sellers.push(i);
            }
        }
        buyers.sort_unstable();
        for (_, cash, a) in buyers.into_iter().rev().take(16) {
            let size = self.property(a).len();
            let founder = self.dynasty(a).map(|v| v.0);
            let offer = sellers
                .iter()
                .copied()
                .filter_map(|b| {
                    let legacy = founder.is_some_and(|f| m.ancestral.get(&b) == Some(&f));
                    if floor(a) != floor(b)
                        || self.district(a) != self.district(b)
                        || (!legacy && self.property(b).len() <= size)
                        || self.room(a) < self.family(b).0
                        || self.room(b) < self.family(a).0
                        || (!legacy && m.grade(b) + 1 < m.grade(a))
                    {
                        return None;
                    }
                    // Neighbors receive a moving allowance with their offer.
                    let nearby = self
                        .property(a)
                        .into_iter()
                        .any(|i| adjacent(i).any(|j| self.root(j) == b));
                    let price = if nearby { 50 } else { 0 }
                        + (m.contracts[&b].price - m.contracts[&a].price).max(0)
                        + 150;
                    (cash >= price + 600).then_some((!legacy, !nearby, price, b))
                })
                .min();
            if let Some((_, _, price, b)) = offer {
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

impl City {
    // Distressed owner remains a tenant. External buyers guarantee a floor.
    pub(super) fn estate_auction(&mut self, id: Id) {
        let branches = self.owner_families();
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        let reserve = (m.contracts[&id].price * 7 / 10).max(1);
        let held = m.landlords(&branches);
        let winner = m
            .contracts
            .iter()
            .filter_map(|(&i, t)| {
                if i == id
                    || held.get(branches.get(&i)?).copied().unwrap_or(0) >= 2
                    || !t.owned
                    || t.debt > 0
                    || m.rentals.contains_key(&i)
                {
                    return None;
                }
                let cash = f.households.get(&i)?.cash;
                let bid = (cash - 500).min(m.contracts[&id].price);
                (bid >= reserve).then_some((bid, std::cmp::Reverse(i)))
            })
            .max();
        let (price, buyer) = if let Some((bid, std::cmp::Reverse(i))) = winner {
            f.households.get_mut(&i).unwrap().cash -= bid;
            m.rentals.insert(i, id);
            (bid, Some(i))
        } else {
            f.outside -= reserve;
            (reserve, None)
        };
        f.households.get_mut(&id).unwrap().cash += price;
        m.contracts.get_mut(&id).unwrap().release();
        m.deeds.remove(&id);
        m.projects.remove(&id);
        m.orders.remove(&id);
        m.auction = Some((id, buyer, price));
        m.auctions = m.auctions.saturating_add(1);
        m.resales = m.resales.saturating_add(1);
    }
}
