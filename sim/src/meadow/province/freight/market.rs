//! Reconcile a food order with local stocks and shipments already on the road.
//! Work in site order so changing the inspected district cannot change a bid.
use super::*;
use std::collections::{BTreeSet, VecDeque};
impl City {
    pub(super) fn clear_markets(&mut self) {
        let mut graph = BTreeMap::<u16, BTreeSet<u16>>::new();
        for (a, _, b, _) in self.regional_links() {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
        for (a, b) in self.regional_water_links() {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
        for &to in graph.keys() {
            let buyer = self.regional_city(to).unwrap();
            let Some(shop) = terminal(buyer, false) else {
                continue;
            };
            let incoming = self
                .wagons()
                .iter()
                .filter(|w| w.to == to)
                .map(|w| u64::from(w.units))
                .sum::<u64>();
            let target = u64::from(buyer.total.people) * 2;
            if u64::from(buyer.world.economy.stock[&shop]) + incoming >= target {
                continue;
            }
            let mut seen = BTreeSet::from([to]);
            let mut queue = VecDeque::from([to]);
            while let Some(from) = queue.pop_front() {
                if from != to && self.surplus(from) > 0 && self.dispatch(from, to).is_ok() {
                    break;
                }
                for &site in &graph[&from] {
                    if seen.insert(site) {
                        queue.push_back(site);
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
