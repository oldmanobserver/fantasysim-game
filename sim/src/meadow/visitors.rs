//! Regional guests book a bed or make a day trip on the same road network.
//! An admission is already in cash. Only outside money is credited here.
use super::*;

#[derive(Default)]
pub(super) struct Guests {
    pub sponsors: i64,
    pub fees: i64,
    pub sales: BTreeMap<Id, i64>,
}
impl City {
    pub(super) fn visitor_orders(&self, day: u64) -> Guests {
        let w = &self.world;
        let mut orders = Guests::default();
        if w.trade.closed || w.society.embargo() {
            return orders;
        }
        let mut markets = BTreeMap::<Id, Vec<(Id, bool)>>::new();
        let mut demand = BTreeMap::<Id, u32>::new();
        for (&id, s) in &w.services.sites {
            if s.staff == 0 || s.served == 0 {
                continue;
            }
            let Some(net) = s
                .road
                .map(|r| self.network[r as usize])
                .filter(|&n| n != SIZE)
            else {
                continue;
            };
            use services::Kind::*;
            let guests = if s.kind.is_sport() {
                let Some((crowd, sponsor, away)) = w.economy.life.event_result(id, day) else {
                    continue;
                };
                orders.sponsors += sponsor;
                crowd / if away { 2 } else { 4 }
            } else {
                match s.kind {
                    Temple | Academy | University | Library | Exchange | Merchants | Cathedral
                    | Archive => s.served.min(100) / 12,
                    _ => 0,
                }
            };
            *demand.entry(net).or_default() += guests;
        }
        if demand.values().all(|&n| n == 0) {
            return orders;
        }
        let sellers = w
            .economy
            .residents
            .values()
            .filter(|r| !r.blocked)
            .filter_map(|r| r.job)
            .collect::<std::collections::BTreeSet<_>>();
        for (&id, l) in &w.lots {
            if l.kind != Commerce
                || !l.built()
                || !w.society.open(id)
                || !w.enterprises.open(id)
                || !sellers.contains(&id)
            {
                continue;
            }
            if let Some(net) = self.district(id).filter(|n| demand.contains_key(n)) {
                markets
                    .entry(net)
                    .or_default()
                    .push((id, venues::kind(id) == "Inn"));
            }
        }
        for (net, shops) in markets {
            let pop = self.districts.get(&net).map_or(0, |d| d.people);
            let beds = shops.iter().filter(|s| s.1).count() as u32 * 8;
            let arrivals = demand[&net].min(pop / 8).min(4 * shops.len() as u32 + beds);
            for i in 0..arrivals {
                let (shop, inn) = shops[(day as usize + i as usize) % shops.len()];
                *orders.sales.entry(shop).or_default() += if inn { 8 } else { 4 };
                orders.fees += 1;
            }
        }
        orders
    }
}

impl City {
    /// Spread guests across separate half-hour calls. The daily ledger is
    /// authoritative, so re-entering a shop never books another sale.
    pub fn regional_call(&self, site: Id) -> Option<(usize, u16)> {
        let n = self
            .world
            .finance
            .firms
            .get(&site)?
            .guest_count
            .clamp(0, 12) as u16;
        if n == 0
            || !self
                .world
                .lots
                .get(&site)
                .is_some_and(|l| l.kind == Commerce && l.built())
            || !self.world.society.open(site)
            || !self.world.enterprises.open(site)
            || self.district(site).is_none()
        {
            return None;
        }
        let elapsed = self.minute().checked_sub(600)?;
        let interval = 600 / n;
        let index = elapsed / interval;
        if index >= n || elapsed % interval >= 30 {
            return None;
        }
        let profile = ((self.day().wrapping_add(u64::from(site)) + u64::from(index)) % 8) as usize;
        Some((profile, elapsed % interval))
    }
}
