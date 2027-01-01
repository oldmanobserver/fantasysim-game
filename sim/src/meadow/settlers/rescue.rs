//! A stranded family sends a capable member to a reachable, open market.
//! Emergency food policy funds the sale. Stay stranded if any link is missing.
use super::*;
use crate::meadow::{adjacent, river_tile, survey::scout, FoodPolicy, Use};
use std::collections::VecDeque;

impl Camp {
    pub(in crate::meadow) fn advance_in_town(&mut self, city: &mut City) {
        if self.winter.abandoned && self.collect_aid(city) {
            return;
        }
        self.advance_hour(city);
    }
    fn collect_aid(&mut self, city: &mut City) -> bool {
        let hour = (self.hours + 8) % 24;
        let w = &city.world;
        let count = self.people.len() as u32;
        let cost = i64::from(count) * 2;
        if !(8..17).contains(&hour)
            || count == 0
            || count > 22
            || w.economy.relief.policy == FoodPolicy::Local
            || w.finance.available().min(w.finance.cash) < cost
        {
            return false;
        }
        let Some((&who, _)) = self
            .people
            .iter()
            .find(|(_, p)| p.adult() && p.injured_until <= self.hours)
        else {
            return false;
        };
        let shops: BTreeMap<_, _> = w
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| {
                let job = r.job?;
                (r.at == r.next
                    && !r.blocked
                    && !r.shopping
                    && !r.leisure
                    && r.target == Some(job)
                    && city.door(job) == Some(r.at)
                    && city.working_hours(id)?.contains(&city.minute())
                    && w.lots.get(&job)?.kind == Use::Commerce
                    && w.lots.get(&job)?.progress == 6
                    && w.economy.stock.get(&job).copied().unwrap_or(0) >= count
                    && w.finance.firms.contains_key(&job))
                .then_some((r.at, job))
            })
            .collect();
        if shops.is_empty() {
            return false;
        }
        let mut q = VecDeque::from([(self.site, 0)]);
        let mut previous = BTreeMap::new();
        let mut shop = None;
        while let Some((site, depth)) = q.pop_front() {
            if let Some(&market) = shops.get(&site) {
                shop = Some((site, market));
                break;
            }
            if let Some(lot) = w.lots.get(&site) {
                if !matches!(lot.kind, Use::Road | Use::Stone) {
                    continue;
                }
            }
            if depth >= 12 {
                continue;
            }
            for next in adjacent(site) {
                if next == self.site
                    || next >= PLANE
                    || river_tile(next)
                    || previous.contains_key(&next)
                {
                    continue;
                }
                if scout(city, self.site, next, self.calendar_day()).is_some_and(|s| s.slope <= 55)
                {
                    previous.insert(next, site);
                    q.push_back((next, depth + 1));
                }
            }
        }
        let Some((gate, shop)) = shop else {
            return false;
        };
        let w = &mut city.world;
        w.finance.cash -= cost;
        let account = w.finance.firms.get_mut(&shop).unwrap();
        account.cash += cost;
        account.sales += cost;
        *w.economy.stock.get_mut(&shop).unwrap() -= count;
        w.economy.consumed += u64::from(count);
        self.stores.food += count;
        self.winter.rescues += 1;
        self.winter.abandoned = false;
        self.winter.short_days = 0;
        self.field.routes.clear();
        self.record_trip(who, gate, &previous);
        for (&id, p) in &mut self.people {
            p.duty = if id == who {
                Duty::CollectAid
            } else {
                Duty::Rest
            };
        }
        self.hours += 1;
        self.record_duties();
        true
    }
}

#[test]
fn relief_requires_money_open_shop_and_supplies() {
    use crate::meadow::{economy::Resident, Lot};
    let (mut city, mut c) = tests::camp(Scenario::Refugees);
    c.winter.abandoned = true;
    c.winter.short_days = 7;
    let gate = adjacent(c.site).next().unwrap();
    let shop = adjacent(gate).find(|&i| i != c.site).unwrap();
    std::sync::Arc::make_mut(&mut city.network)[gate as usize] = gate;
    let w = &mut city.world;
    w.lots.insert(
        shop,
        Lot {
            kind: Use::Commerce,
            progress: 6,
        },
    );
    w.economy.stock.insert(shop, 6);
    w.economy.starter = 6;
    w.finance.firms.insert(shop, Default::default());
    w.economy.relief.policy = FoodPolicy::Emergency;
    assert!(!c.collect_aid(&mut city));
    city.world.economy.residents.insert(
        7,
        Resident {
            ancestry: 1,
            home: 1,
            job: Some(shop),
            at: gate,
            next: gate,
            shopping: false,
            target: Some(shop),
            blocked: false,
            basket: 0,
            leisure: false,
            leisure_day: 0,
            leisure_visits: 0,
        },
    );
    city.world.ticks = u64::from(city.working_hours(7).unwrap().start.saturating_sub(480)) / 2;
    city.world.finance.cash = 0;
    assert!(!c.collect_aid(&mut city));
    city.world.finance.cash = 14;
    c.advance_in_town(&mut city);
    assert!(!c.winter.abandoned);
    assert_eq!(city.world.finance.cash, 2);
    assert_eq!(city.world.finance.firms[&shop].cash, 12);
    assert_eq!(c.stores.food, 6);
    assert_eq!(c.field.routes[&1], [c.site, gate]);
    assert!(city.world.economy.conserved());
    let c: Camp = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
    assert_eq!(c.winter.rescues, 1);
    assert!(c.valid());
}
