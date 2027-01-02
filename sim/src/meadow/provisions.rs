//! A snapshot separates carried goods and camp supplies from dinner at home.
use super::*;
use economy::production::Good;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Provisions {
    pub packed: u32,
    pub raw: u32,
    pub prepared: u32,
    pub seed: u64,
    pub feed: u64,
    pub stored: u64,
    pub freight: u64,
    pub baskets: u64,
    pub reserve: u32,
    pub lost: u64,
    pub purchased: u64,
    pub missed: u32,
    pub short_homes: usize,
}
impl City {
    pub fn provision_audit(&self) -> Provisions {
        let e = &self.world.economy;
        let mut p = Provisions {
            stored: e.stock.values().map(|&n| u64::from(n)).sum(),
            freight: e
                .deliveries
                .values()
                .filter(|d| d.picked)
                .map(|d| u64::from(d.cargo))
                .sum(),
            baskets: e.residents.values().map(|r| u64::from(r.basket)).sum(),
            reserve: e.relief.reserve,
            lost: e.lost,
            purchased: e.relief.imported,
            missed: e.relief.missed,
            short_homes: self.short_homes().len(),
            ..Default::default()
        };
        if let Some(c) = &self.world.camp {
            p.packed = c.cargo.food;
            p.raw = c.stores.food;
            p.prepared = c.cooked + c.home.dried;
            p.seed = u64::from(c.stores.seed + c.cargo.seed);
            p.feed = u64::from(c.stores.fodder + c.cargo.fodder);
        }
        for l in e.production.available_lots() {
            match l.good {
                Good::Seed => p.seed += u64::from(l.units),
                Good::Hay => p.feed += u64::from(l.units),
                _ => (),
            }
        }
        p
    }
}
#[test]
fn phase389_meals_in_motion() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut camp = settlers::Camp::new(
        settlers::Scenario::Homesteaders,
        &mut c,
        tile(48, 43).unwrap(),
        1,
    )
    .unwrap();
    camp.cargo.food = 21;
    camp.stores.food = 7;
    camp.cooked = 3;
    c.world.camp = Some(camp);
    let a = c.provision_audit();
    assert_eq!(
        (
            a.packed,
            a.raw,
            a.prepared,
            a.stored,
            a.missed,
            a.short_homes
        ),
        (21, 7, 3, 0, 0, 0)
    );
}

impl City {
    pub(super) fn provision_homes(&mut self, camp: &mut settlers::Camp) {
        // Use only hours outside construction shifts, before normal work or after supper.
        let hour = (self.minute() / 60 + 23) % 24;
        if self.world.works.is_none() || !matches!(hour, 6 | 7 | 18 | 19) {
            return;
        }
        let homes: Vec<_> = self
            .world
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| {
                (self.can_work(id, r.ancestry)
                    && !self.on_duty(id)
                    && !r.shopping
                    && !self.riding(id)
                    && !r.leisure
                    && !r.blocked
                    && r.target.is_none()
                    && !self
                        .working_hours(id)
                        .is_some_and(|s| s.contains(&(hour * 60))))
                .then_some(r.home)
            })
            .collect();
        for home in homes {
            let Some(&have) = self.world.economy.stock.get(&home) else {
                continue;
            };
            let need = (self.family(home).0 * 5).saturating_sub(have);
            let front = self.world.plots.get(&home).map_or(home, |p| p.front);
            // Upper and underground homes reach the surface through their
            // street entrance. Only a finished street can serve as that exit.
            let surface = front % PLANE;
            if front >= PLANE
                && !self
                    .world
                    .lots
                    .get(&surface)
                    .is_some_and(|l| l.kind.road() && l.built())
            {
                continue;
            }
            let n = camp.forage_home(self, surface, need);
            if n > 0 {
                let e = &mut self.world.economy;
                *e.stock.get_mut(&home).unwrap() += n;
                e.produced += u64::from(n);
            }
        }
    }
}
#[test]
fn phase390_each_harvest_debits_the_patch() {
    for roots in [1, 2, 4, 8, 16, 32, 64, 128, 31] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        let site = tile(48, 43).unwrap();
        let mut camp =
            settlers::Camp::new(settlers::Scenario::Homesteaders, &mut city, site, roots).unwrap();
        let mut total = 0;
        for _ in 0..12 {
            total += camp.forage_home(&city, site, 3);
        }
        assert!(total > 0 && total <= 36);
        assert_eq!(total, camp.field.harvested);
        assert_eq!(camp.forage_home(&city, site, 0), 0);
    }
}

impl City {
    /// Fresh vegetables need a fortnight of moist growth. A main harvest
    /// sustains autumn picking. Unheated fields shut down at first frost.
    pub(super) fn field_ready(&self, p: &economy::production::Production, id: Id) -> bool {
        if self.world.works.is_none() {
            return true;
        }
        let since = self.day() - 1;
        p.soil.get(&id).is_some_and(|s| {
            s.year == since / seasons::YEAR
                && (floor(id) == 1 || self.operator(id) == 1 || since % seasons::YEAR < 270)
                && (s.harvested > 0 || (s.planted > 0 && s.water >= 14))
        })
    }
}
#[test]
fn phase391_no_instant_produce() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let site = tile(48, 43).unwrap();
    let mut p = economy::production::Production::default();
    assert!(city.field_ready(&p, site));
    city.begin_frontier(0).unwrap();
    assert!(!city.field_ready(&p, site));
    p.soil.insert(
        site,
        economy::production::Soil {
            planted: 1,
            water: 13,
            ..Default::default()
        },
    );
    assert!(!city.field_ready(&p, site));
    p.soil.get_mut(&site).unwrap().water += 1;
    assert!(city.field_ready(&p, site));
}

impl City {
    /// Surface a broken connection only when no stocked market is local.
    pub fn unreachable_meals(&self, home: Id) -> u64 {
        let net = self.district(home);
        let mut remote = 0;
        for (&site, &n) in &self.world.economy.stock {
            if n == 0
                || self
                    .world
                    .lots
                    .get(&site)
                    .is_none_or(|l| l.kind != Commerce || !l.built())
            {
                continue;
            }
            if net.is_some() && self.district(site) == net {
                return 0;
            }
            remote += u64::from(n);
        }
        remote
    }
}

impl City {
    pub fn provision_forecast(&self) -> String {
        let show = |n: Option<u32>| n.map_or_else(|| "-".into(), |n| n.to_string());
        if let Some(camp) = self.world.camp.as_ref().filter(|c| !c.people.is_empty()) {
            let (food, heat, hay) = camp.winter_days();
            return format!(
                "Camp days / food {} heat {} hay {}",
                show(food),
                show(heat),
                show(hay)
            );
        }
        let e = &self.world.economy;
        let food = e
            .residents
            .values()
            .map(|r| r.home)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|h| {
                let count = self.family(h).0;
                let meals = e
                    .stock
                    .get(&h)
                    .copied()
                    .unwrap_or_default()
                    .checked_div(count)?;
                Some((u64::from(meals) * food::MEAL_INTERVAL / 720) as u32)
            })
            .min();
        let hay = e
            .production
            .herds
            .keys()
            .filter_map(|&site| e.production.feed_days(site))
            .min();
        format!("Fewest days / home {} hay {}", show(food), show(hay))
    }
}
#[test]
fn phase395_ready_stock_only() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut c = settlers::Camp::new(
        settlers::Scenario::Homesteaders,
        &mut city,
        tile(48, 43).unwrap(),
        1,
    )
    .unwrap();
    c.stores.food = 12;
    c.stores.fuel = 9;
    c.stores.horses = 1;
    c.stores.livestock = 1;
    c.stores.fodder = 7;
    assert_eq!(c.winter_days(), (Some(2), Some(2), Some(3)));
    c.stores.food = 0;
    assert_eq!(c.winter_days().0, Some(0));
}

#[test]
fn phase396_first_winter_balance() -> Result<(), String> {
    use settlers::{Camp, Scenario, Stores};
    fn stock(c: &Camp) -> u32 {
        c.stores.food
            + c.cargo.food
            + c.cooked
            + c.home.dried
            + c.village.grain.values().sum::<u32>()
            + c.stores.seed
            + c.cargo.seed
            + c.home.planted
    }
    for scenario in [
        Scenario::Wilderness,
        Scenario::Merchants,
        Scenario::Sponsored,
    ] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        let site = tile(48, 43).unwrap();
        let mut c = if scenario == Scenario::Sponsored {
            let mut donor = Camp::new(Scenario::Homesteaders, &mut city, site, 1)?;
            donor.stores = std::mem::take(&mut donor.cargo);
            let before = stock(&donor);
            let away = donor.split(
                1,
                site + 1,
                Stores {
                    food: 24,
                    seed: 3,
                    tools: 1,
                    ..Default::default()
                },
            )?;
            assert_eq!(stock(&donor) + stock(&away), before);
            away
        } else {
            Camp::new(scenario, &mut city, site, 1)?
        };
        let ids: Vec<_> = c.people.keys().copied().collect();
        let opening = stock(&c);
        let mut eaten = 0;
        let mut sown = 0;
        for day in 1..=361 {
            for _ in 0..24 {
                let dawn = (c.hours + 8) % 24 == 5 && !c.winter.abandoned;
                let planted = c.home.planted;
                c.advance_hour(&city);
                if dawn {
                    eaten += c.people.len() as u32 - c.hungry;
                }
                if planted > 0 && c.people.values().any(|p| p.duty == settlers::Duty::Reap) {
                    sown += planted;
                }
            }
            assert_eq!(
                opening + c.field.harvested + c.home.harvest,
                stock(&c) + eaten + sown + c.field.spoiled,
                "{scenario:?} day {day}"
            );
            assert!(ids.iter().all(|id| c.people.contains_key(id)));
            if day == 270 {
                let json = serde_json::to_vec(&c).unwrap();
                c = serde_json::from_slice(&json).unwrap();
            }
        }
        assert_eq!(c.calendar_day(), 362);
        eprintln!(
            "{scenario:?}: {eaten} eaten, {} spoiled, {} cold nights, {} animals lost, stranded {}",
            c.field.spoiled, c.winter.cold_nights, c.winter.animals_lost, c.winter.abandoned
        );
    }
    Ok(())
}
