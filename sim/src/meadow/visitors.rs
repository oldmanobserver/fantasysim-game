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
        let mut markets = BTreeMap::<Id, Vec<(Id, u32)>>::new();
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
                // Each booking buys a night at an inn, or a daytime
                // appointment at a shop. Never sell the same bed twice.
                let slots = if venues::kind(id) == "Inn" {
                    self.guest_beds(id)
                } else {
                    let front = self.dining_seats(id).max(1);
                    // Four sittings, at most twenty half-hour calls in a day.
                    (4 * front).min(20)
                };
                markets.entry(net).or_default().push((id, slots));
            }
        }
        for (net, shops) in markets {
            let pop = self.districts.get(&net).map_or(0, |d| d.people);
            orders.reserve(day, &shops, demand[&net].min(pop / 8));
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
            .clamp(0, 20) as u16;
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

impl Guests {
    /// Rotate first refusal between addresses on successive days.
    fn reserve(&mut self, day: u64, shops: &[(Id, u32)], mut left: u32) {
        for round in 0..shops.iter().map(|&(_, n)| n).max().unwrap_or(0) {
            for &(shop, slots) in shops
                .iter()
                .cycle()
                .skip(day as usize % shops.len())
                .take(shops.len())
            {
                if left == 0 {
                    break;
                }
                if slots <= round {
                    continue;
                }
                *self.sales.entry(shop).or_default() +=
                    if venues::kind(shop) == "Inn" { 8 } else { 4 };
                self.fees += 1;
                left -= 1;
            }
            if left == 0 {
                break;
            }
        }
    }
}
#[test]
fn fully_booked_inns_release_the_remaining_calls_to_other_addresses() {
    let inn = (0..40).find(|&i| venues::kind(i) == "Inn").unwrap();
    let shop = (0..40).find(|&i| venues::kind(i) == "Restaurant").unwrap();
    let markets = [(inn, 1), (shop, 4)];
    let mut g = Guests::default();
    g.reserve(0, &markets, 20);
    assert_eq!(g.sales[&inn], 8);
    assert_eq!(g.sales[&shop], 16);
    assert_eq!(g.fees, 5);
    let mut scarce = Guests::default();
    scarce.reserve(1, &markets, 1);
    assert_eq!(scarce.sales[&shop], 4);
    assert!(!scarce.sales.contains_key(&inn));
}
