//! Live midnight settlement with outside builders and landlords.
use super::*;
mod chronicle;
mod development;
mod dynasty;
mod estate;
mod exchange;
mod house_walk;
mod neighborhoods;
mod sites;
mod tastes;
mod urban;
mod vertical;
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HousingMarket {
    pub active: bool,
    #[serde(default)]
    pub development: bool,
    #[serde(default)]
    wear: BTreeMap<Id, u8>,
    #[serde(default)]
    pub redeveloped: u64,
    #[serde(default)]
    pub repairs: u64,
    #[serde(default)]
    pub loans: u64,
    #[serde(default)]
    pub resales: u64,
    #[serde(default)]
    rentals: BTreeMap<Id, Id>,
    #[serde(default)]
    pub investments: u64,
    #[serde(default)]
    lodgings: std::collections::BTreeSet<Id>,
    #[serde(default)]
    building_log: BTreeMap<Id, Vec<(u64, u8)>>,
    #[serde(default)]
    commissions: u64,
    #[serde(default)]
    deeds: BTreeMap<Id, estate::Deed>,
    #[serde(default)]
    features: BTreeMap<Id, u8>,
    #[serde(default)]
    contest: Option<(Id, Id, i64)>,
    #[serde(default)]
    auction: Option<(Id, Option<Id>, i64)>,
    #[serde(default)]
    pub auctions: u64,
    #[serde(default)]
    pub exchanges: u64,
    #[serde(default)]
    orders: BTreeMap<Id, (u64, Id, Plot, u8, i64)>,
    #[serde(default)]
    pub relocations: u64,
    #[serde(default)]
    ancestral: BTreeMap<Id, u64>,
    #[serde(default)]
    chronicles: BTreeMap<u64, chronicle::Record>,
    #[serde(default)]
    lost: std::collections::BTreeSet<Id>,
    #[serde(default)]
    projects: BTreeMap<Id, u64>,
    #[serde(default)]
    improvements: BTreeMap<Id, u8>,
    #[serde(default)]
    ratings: BTreeMap<Id, u8>,
    #[serde(default)]
    pub local_rent: i64,
    pub affordable: bool,
    contracts: BTreeMap<Id, Tenure>,
    pub purchases: u64,
    #[serde(default)]
    pub evictions: u64,
    #[serde(default)]
    turnover: BTreeMap<Id, u64>,
    #[serde(default)]
    pub unfunded: u64,
    pub subsidy: i64,
    pub rents: i64,
}
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tenure {
    owned: bool,
    #[serde(default)]
    debt: i64,
    #[serde(default)]
    payment: i64,
    #[serde(default)]
    late: u8,
    #[serde(default)]
    cooldown: u8,
    rent: i64,
    price: i64,
    missed: u8,
}
impl HousingMarket {
    pub(in crate::meadow) fn ordered_cells(&self) -> impl Iterator<Item = Id> + '_ {
        self.orders
            .values()
            .flat_map(|&(_, site, p, _, _)| p.cells(site))
    }

    pub(in crate::meadow) fn remove(&mut self, id: Id) {
        self.orders.remove(&id);
        self.rentals.remove(&id);
        self.rentals.retain(|_, unit| *unit != id);
        self.wear.remove(&id);
        self.deeds.remove(&id);
        self.contracts.remove(&id);
        self.turnover.remove(&id);
    }
    pub(in crate::meadow) fn unavailable(&self, id: Id, tick: u64) -> bool {
        self.turnover.get(&id).is_some_and(|until| tick < *until)
    }
    pub(in crate::meadow) fn pressure(&self, id: Id) -> u32 {
        if !self.active {
            return 0;
        }
        self.contracts
            .get(&id)
            .map_or(0, |t| u32::from(t.missed) * 4)
    }
    pub(in crate::meadow) fn equity(&self, id: Id) -> i64 {
        self.contracts
            .get(&id)
            .filter(|t| t.owned)
            .map_or(0, |t| (t.price - t.debt).max(0))
            + self
                .rentals
                .get(&id)
                .and_then(|i| self.contracts.get(i))
                .map_or(0, |t| t.price)
    }
    pub fn asking_rent(&self) -> Option<i64> {
        let count = self.contracts.len() as i64;
        self.contracts
            .values()
            .map(|t| t.rent)
            .sum::<i64>()
            .checked_div(count)
    }
    pub(super) fn owns(&self, id: Id) -> bool {
        self.contracts.get(&id).is_some_and(|t| t.owned)
    }
}
impl City {
    pub fn living_cost(&self) -> Option<u32> {
        let f = &self.world.finance;
        let m = f.housing.as_ref().filter(|m| m.active)?;
        Some((m.asking_rent()? + f.price) as u32)
    }
    pub fn residential_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let Some(m) = &f.housing else {
            return vec![
                "Private housing is off.".into(),
                "Start to settle at midnight.".into(),
                "Rent reflects local services,".into(),
                "crowding and basket prices.".into(),
                "Savers can buy their home.".into(),
                "Owners stop paying rent.".into(),
                "Seven missed rents displace".into(),
                "a family for rehousing.".into(),
                "Rent aid helps poor tenants.".into(),
                "Ground leases stay separate.".into(),
            ];
        };
        let owners = m.contracts.values().filter(|t| t.owned).count();
        let risk = m.contracts.values().filter(|t| t.missed > 0).count();
        let mut rows = vec![
            format!(
                "{}   Rent aid {}",
                if m.active { "Live" } else { "Paused" },
                if m.affordable { "on" } else { "off" }
            ),
            format!("Owners {owners}   Renters {}", m.contracts.len() - owners),
            format!("Purchases {}   At risk {risk}", m.purchases),
            format!("Evictions {}   Vacant {}", m.evictions, m.turnover.len()),
            format!("Rent {}  Aid {}  Gap {}", m.rents, m.subsidy, m.unfunded),
            format!(
                "Basket {}   Mean rent {} crowns",
                f.price,
                m.asking_rent().map_or("-".into(), |v| v.to_string())
            ),
        ];
        rows.extend(self.housing_lines(None).into_iter().take(3));
        let target = selected.filter(|&i| i < SIZE).map(|i| self.root(i));
        if let Some((&id, t)) = target
            .and_then(|i| m.contracts.get_key_value(&i))
            .or_else(|| m.contracts.iter().max_by_key(|(_, t)| t.missed))
        {
            rows.push(format!(
                "Home {id}   {}",
                if t.owned { "Owner" } else { "Tenant" }
            ));
            rows.push(format!(
                "Cash {}   Value {} crowns",
                f.households.get(&id).map_or(0, |a| a.cash),
                t.price
            ));
            if t.owned {
                rows.push("Deed held by family".into());
            } else {
                rows.push(format!("Rent {} crowns   Missed {} / 7", t.rent, t.missed));
                rows.push(format!(
                    "Buy with {} crowns saved",
                    t.price + 30 * i64::from(self.family(id).0) + 14 * t.rent
                ));
            }
        } else {
            rows.push("Awaiting private accounts".into());
        }
        rows.push("Aid below 8 crowns per person".into());
        rows.push("Zone homes to rehouse.".into());
        rows
    }
    pub fn start_residential_growth(&mut self) {
        self.world
            .finance
            .housing
            .get_or_insert_with(|| HousingMarket {
                active: true,
                development: true,
                affordable: true,
                ..Default::default()
            });
    }
    pub fn housing_policy(&mut self, affordable: bool) -> &'static str {
        self.checkpoint();
        let m = self
            .world
            .finance
            .housing
            .get_or_insert_with(Default::default);
        if affordable {
            m.affordable = !m.affordable;
            m.active |= m.affordable;
        } else {
            m.active = !m.active;
        }
        if m.active {
            "Private housing settles at live midnight."
        } else {
            "Private rents paused. Deeds retained."
        }
    }
    pub(super) fn valid_residential(&self) -> bool {
        let f = &self.world.finance;
        f.housing.as_ref().is_none_or(|m| {
            m.chronicles.iter().all(|(&key, record)| {
                key > 0 && key <= self.world.economy.next_id && record.valid(self.day())
            }) && m.lost.iter().all(|id| m.ancestral.contains_key(id))
                && m.wear.iter().all(|(id, n)| {
                    (1..=6).contains(n)
                        && (m.contracts.contains_key(id) || m.turnover.contains_key(id))
                })
                && m.valid_rentals()
                && m.auction.is_none_or(|(id, b, n)| {
                    id < SIZE && b.is_none_or(|i| i < SIZE && i != id) && (1..=LIMIT).contains(&n)
                })
                && m.contest
                    .is_none_or(|(x, y, n)| x < SIZE && y < SIZE && x != y && (1..=60).contains(&n))
                && m.features
                    .iter()
                    .all(|(i, v)| m.improvements.contains_key(i) && (1..=15).contains(v))
                && m.lodgings.iter().all(|&id| m.grade(id) >= 4 && !m.owns(id))
                && m.building_log.iter().all(|(id, log)| {
                    m.improvements.contains_key(id)
                        && log.len() <= 16
                        && log
                            .iter()
                            .all(|&(day, g)| day <= self.day() && (1..=7).contains(&g))
                })
                && m.deeds.iter().all(|(&i, d)| {
                    m.owns(i)
                        && d.since <= self.day()
                        && d.history.len() <= 32
                        && d.history.iter().all(|&(day, old, new)| {
                            day <= self.day() && old > 0 && old != new && new > 0
                        })
                })
                && m.ancestral.iter().all(|(&id, &founder)| {
                    founder > 0
                        && self.world.plots.contains_key(&id)
                        && self.world.lots[&id].kind == Homes
                })
                && m.orders.iter().all(|(&i, &(end, j, p, g, cost))| {
                    m.owns(i)
                        && end <= self.day() + 42
                        && j < PLANE
                        && p.front < PLANE
                        && (3..=5).contains(&g)
                        && p.width == g
                        && p.depth == g
                        && !p.cells(j).is_empty()
                        && (1..=5000).contains(&cost)
                })
                && m.projects.iter().all(|(&id, &end)| {
                    m.grade(id) < 7
                        && end <= self.day() + 42
                        && self.world.plots.contains_key(&id)
                        && self.world.lots[&id].kind == Homes
                })
                && m.improvements.iter().all(|(id, n)| {
                    (1..=7).contains(n)
                        && self.world.lots.get(id).is_some_and(|l| l.kind == Homes)
                        && self.world.plots.contains_key(id)
                })
                && m.ratings.iter().all(|(id, n)| {
                    *n <= 100
                        && self.world.plots.contains_key(id)
                        && self.world.lots[id].kind == Homes
                })
                && m.turnover.iter().all(|(id, until)| {
                    *until <= self.world.ticks + 7 * 720
                        && self
                            .world
                            .lots
                            .get(id)
                            .is_some_and(|l| l.kind == Homes && l.progress == 5)
                })
                && (0..=LIMIT).contains(&m.rents)
                && (0..=LIMIT).contains(&m.subsidy)
                && m.contracts.iter().all(|(&id, t)| {
                    self.world
                        .lots
                        .get(&id)
                        .is_some_and(|l| l.kind == Homes && l.built())
                        && self.world.plots.contains_key(&id)
                        && !f.leases.contains_key(&id)
                        && (1..=8).contains(&t.rent)
                        && (1..=LIMIT).contains(&t.price)
                        && t.valid_loan()
                        && t.missed <= 7
                        && (!t.owned || t.missed == 0)
                })
        })
    }
    pub(in crate::meadow) fn housing_day(&mut self) {
        let f = &self.world.finance;
        if !f.housing.as_ref().is_some_and(|m| m.active) {
            return;
        }
        if f.housing.as_ref().unwrap().development {
            let roots: Vec<_> = f
                .households
                .keys()
                .filter_map(|&id| {
                    let m = f.housing.as_ref()?;
                    if !m.owns(id) || m.grade(id) < 4 || m.ancestral.contains_key(&id) {
                        return None;
                    }
                    Some((id, self.dynasty(id)?.0))
                })
                .collect();
            self.world
                .finance
                .housing
                .as_mut()
                .unwrap()
                .ancestral
                .extend(roots);
            self.maintain_homes();
            self.deliver_estates();
            self.review_blocks();
            if self.day().is_multiple_of(30) {
                self.share_estate();
                self.trade_homes();
                self.commission_gardens();
                self.family_acquisition();
                self.patronage();
            }
        }
        let f = &self.world.finance;
        let day = self.day();
        let pressure = self.shortage_premium();
        let mut quotes = Vec::new();
        for (&id, a) in &f.households {
            if f.leases.contains_key(&id)
                || !self
                    .world
                    .lots
                    .get(&id)
                    .is_some_and(|l| l.kind == Homes && l.built())
                || !self.world.plots.contains_key(&id)
            {
                continue;
            }
            let people = i64::from(self.family(id).0);
            let appeal = i64::from(self.appeal(id));
            let vacancies = self
                .district(id)
                .and_then(|net| self.districts.get(&net))
                .map_or(0, |d| d.vacancies);
            let discount = i64::from(vacancies.min(2));
            let rate = (1 + appeal / 30 + pressure + (f.price - 4).max(0) - discount).clamp(1, 8);
            let market = f.housing.as_ref().unwrap();
            let rate = if market.affordable
                && market.development
                && market.grade(id) < 2
                && pressure > 0
                && !market.lodgings.contains(&id)
            {
                rate.min(4)
            } else if market.lodgings.contains(&id) {
                rate.min(2)
            } else {
                rate
            };
            let premium =
                market.rating(id) as i64 - 50 + if market.historic(id, day) { 25 } else { 0 };
            let price = (a.value
                + 30 * rate
                + premium * 2
                + 60 * i64::from(market.grade(id))
                + 45 * (self.home_storeys(id) as i64 - 1)
                - 15 * i64::from(market.wear(id)))
            .max(1);
            quotes.push((a.cash / people.max(1), id, people, rate, price, appeal > 0));
        }
        // Limited public support reaches the lowest reserves per resident first.
        // Break ties by eviction risk, rotating equal claims daily.
        let branches = self.owner_families();
        // Existing investments continue paying. A fresh acquisition needs a credible
        // tenant market beyond unfinished homes and boarded inventory.
        let rental_review = self
            .world
            .settlement_source
            .as_ref()
            .map(|_| self.housing_pressure());
        let contracts = &f.housing.as_ref().unwrap().contracts;
        let count = quotes.len().max(1);
        quotes.rotate_left(((self.world.ticks / 720) % count as u64) as usize);
        quotes.sort_by_key(|&(each, id, ..)| {
            (
                each,
                std::cmp::Reverse(contracts.get(&id).map_or(0, |t| t.missed)),
            )
        });
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        m.subsidy = 0;
        m.unfunded = 0;
        m.rents = 0;
        m.local_rent = 0;
        let landlords: BTreeMap<_, _> = m.rentals.iter().map(|(&a, &b)| (b, a)).collect();
        let mut credits = Vec::new();
        let mut evict = Vec::new();
        for (each, id, people, rent, price, served) in quotes {
            let t = m.contracts.entry(id).or_default();
            t.rent = rent;
            t.price = price;
            let a = f.households.get_mut(&id).unwrap();
            if t.owned {
                if t.service(a, &mut f.outside) {
                    m.deeds.remove(&id);
                    m.resales = m.resales.saturating_add(1);
                }
                continue;
            }
            if !served {
                continue;
            }
            if t.purchase(a, people, m.development, &mut f.outside) {
                m.lodgings.remove(&id);
                m.deeds.insert(
                    id,
                    estate::Deed {
                        since: day,
                        ..Default::default()
                    },
                );
                if let Some(&owner) = landlords.get(&id) {
                    m.rentals.remove(&owner);
                    credits.push((owner, price));
                    m.resales = m.resales.saturating_add(1);
                }
                m.purchases = m.purchases.saturating_add(1);
                if t.debt > 0 {
                    m.loans = m.loans.saturating_add(1);
                }
                continue;
            }
            let subsidy = if m.affordable && each < 8 && f.arrears == 0 {
                (f.cash - f.debt - 500).clamp(0, rent)
            } else {
                0
            };
            if m.affordable && each < 8 {
                m.unfunded += (rent - subsidy) as u64;
            }
            f.cash -= subsidy;
            m.subsidy += subsidy;
            let paid = (rent - subsidy).min(a.cash);
            a.cash -= paid;
            f.outside += paid + subsidy;
            m.rents += paid;
            if let Some(&owner) = landlords.get(&id) {
                credits.push((owner, paid + subsidy));
                m.local_rent += paid + subsidy;
            }
            t.missed = if paid + subsidy < rent {
                (t.missed + 1).min(7)
            } else {
                0
            };
            if t.missed == 7 {
                if let Some(&owner) = landlords.get(&id) {
                    m.rentals.remove(&owner);
                    credits.push((owner, price * 9 / 10));
                    m.resales = m.resales.saturating_add(1);
                }
                evict.push(id);
            }
        }
        // Post local receipts after all tenant decisions. Outside backs
        // the mortgage principal and buys back rentals entering turnover.
        for (id, n) in credits {
            if let Some(a) = f.households.get_mut(&id) {
                a.cash += n;
                f.outside -= n;
            }
        }
        if m.development && rental_review.is_none_or(|r| m.can_expand_rentals(r)) {
            m.invest(&mut f.households, &mut f.outside, &branches);
        }
        if !evict.is_empty() {
            // Take vacant units out of service for a week. The standard
            // rebuild moves intact households into the resettlement queue.
            for id in evict {
                m.contracts.remove(&id);
                if m.development {
                    m.wear.insert(id, 6);
                }
                m.turnover.insert(id, self.world.ticks + 7 * 720);
                m.evictions = m.evictions.saturating_add(1);
                self.world.lots.get_mut(&id).unwrap().progress = 5;
            }
            self.rebuild();
        }
        if self.world.finance.housing.as_ref().unwrap().development {
            self.record_houses();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Result<City, String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        c.housing_policy(false);
        Ok(c)
    }
    fn fund(c: &mut City, id: Id, n: i64) {
        let f = &mut c.world.finance;
        f.outside += std::mem::replace(&mut f.households.get_mut(&id).unwrap().cash, n) - n;
    }
    #[test]
    fn ancestral_timeline() -> Result<(), String> {
        let mut c = town()?;
        c.housing_day();
        let home = *c.world.finance.households.keys().next().unwrap();
        let line = c.dynasty(home).unwrap().0;
        fund(&mut c, home, 20);
        let m = c.world.finance.housing.as_mut().unwrap();
        m.contracts.get_mut(&home).unwrap().release();
        m.deeds.remove(&home);
        c.record_houses();
        let m = c.world.finance.housing.as_mut().unwrap();
        m.contracts.get_mut(&home).unwrap().owned = true;
        m.improvements.insert(home, 5);
        c.record_houses();
        assert!(c.estate_notice().unwrap().contains("Rags"));
        c.estate_auction(home);
        c.record_houses();
        assert!(c.estate_notice().unwrap().contains("lost"));
        let m = c.world.finance.housing.as_mut().unwrap();
        m.rentals.retain(|_, i| *i != home);
        m.contracts.get_mut(&home).unwrap().owned = true;
        c.record_houses();
        c.restore(&c.encode()?)?;
        assert!(c.estate_notice().unwrap().contains("recovered"));
        assert!(
            c.world
                .finance
                .housing
                .as_ref()
                .unwrap()
                .family_dates(line)
                .count()
                >= 6
        );
        Ok(())
    }
    #[test]
    fn first_year_growth() -> Result<(), String> {
        for seed in [42, 46, 57] {
            first_floor(seed)?;
        }
        Ok(())
    }

    fn first_floor(seed: u32) -> Result<(), String> {
        let mut c = City::new_game(seed, [36, 12, 16, 30, 24]);
        c.start_residential_growth();
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for day in 1..=360 {
            for _ in 0..720 {
                c.step();
            }
            let market = c.world.finance.housing.as_ref().unwrap();
            if market.improvements.values().any(|&g| g >= 2) {
                println!("Seed {seed} first upper floor after {day} days");
                c.restore(&c.encode()?)?;
                return Ok(());
            }
        }
        Err(format!("No upper floor. {:?}", c.property_lines(None)))
    }
    #[test]
    fn grand_estate_replay() -> Result<(), String> {
        estate_trial(2160)
    }
    #[test]
    #[ignore = "100 live years, 25.92 million street ticks"]
    fn estate_century() -> Result<(), String> {
        estate_trial(36000)
    }
    fn estate_trial(days: u32) -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(0, 0, Road);
        c.edit(SIDE, SIDE * 5 + 4, Homes);
        for _ in 0..720 {
            c.step();
        }
        c.start_residential_growth();
        fund(&mut c, SIDE, 80000);
        c.housing_day();
        let mut peak = 0;
        for day in 1..=days {
            for _ in 0..720 {
                c.step();
            }
            peak = peak.max(c.world.finance.housing.as_ref().unwrap().grade(SIDE));
            if day == 1080 {
                assert_eq!(c.world.finance.housing.as_ref().unwrap().grade(SIDE), 4);
            }
            if day % 90 == 0 {
                c.restore(&c.encode()?)?;
            }
        }
        let m = c.world.finance.housing.as_ref().unwrap();
        println!(
            "Day {days} final grade {} · {} households",
            m.grade(SIDE),
            c.world.finance.households.len()
        );
        if days == 2160 {
            assert_eq!(peak, 6, "{:?}", c.property_lines(Some(SIDE)));
        }
        assert_eq!(c.property(SIDE).len(), 25);
        if days == 36000 && c.world.finance.households.is_empty() {
            println!(
                "Recovery {:?}, {}, progress {}",
                c.world.crises.recovery,
                c.repair_line(),
                c.world.lots[&SIDE].progress
            );
            assert!(c.disaster_work(SIDE).is_some() || c.disaster_work(0).is_some());
            c.finance_action(Action::Unlimited)?;
            // Stop at first reoccupation. This isolated street has no jobs, so
            // a new family may also face eviction shortly after the rebuild.
            for tick in 1..=720 * 90 {
                c.step();
                if c.world.lots[&SIDE].built() && c.world.finance.households.contains_key(&SIDE) {
                    println!("First reoccupation {tick} ticks after resuming public repairs");
                    break;
                }
            }
            assert!(c.disaster_work(SIDE).is_none());
            assert_eq!(c.property(SIDE).len(), 25);
            assert!(
                c.world.lots[&SIDE].built(),
                "lot {:?}, road {:?}, {:?}",
                c.world.lots[&SIDE],
                c.district(SIDE),
                c.property_lines(Some(SIDE))
            );
        }

        assert_eq!(c.world.finance.households.len(), 1);
        assert!(c.valid_finance());
        let mut copy = c.clone();
        copy.restore(&c.encode()?)?;
        for _ in 0..720 {
            copy.step();
            c.step();
        }
        assert_eq!(c.world.finance, copy.world.finance);
        Ok(())
    }
    #[test]
    #[ignore = "three live streets over three years"]
    fn natural_growth_matrix() -> Result<(), String> {
        for (seed, offset) in [(42, 0), (46, 3), (57, 6)] {
            let mut c = City::new_game(seed, [36, 12, 16, 250, 100]);
            c.start_residential_growth();
            let a = tile(44 + offset, 46).unwrap();
            c.author(creator::Action::Village, a, a)?;
            let mut first = [0; 8];
            for day in 1..=1080 {
                for _ in 0..720 {
                    c.step();
                }
                let m = c.world.finance.housing.as_ref().unwrap();
                for &g in m.improvements.values() {
                    if first[g as usize] == 0 {
                        first[g as usize] = day;
                    }
                }
                if day % 360 == 0 {
                    c.restore(&c.encode()?)?;
                }
            }
            println!("Seed {seed} first grade days {first:?}");
            assert!(first[2] > 0 && first[2] <= 360);
            assert!(
                (1..=720).contains(&first[4]),
                "seed {seed} blocked from manor"
            );
            assert!(c.valid_finance());
        }
        Ok(())
    }
    #[test]
    fn private_development_family_rescue() -> Result<(), String> {
        let mut c = town()?;
        c.development_policy();
        let h = *c.world.finance.households.keys().next().unwrap();
        let firm = *c
            .world
            .finance
            .firms
            .keys()
            .find(|&&i| c.world.lots[&i].kind == Industry)
            .unwrap();
        c.finance_action(finance::Action::Trade)?;
        let f = &mut c.world.finance;
        f.outside += std::mem::take(&mut f.firms.get_mut(&firm).unwrap().cash);
        for _ in 0..4 * 720 {
            c.step();
        }
        assert!(c.premises(firm).closed);
        fund(&mut c, h, 50000);
        c.world
            .finance
            .housing
            .as_mut()
            .unwrap()
            .improvements
            .insert(h, 2);
        for _ in 0..4 * 720 {
            c.step();
        }
        assert_eq!(c.world.banking.portfolio(h).next(), Some(firm));
        assert!(!c.premises(firm).closed);
        assert!(c.valid_banking() && c.valid_finance());
        c.restore(&c.encode()?)?;
        assert_eq!(c.world.banking.portfolio(h).next(), Some(firm));
        Ok(())
    }
    #[test]
    fn family_business() -> Result<(), String> {
        let mut c = town()?;
        c.housing_day();
        let home = *c.world.finance.households.keys().next().unwrap();
        fund(&mut c, home, 50000);
        let f = &mut c.world.finance;
        f.housing.as_mut().unwrap().improvements.insert(home, 2);
        for a in f.firms.values_mut() {
            a.sales = a.wages + a.levy + a.overhead + 10;
        }
        let before = f.outside;
        c.family_acquisition();
        let firm = c.world.banking.portfolio(home).next().unwrap();
        let f = &c.world.finance;
        assert_eq!(
            f.outside - before,
            f.firms[&firm].value + f.firms[&firm].cash
        );
        assert!(c.valid_banking() && c.valid_finance());
        c.restore(&c.encode()?)?;
        assert_eq!(c.world.banking.portfolio(home).next(), Some(firm));
        let rows = c.prominent_families(Some(home));
        assert!(rows.iter().any(|s| s.contains("Selected #")) && rows.len() <= 18);
        Ok(())
    }
    #[test]
    fn rival_houses() -> Result<(), String> {
        let mut c = town()?;
        c.housing_day();
        let ids: Vec<_> = c.world.finance.households.keys().copied().collect();
        for &i in &ids[..2] {
            fund(&mut c, i, 4000);
        }
        c.housing_day();
        for &i in &ids[..2] {
            c.world
                .finance
                .housing
                .as_mut()
                .unwrap()
                .improvements
                .insert(i, 2);
        }
        fund(&mut c, ids[2], 0);
        c.patronage();
        let m = c.world.finance.housing.as_ref().unwrap();
        let (winner, loser, gifts) = m.contest.unwrap();
        assert_eq!(gifts, 60);
        assert!(m.patron_bonus(winner) > m.patron_bonus(loser));
        assert!(c.valid_finance());
        Ok(())
    }
    #[test]
    fn distress_auction() -> Result<(), String> {
        let mut c = town()?;
        c.housing_day();
        let ids: Vec<_> = c.world.finance.households.keys().copied().collect();
        for &i in &ids[..2] {
            fund(&mut c, i, 10000);
        }
        c.housing_day();
        let id = ids[0];
        fund(&mut c, id, 0);
        let m = c.world.finance.housing.as_mut().unwrap();
        m.improvements.insert(id, 4);
        m.wear.insert(id, 4);
        let mut outside = c.clone();
        fund(&mut outside, ids[1], 0);
        outside.estate_auction(id);
        assert_eq!(
            outside
                .world
                .finance
                .housing
                .as_ref()
                .unwrap()
                .auction
                .unwrap()
                .1,
            None
        );
        assert!(outside.valid_finance());
        c.estate_auction(id);
        let m = c.world.finance.housing.as_ref().unwrap();
        assert_eq!(m.rentals[&ids[1]], id);
        assert!(!m.owns(id));
        assert!(c.world.finance.households[&id].cash > 0);
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    #[ignore = "five centuries of projected accounts with annual reconciliation"]
    fn estate_projection_500() -> Result<(), String> {
        let mut c = town()?;
        c.development_policy();
        for _ in 0..720 * 200 {
            c.step();
        }
        let houses = c.world.finance.households.len();
        let start = c.day();
        for year in 1..=500u64 {
            c.project(360, None);
            assert_eq!(c.day(), start + year * 360);
            assert!(c.valid_finance() && c.valid_banking(), "year {year}");
            if year % 10 == 0 {
                let before = c.world.finance.clone();
                c.restore(&c.encode()?)?;
                assert_eq!(c.world.finance, before);
            }
        }
        assert_eq!(c.world.finance.households.len(), houses);
        println!("500 projected years, {houses} live households held at checkpoint");
        Ok(())
    }
    #[test]
    #[ignore = "ten years of live housing, acquisitions and natural savings"]
    fn estate_open_corner() -> Result<(), String> {
        corner_trial(false)
    }
    #[test]
    #[ignore = "ten live years with surface frontage"]
    fn estate_surface_corner() -> Result<(), String> {
        corner_trial(true)
    }
    fn corner_trial(surface: bool) -> Result<(), String> {
        let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
        let a = tile(44, 46).unwrap();
        c.start_residential_growth();
        c.author(creator::Action::Village, a, a)?;
        if surface {
            c.edit_zone(
                a + SIDE - 4,
                a + 5 * SIDE,
                Homes,
                ZoneRule {
                    habitat: 1,
                    ..Default::default()
                },
            );
        } else {
            c.edit(a + SIDE - 4, a + 5 * SIDE, Homes);
        }
        let mut first = [0u32; 8];
        let mut businesses = 0;
        let mut footprint = 0;
        for day in 1..=3600 {
            for _ in 0..720 {
                c.step();
            }
            let f = &c.world.finance;
            let m = f.housing.as_ref().unwrap();
            for (&id, &grade) in &m.improvements {
                if first[grade as usize] == 0 {
                    first[grade as usize] = day;
                }
                footprint = footprint.max(c.property(id).len());
            }
            businesses = businesses.max(
                f.households
                    .keys()
                    .map(|&i| c.world.banking.portfolio(i).count())
                    .sum::<usize>(),
            );
            if day % 360 == 0 {
                c.restore(&c.encode()?)?;
            }
        }
        println!(
            "Surface {surface} corner first days {first:?}, peak footprint {footprint}, businesses {businesses}"
        );
        assert!(first[6] > 0 && footprint >= 25);
        assert!(first[2] > 0 && first[2] <= 720);
        assert!(c.valid_finance() && c.valid_banking());
        Ok(())
    }
    #[test]
    fn voluntary_ancestral_return() -> Result<(), String> {
        let mut c = town()?;
        for _ in 0..95 * 720 {
            c.step();
        }
        let homes: Vec<_> = c
            .world
            .finance
            .households
            .keys()
            .copied()
            .filter(|&i| floor(i) == 0)
            .collect();
        let (a, b) = (homes[0], homes[1]);
        let founder = c.dynasty(a).unwrap().0;
        for id in [a, b] {
            fund(&mut c, id, 4000);
        }
        c.housing_day();
        let m = c.world.finance.housing.as_mut().unwrap();
        for id in [a, b] {
            m.deeds.get_mut(&id).unwrap().since = 1;
            m.improvements.insert(id, 4);
            m.wear.remove(&id);
        }
        m.ancestral.insert(b, founder);
        c.record_houses();
        assert!(c.world.finance.housing.as_ref().unwrap().lost.contains(&b));
        fund(&mut c, b, 10);
        c.trade_homes();
        c.record_houses();
        assert_eq!(c.dynasty(b).unwrap().0, founder);
        assert!(!c.world.finance.housing.as_ref().unwrap().lost.contains(&b));
        assert!(c.world.finance.households[&a].cash >= 160);
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn owner_exchange() -> Result<(), String> {
        let mut c = town()?;
        c.housing_day();
        let homes: Vec<_> = c.world.finance.households.keys().copied().collect();
        let (a, b) = (homes[0], homes[1]);
        for i in [a, b] {
            fund(&mut c, i, 2000);
        }
        c.housing_day();
        let person = *c
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| r.home == a)
            .unwrap()
            .0;
        let total = c.world.finance.households[&a].cash + c.world.finance.households[&b].cash;
        c.close_exchange(a, b, 150);
        assert_eq!(c.world.economy.residents[&person].home, b);
        assert_eq!(
            total,
            c.world.finance.households[&a].cash + c.world.finance.households[&b].cash
        );
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn estate_employment() -> Result<(), String> {
        let mut c = town()?;
        for resident in c.world.economy.residents.values_mut() {
            resident.job = None;
        }
        let home = *c.world.finance.households.keys().next().unwrap();
        let before = c.world.finance.outside;
        c.estate_jobs(vec![(home, 4)]);
        assert_eq!(before - c.world.finance.outside, 8);
        assert!(c.valid_finance());
        Ok(())
    }
    #[test]
    fn property_upgrade() -> Result<(), String> {
        let mut c = town()?;
        let id = *c
            .world
            .finance
            .households
            .keys()
            .find(|&&i| c.room(i) < 6)
            .unwrap();
        let before = c.room(id);
        fund(&mut c, id, 10000);
        c.housing_day();
        c.development_policy();
        for _ in 0..720 * 95 {
            c.step();
        }
        let m = c.world.finance.housing.as_ref().unwrap();
        assert_eq!(m.grade(id), 2);
        assert_eq!(m.building_log[&id].len(), 2);
        assert!(c
            .estate_history(Some(id))
            .iter()
            .any(|line| line.contains("Family house")));
        assert_eq!(c.estate_badge(id, 4), "Owner");
        assert!(c.room(id) > before && m.rating(id) > 50);
        c.restore(&c.encode()?)?;
        c.edit(id, id, Erase);
        assert_eq!(c.world.finance.housing.as_ref().unwrap().grade(id), 0);
        assert!(c.valid_finance());
        Ok(())
    }
    #[test]
    fn neighborhood_recovery() -> Result<(), String> {
        let mut c = town()?;
        c.development_policy();
        let id = *c.world.finance.households.keys().next().unwrap();
        for _ in 0..5 {
            fund(&mut c, id, 0);
            c.housing_day();
        }
        assert_eq!(c.world.finance.housing.as_ref().unwrap().wear(id), 4);
        let mut saved = c.clone();
        saved.housing_policy(true);
        for _ in 0..6 {
            saved.housing_day();
        }
        let m = saved.world.finance.housing.as_ref().unwrap();
        assert_eq!(m.wear(id), 0);
        assert!(saved.valid_finance() && m.repairs > 0);
        for _ in 0..2 {
            fund(&mut c, id, 0);
            c.housing_day();
        }
        assert_eq!(
            c.world
                .finance
                .housing
                .as_ref()
                .unwrap()
                .vacancy(id, c.world.ticks),
            Some(false)
        );
        c.restore(&c.encode()?)?;
        c.housing_policy(true);
        for _ in 0..4 * 720 {
            c.step();
        }
        assert_eq!(
            c.world
                .finance
                .housing
                .as_ref()
                .unwrap()
                .vacancy(id, c.world.ticks),
            Some(true)
        );
        c.restore(&c.encode()?)?;
        for _ in 0..3 * 720 {
            c.step();
        }
        let m = c.world.finance.housing.as_ref().unwrap();
        assert_eq!((m.wear(id), m.grade(id), m.redeveloped), (0, 1, 1));
        assert!(c.valid_finance() && c.world.economy.conserved());
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn property_rental() -> Result<(), String> {
        let mut c = town()?;
        let id = *c.world.finance.households.keys().next().unwrap();
        fund(&mut c, id, 10000);
        c.development_policy();
        c.housing_day();
        let unit = c.world.finance.housing.as_ref().unwrap().rentals[&id];
        c.restore(&c.encode()?)?;
        let before = c.world.finance.households[&id].cash;
        c.housing_day();
        let m = c.world.finance.housing.as_ref().unwrap();
        assert_eq!(c.world.finance.households[&id].cash - before, m.local_rent);
        assert!(m.local_rent > 0);
        c.lease_rate(Some(unit), 1);
        assert!(!c.world.finance.leases.contains_key(&unit));
        let mut sale = c.clone();
        sale.sell_home(Some(id));
        assert!(sale.world.finance.housing.as_ref().unwrap().owns(id));
        sale.sell_home(Some(id));
        assert!(!sale.world.finance.housing.as_ref().unwrap().owns(id) && sale.valid_finance());
        fund(&mut c, unit, 5000);
        c.housing_day();
        let m = c.world.finance.housing.as_ref().unwrap();
        assert!(m.owns(unit) && m.resales == 1 && c.valid_finance());
        Ok(())
    }
    #[test]
    fn property_mortgage() -> Result<(), String> {
        let mut c = town()?;
        let id = *c.world.finance.households.keys().next().unwrap();
        c.development_policy();
        c.housing_day();
        let t = &c.world.finance.housing.as_ref().unwrap().contracts[&id];
        let amount = 30 * i64::from(c.family(id).0) + 14 * t.rent + (t.price + 3) / 4;
        fund(&mut c, id, amount);
        c.world.finance.households.get_mut(&id).unwrap().wages = 50;
        c.housing_day();
        let m = c.world.finance.housing.as_ref().unwrap();
        assert!(m.owns(id) && m.contracts[&id].debt > 0 && m.equity(id) < m.contracts[&id].price);
        c.restore(&c.encode()?)?;
        let mut missed = c.clone();
        for _ in 0..7 {
            fund(&mut missed, id, 0);
            missed.housing_day();
        }
        let m = missed.world.finance.housing.as_ref().unwrap();
        assert!(!m.owns(id) && m.resales == 1 && missed.valid_finance());
        fund(&mut c, id, 5000);
        for _ in 0..180 {
            c.housing_day();
        }
        let m = c.world.finance.housing.as_ref().unwrap();
        assert!(m.owns(id) && m.contracts[&id].debt == 0 && c.valid_finance());
        Ok(())
    }
    #[test]
    fn housing_market_purchase() -> Result<(), String> {
        let mut c = town()?;
        let id = *c.world.finance.households.keys().next().unwrap();
        fund(&mut c, id, 10000);
        c.housing_day();
        assert!(c.world.finance.housing.as_ref().unwrap().owns(id));
        let cash = c.world.finance.households[&id].cash;
        assert!(cash < 10000);
        c.housing_day();
        assert_eq!(c.world.finance.households[&id].cash, cash);
        c.lease_rate(Some(id), 2);
        assert!(!c.world.finance.leases.contains_key(&id));
        assert!(c.valid_finance());
        c.restore(&c.encode()?)?;
        assert!(c.world.finance.housing.as_ref().unwrap().owns(id));
        Ok(())
    }
    #[test]
    fn housing_market_eviction() -> Result<(), String> {
        let mut c = town()?;
        let id = *c.world.finance.households.keys().next().unwrap();
        let initial = c.total.people;
        let size = c.family(id).0;
        for _ in 0..7 {
            fund(&mut c, id, 0);
            c.housing_day();
        }
        assert_eq!(c.world.society.waiting_families(), 1);
        assert_eq!(c.total.people + size, initial);
        c.restore(&c.encode()?)?;
        c.housing_policy(true);
        for _ in 0..720 * 8 {
            c.step();
        }
        assert_eq!(c.world.society.waiting_families(), 0);
        assert!(c.valid_finance());
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn housing_market_hardship() -> Result<(), String> {
        for aid in [false, true] {
            let mut c = City::new(46, [36, 12, 16, 30, 24]);
            let a = tile(44, 46).unwrap();
            c.edit(a, a + 20, Road);
            c.edit(a + SIDE, a + SIDE + 10, Homes);
            for _ in 0..720 {
                c.step();
            }
            let homes = c.world.finance.households.len();
            assert!(homes > 1);
            // Identical jobless streets start with exhausted savings.
            for id in c
                .world
                .finance
                .households
                .keys()
                .copied()
                .collect::<Vec<_>>()
            {
                fund(&mut c, id, 0);
            }
            c.housing_policy(aid);
            let mut paid = 0;
            for _ in 0..7 {
                for _ in 0..720 {
                    c.step();
                }
                paid += c.world.finance.housing.as_ref().unwrap().subsidy;
                assert!(c.valid_finance() && c.world.economy.conserved());
                c.restore(&c.encode()?)?;
            }
            let waiting = c.world.society.waiting_families();
            println!("Home count {homes}, aid {paid}, homeless families {waiting}");
            assert_eq!(waiting, if aid { 0 } else { homes });
            assert_eq!(paid > 0, aid);
        }
        Ok(())
    }
    #[test]
    fn housing_market_support() -> Result<(), String> {
        let mut c = town()?;
        let id = *c.world.finance.households.keys().next().unwrap();
        fund(&mut c, id, 0);
        c.housing_day();
        assert_eq!(
            c.world.finance.housing.as_ref().unwrap().contracts[&id].missed,
            1
        );
        c.housing_policy(true);
        c.housing_day();
        let m = c.world.finance.housing.as_ref().unwrap();
        assert!(m.subsidy > 0 && m.contracts[&id].missed == 0 && c.valid_finance());
        Ok(())
    }
}

impl HousingMarket {
    /// The founding cooperative paid in completed work and materials, not in crowns.
    /// Record tenure without an artificial sale, rent charge or new loan.
    pub(in crate::meadow) fn owner_build(&mut self, id: Id, day: u64, area: u32) {
        if !self.active
            || self.turnover.contains_key(&id)
            || self.rentals.values().any(|&h| h == id)
        {
            return;
        }
        if let std::collections::btree_map::Entry::Vacant(entry) = self.contracts.entry(id) {
            // Initial replacement cost until midnight calculates the market quote.
            let project = works::Project::plan(Homes, area as u16, None).expect("residential plan");
            let value = project.required.div_ceil(60) + project.timber;
            entry.insert(Tenure {
                owned: true,
                price: i64::from(value),
                rent: 1,
                ..Default::default()
            });
            self.deeds.insert(
                id,
                estate::Deed {
                    since: day,
                    ..Default::default()
                },
            );
        }
    }
}
#[test]
fn phase376_owner_labor_retains_equity_without_a_loan() {
    let mut m = HousingMarket {
        active: true,
        ..Default::default()
    };
    m.owner_build(100, 2, 6);
    assert!(m.owns(100));
    assert_eq!(m.contracts[&100].debt, 0);
    assert_eq!((m.purchases, m.loans, m.rents), (0, 0, 0));
    m.owner_build(100, 5, 3);
    assert_eq!(m.deeds[&100].since, 2);
    m.turnover.insert(101, 12);
    m.owner_build(101, 2, 6);
    assert!(!m.owns(101));
}

impl HousingMarket {
    fn can_expand_rentals(&self, r: pacing::HousingPressure) -> bool {
        // Keep the existing price/rent yield, family concentration and cash reserve
        // checks in invest(). No borrowing against inquiries from distant households.
        self.turnover.is_empty()
            && self.orders.is_empty()
            && (r.unplaced() > 0
                || r.independent_districts > 0
                || (r.traveling > 0 && r.pending == 0))
    }
}
#[test]
fn phase377_rental_risk() {
    let mut market = HousingMarket::default();
    let mut demand = pacing::HousingPressure {
        outside_region: 120,
        ..Default::default()
    };
    assert!(!market.can_expand_rentals(demand));
    demand.traveling = 3;
    assert!(market.can_expand_rentals(demand));
    market.turnover.insert(128, 1);
    assert!(!market.can_expand_rentals(demand));
    market.turnover.clear();
    demand.pending = 1;
    assert!(!market.can_expand_rentals(demand));
}
