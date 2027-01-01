//! Reconcile a food order with local stocks and shipments already on the road.
//! Work in site order so changing the inspected district cannot change a bid.
use super::*;
use std::collections::{BTreeSet, VecDeque};
impl City {
    /// Trust follows completed exchanges. An overdue note suspends new joint spending.
    pub fn trade_standing(&self, to: u16) -> i32 {
        let Some(p) = &self.province else {
            return 0;
        };
        let from = self.district_number();
        let ledger = &p.state.traffic;
        let shipments = ledger
            .journal
            .iter()
            .filter(|(w, ..)| (w.from, w.to) == (from, to) || (w.to, w.from) == (from, to))
            .count() as i32;
        let default = ledger
            .notes
            .get(&to)
            .is_some_and(|&(lender, _, due)| lender == from && due <= self.region_tick());
        let support = self
            .world
            .crises
            .recovery
            .road_grant
            .is_some_and(|(donor, _, left)| donor == to && left == 0);
        if default {
            -1
        } else {
            shipments + 2 * i32::from(support)
        }
    }
    pub fn road_grant_offer(&self, to: u16) -> Option<(Id, u8)> {
        let from = self.district_number();
        if !self.region_independent() || from == to || self.world.finance.arrears > 0 {
            return None;
        }
        let standing = self.trade_standing(to);
        if standing < 0 || (standing == 0 && from != self.capital_number()) {
            return None;
        }
        let town = self.regional_city(to)?;
        let r = &town.world.crises.recovery;
        if r.road_grant.is_some_and(|(_, _, n)| n > 0)
            || town.world.economy.spares == 0
            || town.world.finance.unlimited
        {
            return None;
        }
        r.sites.iter().find_map(|(&id, &days)| {
            (id < PLANE
                && town.world.lots.get(&id).is_some_and(|l| l.kind.road())
                && self.world.finance.cash >= 4 * i64::from(days))
            .then_some((id, days))
        })
    }
    pub fn fund_road_crew(&mut self, to: u16) -> Result<(), String> {
        let (site, days) = self
            .road_grant_offer(to)
            .ok_or("Need a damaged road, local spare and a funded partner")?;
        let amount = i64::from(days) * 4;
        let from = self.district_number();
        let town = self.province.as_mut().unwrap().others.get_mut(&to).unwrap();
        town.world.economy.spares -= 1;
        town.world.crises.recovery.road_grant = Some((from, site, days));
        town.undo.clear();
        town.redo.clear();
        // The sponsor pays the repair crew directly. The recipient cannot spend the grant twice.
        self.world.finance.cash -= amount;
        self.world.finance.outside += amount;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
    pub(super) fn trade_limit(&self, seller: u16, buyer: u16) -> i64 {
        let Some(p) = &self.province else {
            return 0;
        };
        if p.state.traffic.notes.contains_key(&buyer) {
            return 0;
        }
        p.state
            .traffic
            .receipts
            .get(&buyer)
            .filter(|(w, _, _)| w.from == seller)
            .map_or(0, |(w, _, _)| i64::from(w.units))
    }
    fn settle_notes(&mut self) {
        let now = self.region_tick();
        let mut p = self.province.take().unwrap();
        p.state.traffic.notes.retain(|&buyer, (seller, debt, due)| {
            if now < *due {
                return true;
            }
            let c = if p.state.active == buyer {
                &mut *self
            } else {
                p.others.get_mut(&buyer).unwrap()
            };
            let payment = c.world.finance.cash.max(0).min(*debt);
            if payment == 0 {
                return true;
            }
            c.world.finance.cash -= payment;
            c.world.finance.outside += payment;
            c.undo.clear();
            c.redo.clear();
            let c = if p.state.active == *seller {
                &mut *self
            } else {
                p.others.get_mut(seller).unwrap()
            };
            c.world.finance.cash += payment;
            c.world.finance.outside -= payment;
            c.undo.clear();
            c.redo.clear();
            *debt -= payment;
            *debt > 0
        });
        self.province = Some(p);
    }
    pub(super) fn clear_markets(&mut self) {
        self.settle_notes();
        let mut graph = BTreeMap::<u16, BTreeSet<u16>>::new();
        for (a, _, b, _) in self.regional_links() {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
        for (a, b) in self.regional_water_links() {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
        // Each buyer is processed once. Orders dispatched below only
        // affect that buyer's remaining demand and the seller's stock.
        let mut inbound = BTreeMap::<u16, u64>::new();
        for wagon in self.wagons() {
            *inbound.entry(wagon.to).or_default() += u64::from(wagon.units);
        }
        let mut regions = BTreeMap::<u16, usize>::new();
        let mut markets = Vec::<Vec<u16>>::new();
        let mut surplus = BTreeMap::new();
        for &to in graph.keys() {
            let buyer = self.regional_city(to).unwrap();
            let Some(shop) = terminal(buyer, false) else {
                continue;
            };
            let incoming = inbound.get(&to).copied().unwrap_or_default();
            let target = u64::from(buyer.total.people) * 2;
            let mut need =
                target.saturating_sub(u64::from(buyer.world.economy.stock[&shop]) + incoming);
            if need == 0 {
                continue;
            }
            // Discover each component lazily on its first actual shortage.
            if let std::collections::btree_map::Entry::Vacant(entry) = regions.entry(to) {
                let mut connected = Vec::new();
                entry.insert(markets.len());
                let mut queue = VecDeque::from([to]);
                while let Some(site) = queue.pop_front() {
                    connected.push(site);
                    for &next in &graph[&site] {
                        if regions.insert(next, markets.len()).is_none() {
                            queue.push_back(next);
                        }
                    }
                }
                markets.push(connected);
            }
            let mut bids = Vec::new();
            let mut cheapest = None;
            for &from in &markets[regions[&to]] {
                if from != to && *surplus.entry(from).or_insert_with(|| self.surplus(from)) > 0 {
                    if let Ok((w, path)) = self.quote_from(from, to, self.region_size().unwrap()) {
                        let bid = (w.price * 1000 / w.units, w.due, from);
                        if cheapest.as_ref().is_none_or(|(best, _)| bid < *best) {
                            cheapest = Some((bid, (w, path)));
                        }
                        bids.push(bid);
                    }
                }
            }
            bids.sort_unstable();
            for (_, _, seller) in bids {
                // Each successful bid consumes real stock, available credit and a team.
                // A partial shipment leaves the unmet balance open to other towns.
                // Nothing has changed since quoting the first seller.
                // Later bids must see updated cash, credit and road traffic.
                let demand = need.min(u64::from(LOAD)) as u32;
                let result = if let Some((bid, offer)) = cheapest.take() {
                    debug_assert_eq!(seller, bid.2);
                    self.settle_offer(offer, demand)
                } else {
                    self.fill_order(seller, to, demand)
                };
                if let Ok(order) = result {
                    surplus.remove(&seller);
                    need -= u64::from(order.units);
                    if need == 0 {
                        break;
                    }
                }
            }
        }
    }
    /// Read the same ledgers in active and off-screen settlements.
    pub fn regional_stores(&self, site: u16) -> Option<String> {
        let c = self.regional_city(site)?;
        let e = &c.world.economy;
        let stock: u64 = e.stock.values().map(|&n| u64::from(n)).sum::<u64>()
            + c.world
                .camp
                .as_ref()
                .map_or(0, |x| u64::from(x.stores.food));
        let parts = e.spares;
        let farms = e.production.farms.len();
        let pending = self
            .wagons()
            .iter()
            .filter(|w| w.to == site)
            .map(|w| w.units as usize)
            .sum::<usize>();
        if let Some(&(lender, amount, due)) = self
            .province
            .as_ref()
            .and_then(|p| p.state.traffic.notes.get(&site))
        {
            let status = if self.region_tick() >= due {
                "Overdue"
            } else {
                "Credit"
            };
            return Some(format!(
                "Food {stock} +{pending} / {status} {amount} to #{}",
                lender + 1
            ));
        }
        let camp = c.world.camp.as_ref().map_or(0, |x| x.people.len());
        Some(if camp > 0 {
            format!("Camp {camp}   Food {stock} +{pending} inbound   Tools {parts}")
        } else {
            format!("Farms {farms}   Food {stock} +{pending} inbound   Tools {parts}")
        })
    }
    fn surplus(&self, site: u16) -> u32 {
        let c = self.regional_city(site).unwrap();
        let Some(shop) = terminal(c, true) else {
            return 0;
        };
        c.world.economy.stock[&shop].saturating_sub(c.total.people * 2)
    }
}
#[cfg(test)]
pub(super) fn pair() -> Result<(City, u16, u16), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.found_region(Extent::Village);
    let from = city.district_number();
    let to = from + 1;
    for (site, x, first, last) in [(from, 94, 109, 123), (to, 6, 0, 5)] {
        city.enter_district(site)?;
        let a = tile(x, 46).unwrap();
        city.author(creator::Action::Village, a, a)?;
        city.edit(tile(first, 46).unwrap(), tile(last, 46).unwrap(), Road);
    }
    for _ in 0..150 {
        city.step();
    }
    let seller = city
        .province
        .as_mut()
        .unwrap()
        .others
        .get_mut(&from)
        .unwrap();
    let shop = terminal(seller, true).ok_or("No source")?;
    let e = &mut seller.world.economy;
    *e.stock.get_mut(&shop).unwrap() += 500;
    e.produced += 500;
    let shop = terminal(&city, false).ok_or("No buyer")?;
    let e = &mut city.world.economy;
    e.lost += u64::from(e.stock.insert(shop, 0).unwrap());
    Ok((city, from, to))
}
#[test]
fn regional_stores_live_across_district_switches() -> Result<(), String> {
    let (mut c, from, to) = pair()?;
    let before = c.regional_stores(from).unwrap();
    c.clear_markets();
    let after = c.regional_stores(from).unwrap();
    assert_ne!(before, after);
    assert!(c.regional_stores(to).unwrap().contains("+8 inbound"));
    c.enter_district(from)?;
    c.restore(&c.encode()?)?;
    assert_eq!(c.regional_stores(from).unwrap(), after);
    Ok(())
}
#[test]
fn automatic_order_from_inactive_town() -> Result<(), String> {
    let (mut city, from, to) = pair()?;
    assert!(city.journey_path(from, to).is_some());
    let balance = city.world.finance.cash + city.regional_city(from).unwrap().world.finance.cash;
    city.clear_markets();
    city.clear_markets();
    assert_eq!(city.wagons().len(), 1);
    assert_eq!(
        balance,
        city.world.finance.cash + city.regional_city(from).unwrap().world.finance.cash
    );
    let due = city.wagons()[0].due;
    city.restore(&city.encode()?)?;
    while city.region_tick() < due {
        city.step();
    }
    assert_eq!(city.world.economy.realm_in, u64::from(LOAD));
    assert!(city.rigs()[0].returning);
    let receipt = city.last_delivery(to).unwrap();
    city.enter_district(from)?;
    city.restore(&city.encode()?)?;
    for _ in 0..8 {
        city.step();
    }
    assert_eq!(city.last_delivery(to), Some(receipt));
    assert_eq!(
        city.regional_city(to).unwrap().world.economy.realm_in,
        u64::from(LOAD)
    );
    Ok(())
}

#[test]
fn capital_sponsors_a_blocked_crossing_once() -> Result<(), String> {
    let (mut c, from, to) = pair()?;
    let (_, _, _, road) = c.regional_links()[0];
    c.world.crises.recovery.sites.insert(road, 7);
    c.world.finance.unlimited = false;
    c.world.economy.spares = 1;
    c.rebuild();
    assert!(c.journey_path(from, to).is_none());
    let cash = c.world.finance.cash;
    c.enter_district(from)?;
    let donor = c.world.finance.cash;
    c.fund_road_crew(to)?;
    assert!(c.fund_road_crew(to).is_err());
    assert_eq!(c.world.finance.cash, donor - 28);
    c.enter_district(to)?;
    assert_eq!(c.world.economy.spares, 0);
    for _ in 0..6 {
        c.repair_day();
        assert!(c.journey_path(from, to).is_none());
    }
    c.repair_day();
    assert!(c.journey_path(from, to).is_some());
    assert_eq!(c.trade_standing(from), 2);
    assert_eq!(cash, c.world.finance.cash);
    assert_eq!(c.world.crises.recovery.spent, 28);
    Ok(())
}
#[test]
fn broker_protects_cash_and_collects_repeat_credit() -> Result<(), String> {
    let (mut c, from, to) = pair()?;
    c.world.finance.cash = 7;
    let (partial, _) = c.quote_from(from, to, c.region_size().unwrap())?;
    assert_eq!(partial.units, 3);
    let now = c.region_tick();
    c.province
        .as_mut()
        .unwrap()
        .state
        .traffic
        .receipts
        .insert(to, (partial, now, 0));
    let dispatch = c.dispatch(from, to)?;
    assert_eq!(dispatch.units, 4);
    assert_eq!(c.world.finance.cash, 0);
    let notes = &mut c.province.as_mut().unwrap().state.traffic.notes;
    let due = notes.get_mut(&to).unwrap();
    due.2 = now;
    let balance = due.1;
    c.world.finance.cash = balance;
    let before = c.regional_city(from).unwrap().world.finance.cash;
    c.settle_notes();
    c.settle_notes();
    assert_eq!(
        c.regional_city(from).unwrap().world.finance.cash,
        before + balance
    );
    assert_eq!(c.world.finance.cash, 0);
    Ok(())
}
#[test]
fn small_surplus_preserves_local_reserve_and_sets_partial_price() -> Result<(), String> {
    let (mut c, from, to) = pair()?;
    c.enter_district(from)?;
    let source = terminal(&c, true).unwrap();
    let reserve = 2 * c.total.people;
    let e = &mut c.world.economy;
    e.lost += u64::from(e.stock.insert(source, reserve + 3).unwrap() - reserve - 3);
    let w = c.send_grain(to)?;
    assert_eq!((w.units, w.price), (3, 7));
    assert_eq!(c.world.economy.stock[&source], reserve);
    assert!(c.traffic_lines()[0].contains("3/8"));
    c.restore(&c.encode()?)?;
    while c.region_tick() < w.due {
        c.step();
    }
    assert_eq!(c.regional_city(to).unwrap().world.economy.realm_in, 3);
    Ok(())
}

#[test]
fn two_sellers_share_one_shortage_without_overbooking() -> Result<(), String> {
    let (mut c, west, buyer) = pair()?;
    let north = buyer - 5;
    c.edit(tile(0, 0).unwrap(), tile(0, 46).unwrap(), Road);
    c.enter_district(north)?;
    let a = tile(6, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    c.edit(tile(0, 46).unwrap(), tile(5, 46).unwrap(), Road);
    c.edit(
        tile(0, 46).unwrap(),
        tile(0, i32::from(SIDE) - 1).unwrap(),
        Road,
    );
    for _ in 0..80 {
        c.step();
    }
    for site in [west, north, buyer] {
        c.enter_district(site)?;
        let shop = terminal(&c, site != buyer).ok_or("missing market")?;
        let units = if site == buyer {
            2 * c.total.people - 10
        } else {
            2 * c.total.people + 100
        };
        let e = &mut c.world.economy;
        let old = e.stock.insert(shop, units).unwrap();
        e.produced += u64::from(units.saturating_sub(old));
        e.lost += u64::from(old.saturating_sub(units));
    }
    c.clear_markets();
    c.clear_markets();
    let orders: Vec<_> = c.wagons().iter().filter(|w| w.to == buyer).collect();
    assert_eq!(orders.len(), 2);
    assert_eq!(orders.iter().map(|w| w.units).sum::<u32>(), 10);
    assert_ne!(orders[0].from, orders[1].from);
    c.restore(&c.encode()?)?;
    Ok(())
}
