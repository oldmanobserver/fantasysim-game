//! Standing orders cover the next meal through local markets. A household
//! still has to collect its purchase and get back to its own door.
use super::*;
use economy::Economy;
pub const MEAL_INTERVAL: u64 = 96;
const PRICE: i64 = 2;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoodPolicy {
    #[default]
    Local,
    SafetyNet,
    Emergency,
}
impl FoodPolicy {
    pub fn cap(self) -> u32 {
        match self {
            Self::Local => 0,
            Self::SafetyNet => 24,
            Self::Emergency => 96,
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub policy: FoodPolicy,
    pub missed: u32,
    pub reserve: u32,
    pub issued: u64,
    pub saving: bool,
    // Keep addresses even after restocking or demolition, until a new shortage.
    pub last_shortage: BTreeMap<Id, u32>,
    pub shortage_tick: u64,
    pub ordered: u32,
    pub imported: u64,
    pub paid: i64,
    pub(super) unposted: i64,
}
impl Relief {
    pub(super) fn valid(&self, ticks: u64) -> bool {
        let total = self
            .last_shortage
            .values()
            .map(|&n| u64::from(n))
            .sum::<u64>();
        self.reserve <= 192
            && self.issued <= ticks.saturating_mul(192)
            && self.shortage_tick <= ticks
            && self.shortage_tick.is_multiple_of(MEAL_INTERVAL)
            && (self.shortage_tick == 0) == self.last_shortage.is_empty()
            && self.last_shortage.iter().all(|(&h, &n)| h < SIZE && n > 0)
            && total <= u64::from(SIZE) * 6
            && u64::from(self.missed)
                == if self.shortage_tick == ticks / MEAL_INTERVAL * MEAL_INTERVAL {
                    total
                } else {
                    0
                }
            && self.missed <= u32::from(SIZE) * 6
            && self.ordered <= 96
            && u64::from(self.ordered) <= self.imported
            && self.imported <= (ticks / MEAL_INTERVAL).saturating_mul(96)
            && self.imported < i64::MAX as u64 / 4
            && (0..=self.imported as i64 * PRICE).contains(&self.paid)
            && (0..=self.paid.min(1_000_000)).contains(&self.unposted)
    }
}
impl City {
    pub(super) fn order_food(
        &mut self,
        e: &mut Economy,
        heads: &BTreeMap<Id, u64>,
        markets: &BTreeMap<Id, Vec<Id>>,
    ) {
        let r = &mut e.relief;
        r.ordered = 0;
        let f = &mut self.world.finance;
        let limit = i64::from(r.policy.cap()).min(f.available() / PRICE).max(0) as u32;
        if limit == 0 {
            return;
        }
        let mut demand = BTreeMap::<Id, u32>::new();
        for (&home, head) in heads {
            if let Some(net) = self.district(home) {
                let held = e.stock[&home]
                    + if self.on_duty(*head) {
                        0
                    } else {
                        e.residents[head].basket
                    };
                *demand.entry(net).or_default() += self.family(home).0.saturating_sub(held);
            }
        }
        let mut queues = VecDeque::new();
        for (net, shops) in markets {
            let mut gap = demand.get(net).copied().unwrap_or_default();
            for shop in shops {
                gap = gap.saturating_sub(e.stock.get(shop).copied().unwrap_or_default());
            }
            if gap > 0 {
                queues.push_back((shops[0], gap));
            }
        }
        // Rotate first call on a small budget between districts.
        if !queues.is_empty() {
            queues.rotate_left(((self.world.ticks / MEAL_INTERVAL) % queues.len() as u64) as usize);
        }
        while r.ordered < limit {
            let Some((shop, n)) = queues.pop_front() else {
                break;
            };
            *e.stock.entry(shop).or_default() += 1;
            r.ordered += 1;
            if n > 1 {
                queues.push_back((shop, n - 1));
            }
        }
        r.imported += u64::from(r.ordered);
        if !self.world.finance.unlimited {
            let cost = i64::from(r.ordered) * PRICE;
            self.world.finance.cash -= cost;
            self.world.finance.outside += cost;
            r.paid += cost;
            r.unposted += cost;
        }
    }

    pub fn short_homes(&self) -> Vec<Id> {
        self.world
            .plots
            .keys()
            .copied()
            .filter(|&h| self.world.lots[&h].kind == Homes && self.hungry(h))
            .collect()
    }

    fn local_farm_food(&self, home: Id) -> bool {
        let Some(net) = self.district(home) else {
            return false;
        };
        let e = &self.world.economy;
        e.residents.values().filter_map(|r| r.job).any(|site| {
            self.world.lots[&site].kind == Farms
                && self.district(site) == Some(net)
                && economy::nearby_farm(
                    self.world.plots[&home].front,
                    self.world.plots[&site].front,
                )
                && economy::farm_gate::available(&e.stock, &e.deliveries, site) > 0
        })
    }

    pub fn food_status(&self, h: Id) -> String {
        let e = &self.world.economy;
        let Some((_, head)) = e
            .residents
            .iter()
            .filter(|(_, r)| r.home == h)
            .min_by_key(|(id, r)| (self.on_duty(**id), !r.shopping))
        else {
            return "Select an occupied home".into();
        };
        if !self.hungry(h) {
            return "Ready for the next meal".into();
        }
        if self.world.works.is_some() && head.basket == 0 && !head.blocked {
            if head.shopping
                && head
                    .target
                    .is_some_and(|id| self.world.lots.get(&id).is_some_and(|l| l.kind == Farms))
            {
                return "Collecting at the farm".into();
            }
            if !head.shopping && self.local_farm_food(h) {
                return "Food available at a nearby farm".into();
            }
        }
        if floor(h) == 0 && !head.shopping && head.basket == 0 {
            let meals = self.unreachable_meals(h);
            if meals > 0 {
                return format!("{meals} meals beyond reach / link roads");
            }
        }
        if head.blocked {
            return "Shopper stuck - restore route".into();
        }
        if head.basket > 0 {
            return format!("Bringing home {} meals", head.basket);
        }
        let Some(net) = self.district(h) else {
            return "Reconnect the home by road".into();
        };
        let mut market = false;
        let mut farm = false;
        let mut freight = std::collections::BTreeSet::new();
        for job in e.residents.values().filter_map(|r| r.job) {
            if self.district(job) == Some(net) && self.world.lots[&job].kind == Commerce {
                market = true;
                if let Some(d) = self.freight_district(job) {
                    freight.insert(d);
                }
                if e.stock.get(&job).copied().unwrap_or_default() > 0 {
                    return if head.shopping {
                        "Going to market"
                    } else {
                        "Stock ready for collection"
                    }
                    .into();
                }
            }
        }
        if market {
            let inbound: u32 = e
                .deliveries
                .values()
                .filter(|d| {
                    !d.blocked && self.district(d.market) == Some(net) && self.staffed(d.market)
                })
                .map(|d| d.cargo)
                .sum();
            if inbound > 0 {
                return format!("Market carts due   {inbound} meals");
            }
            for job in e.residents.values().filter_map(|r| r.job) {
                if self.world.lots[&job].kind == Farms {
                    farm = true;
                    if self
                        .freight_district(job)
                        .is_some_and(|d| freight.contains(&d))
                    {
                        return "Market empty - check farms".into();
                    }
                }
            }
            // Losing the route can also remove the last worker. Check built
            // farms independently so the hint survives that loss of staffing.
            for (&id, lot) in &self.world.lots {
                if lot.kind == Farms && lot.built() {
                    farm = true;
                    if self
                        .freight_district(id)
                        .is_some_and(|d| freight.contains(&d))
                    {
                        return "Check farm staff and roads".into();
                    }
                }
            }
            if farm {
                return "Check freight lifts or roads".into();
            }
            "Market empty - check farms"
        } else if self.world.works.is_some() {
            "Check nearby farm stock or add a shop"
        } else {
            "Need a staffed local market"
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn food_zones_expand_after_missed_meals() {
        let mut c = City::new(46, [36, 12, 16, 250, 100]);
        for (k, x, z, a, b) in [
            (Road, 2, 6, 110, 6),
            (Homes, 2, 7, 47, 9),
            (Farms, 75, 2, 108, 5),
            (Commerce, 75, 7, 108, 9),
        ] {
            assert!(c.edit(tile(x, z).unwrap(), tile(a, b).unwrap(), k) > 0);
        }
        for _ in 0..960 {
            c.step();
            if c.world.economy.relief.missed > 0 && c.total.open[..2] == c.total.staffed[..2] {
                break;
            }
        }
        assert!(c.world.economy.relief.missed > 0);
        let target = [c.total.people.div_ceil(36), c.total.people.div_ceil(12)];
        let before = [c.total.staffed[0], c.total.staffed[1]];
        assert!((0..2).all(|i| before[i] >= target[i]));
        assert!(c.districts.values().any(|d| d.food_gap));
        // A separate road network cannot claim the shortage.
        c.edit(tile(2, 16).unwrap(), tile(22, 16).unwrap(), Road);
        c.edit(tile(2, 13).unwrap(), tile(9, 15).unwrap(), Farms);
        c.edit(tile(10, 13).unwrap(), tile(18, 15).unwrap(), Commerce);
        // Newly painted frontage by the homes can respond immediately.
        c.edit(tile(2, 2).unwrap(), tile(9, 5).unwrap(), Farms);
        c.edit(tile(10, 2).unwrap(), tile(18, 5).unwrap(), Commerce);
        assert_eq!(c.total.open[..2], before);
        for _ in 0..96 {
            c.step();
        }
        assert!((0..2).all(|i| c.total.open[i] > before[i]));
        let isolated = c.network[tile(2, 16).unwrap() as usize];
        assert!(!c.districts[&isolated].food_gap);
        assert!(c
            .world
            .plots
            .keys()
            .any(|&i| i / SIDE == 5 && i % SIDE < 19));
    }
    fn village() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for (k, x, z, a, b) in [
            (Road, 1, 5, 24, 5),
            (Homes, 1, 6, 12, 8),
            (Commerce, 14, 3, 15, 4),
        ] {
            c.edit(tile(x, z).unwrap(), tile(a, b).unwrap(), k);
        }
        for _ in 0..95 {
            c.step();
        }
        c
    }
    #[test]
    fn food_shopper_replaced_during_recovery() {
        let mut c = village();
        c.world.economy.relief.policy = FoodPolicy::Emergency;
        let id = *c
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| c.family(r.home).0 > 1)
            .unwrap()
            .0;
        c.world.wilds.militia.wounded.insert(id, 500);
        c.sync_economy();
        let home = c.world.economy.residents[&id].home;
        assert!(c.family(home).0 > 1);
        c.step();
        assert!(c
            .world
            .economy
            .residents
            .iter()
            .any(|(&i, r)| i != id && r.home == home && r.shopping));
        for _ in 0..90 {
            c.step();
        }
        assert!(!c.hungry(home));
        assert!(c.world.economy.conserved());
    }
    #[test]
    fn orders_reach_people_through_shoppers() {
        let mut c = village();
        let mut local = c.clone();
        let cash = c.world.finance.cash;
        c.world.economy.relief.policy = FoodPolicy::Emergency;
        c.step();
        let r = &c.world.economy.relief;
        assert!(r.ordered > 0);
        assert_eq!(r.paid, cash - c.world.finance.cash);
        assert_eq!(r.missed, 0);
        assert!(!c.short_homes().is_empty());
        let mut restored = village();
        restored.restore(&c.encode().unwrap()).unwrap();
        for _ in 0..96 {
            c.step();
            restored.step();
            local.step();
        }
        local.step();
        assert_eq!(c.encode(), restored.encode());
        assert!(local.world.economy.relief.missed > 0);
        assert_eq!(c.world.economy.relief.missed, 0);
        assert!(c.world.economy.conserved() && c.valid_finance());
        for _ in 0..288 {
            c.step();
        }
        assert_eq!(c.world.economy.relief.unposted, 0);
        assert!(c.valid_finance());
    }
    #[test]
    fn phase394_market_across_a_broken_road() {
        let mut c = village();
        let home = *c
            .world
            .economy
            .residents
            .values()
            .map(|r| &r.home)
            .min()
            .unwrap();
        let shop = c
            .world
            .plots
            .keys()
            .copied()
            .find(|s| c.world.lots[s].kind == Commerce)
            .unwrap();
        *c.world.economy.stock.entry(shop).or_default() += 32;
        c.world.economy.produced += 32;
        let road = tile(13, 5).unwrap();
        assert_eq!(c.unreachable_meals(home), 0);
        c.edit(road, road, Erase);
        c.step();
        assert!(c.unreachable_meals(home) >= 32);
        c.edit(road, road, Road);
        assert!(c.hungry(home));
        for _ in 0..96 {
            c.step();
        }
        assert_eq!(c.unreachable_meals(home), 0);
        assert!(c.world.economy.conserved());
    }
    #[test]
    fn funds_routes_and_pause_limit_orders() {
        let mut c = village();
        c.world.economy.relief.policy = FoodPolicy::SafetyNet;
        let mut cut = c.clone();
        let road = tile(13, 5).unwrap();
        cut.edit(road, road, Erase);
        cut.step();
        assert_eq!(cut.world.economy.relief.ordered, 0);
        assert!(c.finance_charge(c.world.finance.cash - 5));
        c.step();
        assert_eq!(c.world.economy.relief.ordered, 2);
        assert_eq!(c.world.finance.cash, 1);
        c.sync_economy();
        assert_eq!(c.world.economy.relief.imported, 2);
        for _ in 0..96 {
            c.step();
        }
        assert_eq!(c.world.economy.relief.ordered, 0);
    }
}

impl Economy {
    pub(super) fn ration(&mut self, need: u32) -> u32 {
        let n = self.relief.reserve.min(need);
        self.relief.reserve -= n;
        self.relief.issued += u64::from(n);
        self.consumed += u64::from(n);
        n
    }
}
impl City {
    pub(super) fn reserve_day(&mut self) {
        let w = &mut self.world;
        let e = &mut w.economy;
        if !e.relief.saving || e.relief.missed > 0 || w.crises.drought_rate().is_some() {
            return;
        }
        let granary = w
            .services
            .sites
            .values()
            .any(|s| s.kind == services::Kind::Granary && s.served > 0);
        let cap: u32 = if granary { 192 } else { 96 };
        let mut room = cap
            .saturating_sub(e.relief.reserve)
            .min(if granary { 12 } else { 6 });
        for (&id, n) in &mut e.stock {
            if room == 0 {
                break;
            }
            if *n <= 72 || w.lots[&id].kind != Farms {
                continue;
            }
            let promised = e
                .deliveries
                .get(&id)
                .filter(|d| !d.picked)
                .map_or(0, |d| d.cargo);
            let take = room.min(n.saturating_sub(72 + promised));
            *n -= take;
            e.relief.reserve += take;
            room -= take;
        }
    }
}

#[test]
fn refuge_grain_is_finite_and_conserved() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 * 4 {
        c.step();
    }
    let e = &mut c.world.economy;
    let farm = *e
        .stock
        .keys()
        .find(|id| c.world.lots[id].kind == Farms)
        .unwrap();
    let n = e.stock.get_mut(&farm).unwrap();
    *n += 200;
    e.produced += 200;
    e.relief.saving = true;
    e.relief.missed = 0;
    c.reserve_day();
    assert_eq!(c.world.economy.relief.reserve, 6);
    assert!(c.world.economy.conserved());
    let e = &mut c.world.economy;
    assert_eq!(e.ration(8), 6);
    assert_eq!(e.ration(1), 0);
    assert!(e.conserved());
    Ok(())
}
