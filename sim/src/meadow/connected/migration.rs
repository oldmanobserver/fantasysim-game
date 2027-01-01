use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Frontier {
    pub migration: bool,
    #[serde(default)]
    pub plan: TownPlan,
    #[serde(default)]
    pub voluntary: bool,
    #[serde(default)]
    pub auto_homes: bool,
    #[serde(default)]
    pub housing_note: String,
    #[serde(default, alias = "site", deserialize_with = "members")]
    pub sites: Vec<Site>,
    #[serde(default)]
    pub selected: usize,
    pub arrived: u64,
    pub left: u64,
    pub note: String,
    pub settlers: Vec<society::Passport>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Journey {
    pub from: u64,
    pub to: u64,
    pub elapsed: u16,
    pub held: bool,
    #[serde(default)]
    pub voluntary: bool,
    roads: [Vec<Id>; 2],
    party: society::Party,
}
impl Journey {
    pub fn roots(&self) -> &[u8] {
        self.party.roots()
    }
    pub fn road(&self, map: u64) -> Option<(&[Id], f32)> {
        let (i, t) = if self.from == map && self.elapsed < 180 {
            (0, self.elapsed)
        } else if self.to == map && self.elapsed >= 540 {
            (1, self.elapsed - 540)
        } else {
            return None;
        };
        Some((&self.roads[i], f32::from(t) / 180.))
    }
}
// Accept single-site checkpoints as well as the current list format.
pub(in crate::meadow) fn members<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Set<T> {
        Many(Vec<T>),
        Single(Option<T>),
    }
    Ok(match Set::deserialize(d)? {
        Set::Many(v) => v,
        Set::Single(v) => v.into_iter().collect(),
    })
}
impl Frontier {
    pub fn site(&self) -> Option<&Site> {
        self.sites.get(self.selected)
    }
}
impl Book {
    pub(super) fn valid_migration(&self) -> bool {
        let known = |id| self.members.iter().any(|m| m.id == id);
        let mut busy = std::collections::BTreeSet::new();
        self.members.iter().all(|m| {
            m.frontier.plan.valid_balances()
                && m.frontier.plan.note.len() < 120
                && (0..=m.frontier.plan.paid).contains(&m.frontier.plan.rebates)
                && (0..=1_000_000_000_000_000).contains(&m.frontier.plan.paid)
                && m.frontier.housing_note.len() < 100
                && m.frontier.arrived < u64::MAX / 2
                && m.frontier.left < u64::MAX / 2
                && m.frontier.settlers.len() <= 6
                && m.frontier.selected < m.frontier.sites.len().max(1)
                && m.frontier.sites.iter().enumerate().all(|(i, s)| {
                    s.valid(m.id, self.tick) && !m.frontier.sites[..i].iter().any(|a| s.overlaps(a))
                })
        }) && self.journeys.iter().all(|j| {
            known(j.from)
                && known(j.to)
                && busy.insert(j.from)
                && busy.insert(j.to)
                && j.elapsed < 720
                && j.party.valid()
                && j.roads.iter().all(|p| {
                    !p.is_empty()
                        && p.len() <= PLANE as usize
                        && p.iter().all(|&i| i < PLANE)
                        && p.windows(2).all(|w| adjacent(w[0]).any(|i| i == w[1]))
                })
        })
    }
}
// Compare the chances of making a living, not just free beds. Household
// snapshots are recorded at live midnight, so empty ledgers confer no bonus.
impl City {
    pub fn opportunity(&self) -> u32 {
        let score = self.prosperity().iter().sum::<u32>() / 4;
        let Some((poor, gini)) = self.world.wealth.inequality() else {
            return 0;
        };
        score.saturating_sub(poor / 4 + gini / 8)
    }
}
impl Frontier {
    // A family needs a whole home, not scattered spare beds. Projects have
    // priority over tents. The destination queue and journey lock prevent
    // simultaneous promises of the same capacity.
    fn reception(
        &self,
        c: &City,
        (people, roots, days, outside): (usize, u8, u32, u32),
    ) -> Option<u32> {
        let f = &c.world.finance;
        let free = f.available() - f.arrears - f.debt;
        let vacancies = c.vacancies();
        let housing = c
            .world
            .plots
            .keys()
            .filter_map(|&id| {
                let lot = c.world.lots[&id];
                let rule = c.zone_rule(id);
                if lot.kind != Homes
                    || c.household_limit(id) < people as u32
                    || lot.built()
                    || c.disaster_work(id).is_some()
                    || (rule.mode == 2 && rule.mask & roots == 0)
                {
                    return None;
                }
                let net = c.district(id)?;
                let jobs = vacancies.get(&net).copied().unwrap_or(0);
                Some((u32::from(c.room(id) as usize >= people) * 40 + 60, jobs))
            })
            .max_by_key(|&(beds, jobs)| beds + jobs.min(5) * 12);
        let permit = || {
            if !self.auto_homes || free < super::relief::PERMIT + super::relief::RESERVE {
                return None;
            }
            let (a, _) = self.frontage(c, Homes, false)?;
            let jobs = adjacent(a)
                .filter_map(|r| vacancies.get(&c.network[r as usize]))
                .copied()
                .max()
                .unwrap_or(0);
            Some((45, jobs))
        };
        let camp = || {
            if !c.world.society.camps_open() || f.arrears > 0 || free < 4 + 7 * people as i64 {
                return None;
            }
            Some((10, vacancies.values().copied().sum()))
        };
        let (beds, jobs) = housing.or_else(permit).or_else(camp)?;
        // After two months prioritize escape from prolonged displacement.
        if c.world.enterprises.hiring && jobs == 0 && days < 60 {
            // Early exception only for consecutive nights outside with a funded fallback.
            if outside < 7 {
                return None;
            }
            camp()?;
            return Some(1 + c.opportunity() / 4);
        }
        Some(beds + jobs.min(5) * 12 + c.opportunity() / 4)
    }
}

fn route(c: &City) -> Option<Vec<Id>> {
    if !c.world.society.permits_migration() || c.world.trade.closed {
        return None;
    }
    let gate = c.world.trade.gate?;
    let path = c.surface_route(gate, c.east_exit())?;
    trade::clear(c, &path).then_some(path)
}
impl Realm {
    pub(super) fn migrate(&mut self, live: &mut City) {
        let mut n = 0;
        while n < self.book.journeys.len() {
            let j = &self.book.journeys[n];
            let index = |id| self.book.members.iter().position(|m| m.id == id).unwrap();
            let (i, k) = (index(j.from), index(j.to));
            let held = [i, k].into_iter().enumerate().any(|(p, t)| {
                let c = self.town(live, t);
                !c.world.society.permits_migration()
                    || c.world.trade.closed
                    || !trade::clear(c, &j.roads[p])
            });
            let j = &mut self.book.journeys[n];
            j.held = held;
            if !held {
                j.elapsed += 1;
            }
            if j.elapsed < 720 {
                n += 1;
                continue;
            }
            let j = self.book.journeys.remove(n);
            // Keep parental references even when a parent stayed behind or died.
            for link in &j.party.kin {
                if !self.book.descent.iter().any(|(id, _)| *id == link.0) {
                    self.book.descent.push(*link);
                }
            }
            let f = &mut self.book.members[k].frontier;
            f.arrived += j.roots().len() as u64;
            f.settlers = j.party.identities.clone();
            f.note = format!(
                "{} arrived from Map {}. Zone homes.",
                j.roots().len(),
                j.from
            );
            let city = self.towns[k].as_mut().unwrap_or(live);
            if j.voluntary && city.host_migrant(&j.party) {
                f.note = format!("Volunteer from Map {} found lodging", j.from);
            } else {
                city.receive(j.party);
            }
        }
        if self.book.tick % DAY != 1 {
            return;
        }
        // Do not allocate the last route to a volunteer ahead of displaced families.
        let mut order: Vec<_> = (0..self.towns.len()).collect();
        order.sort_by_key(|&i| !self.town(live, i).world.society.awaiting());
        for i in order {
            let free = |m: &Member| {
                m.frontier.migration
                    && !self
                        .book
                        .journeys
                        .iter()
                        .any(|j| j.from == m.id || j.to == m.id)
            };
            let m = &self.book.members[i];
            let voluntary = !self.town(live, i).world.society.awaiting();
            if !free(m) || (voluntary && (!m.frontier.voluntary || self.book.tick % (7 * DAY) != 1))
            {
                continue;
            }
            let from = m.id;
            let Some(out) = route(self.town(live, i)) else {
                continue;
            };
            let origin = self.town(live, i);
            let request = origin.world.society.refugee_request();
            if !voluntary && request.is_none() && !origin.world.society.can_depart() {
                continue;
            }
            let cost = origin.living_cost();
            let baseline = (voluntary
                && (cost.is_some() || origin.cycle().is_some_and(crisis::Cycle::dynamic)))
            .then(|| origin.opportunity());
            let target = self
                .book
                .members
                .iter()
                .enumerate()
                .filter(|(k, m)| *k != i && free(m))
                .filter_map(|(k, m)| {
                    let c = self.town(live, k);
                    if c.world.society.awaiting() || c.total.people == 0 {
                        return None;
                    }
                    let score = if voluntary {
                        if !m.frontier.voluntary {
                            return None;
                        }
                        let lodging = c.lodging()?.0;
                        if let Some(home) = baseline {
                            // Compare like-for-like quotes only. Disabled markets
                            // and towns awaiting a first quote are not rent-free.
                            let difference = cost
                                .zip(c.living_cost())
                                .map_or(0, |(a, b)| a as i32 - b as i32);
                            let opportunity = c.opportunity().saturating_add_signed(4 * difference);
                            if opportunity < home + 5 {
                                return None;
                            }
                            lodging + (opportunity - home) * 2
                        } else {
                            lodging
                        }
                    } else if let Some(group) = request {
                        m.frontier.reception(c, group)?
                    } else {
                        c.total.open.iter().sum()
                    };
                    Some((k, m.id, route(c)?, score))
                })
                .max_by_key(|r| r.3);
            let Some((k, to, mut back, score)) = target else {
                continue;
            };
            let city = self.towns[i].as_mut().unwrap_or(live);
            let Some(party) = (if voluntary {
                city.volunteer(self.book.world_id, from, score)
            } else {
                city.world.society.depart(self.book.world_id, from)
            }) else {
                continue;
            };
            back.reverse();
            let n = party.roots().len();
            self.book.members[i].frontier.left += n as u64;
            self.book.members[i].frontier.note = format!("{n} left for Map {to}");
            self.book.members[k].frontier.note = format!("{n} travelling from Map {from}");
            self.book.journeys.push(Journey {
                from,
                to,
                elapsed: 0,
                held: false,
                voluntary,
                roads: [out, back],
                party,
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn town() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        let end = tile(123, 46).unwrap();
        c.author(creator::Action::Village, a, a).unwrap();
        c.edit(a, end, Road);
        c.edit(end, c.east_exit(), Road);
        c.trade_action(a, TradeAction::Gate).unwrap();
        for _ in 0..720 {
            c.step();
        }
        c
    }
    #[test]
    fn frontier_volunteer() -> Result<(), String> {
        let mut a = town();
        let before = a.total.people;
        assert!(a.volunteer(71, 1, 0).is_none());
        let party = a.volunteer(71, 1, 500).expect("adult");
        assert_eq!(before, a.total.people + 1);
        a.restore(&a.encode()?)?;
        let mut b = town();
        assert!(b.host_migrant(&party));
        assert_eq!(before + 1, b.total.people);
        b.restore(&b.encode()?)?;
        Ok(())
    }
    #[test]
    #[ignore = "360 live days of weather, commerce and migration"]
    fn dynamic_year() -> Result<(), String> {
        run_year(false, false)
    }
    #[test]
    #[ignore = "Housing markets across three connected towns"]
    fn housing_market_year() -> Result<(), String> {
        run_year(true, false)
    }
    #[test]
    #[ignore = "One live year with property development in three towns"]
    fn property_year() -> Result<(), String> {
        run_year(true, true)
    }
    fn run_year(housing: bool, development: bool) -> Result<(), String> {
        let mut realm = Realm::create(721);
        for id in 1..=3 {
            let mut c = town();
            c.finance_action(finance::Action::Markets)?;
            c.finance_action(finance::Action::Hiring)?;
            if housing {
                c.housing_policy(id != 1);
                if development {
                    c.development_policy();
                }
            }
            let mut cycle = crisis::Cycle::new(id);
            cycle.toggle_events(id);
            cycle.aid = true;
            c.world.finance.market.as_mut().unwrap().cycle = Some(cycle);
            realm.add(c, None)?;
            let m = realm.book.members.last_mut().unwrap();
            m.frontier.migration = true;
            m.frontier.voluntary = true;
            m.supply = Supply::Delegate;
        }
        let (mut w, mut c) = realm.activate(0)?;
        let mut events = BTreeMap::new();
        let mut totals = [[0i64; 4]; 3];
        let mut local = 0;
        let (mut grants, mut peak) = (0, 0);
        for day in 1..=360 {
            for _ in 0..DAY {
                w.step(&mut c);
            }
            let mut net = 0;
            for (i, row) in totals.iter_mut().enumerate() {
                let town = w.town(&c, i);
                if housing {
                    let m = town.world.finance.housing.as_ref().unwrap();
                    local += m.local_rent;
                    row[0] += m.rents;
                    row[1] += m.subsidy;
                    row[2] = m.purchases as i64;
                    row[3] = m.evictions as i64;
                }
                assert!(town.valid_finance() && town.world.economy.conserved());
                let state = town.cycle().unwrap();
                assert!(state.dynamic());
                net += state.transfer;
                grants += state.transfer.max(0);
                peak = peak.max(town.world.wealth.inequality().unwrap().1);
                if state.crop() == 0 || state.demand() == 20 {
                    *events.entry(state.cause()).or_insert(0usize) += 1;
                }
            }
            assert_eq!(net, 0);
            if day % 30 == 0 {
                (w, c) = w.stage(&c)?.activate((day / 30) % 3)?;
            }
        }
        let arrived = w
            .book
            .members
            .iter()
            .map(|m| m.frontier.arrived)
            .sum::<u64>();
        println!(
            "Severe town-days {events:?}, grants {grants}, peak Gini {peak}, arrivals {arrived}"
        );
        if housing {
            println!("Rent, aid, purchases and evictions {totals:?}");
            assert!(totals.iter().all(|r| r[0] > 0));
            assert_eq!(totals[0][1], 0);
        }
        if development {
            let mut data = [0u64; 4];
            for i in 0..3 {
                let town = w.town(&c, i);
                let m = town.world.finance.housing.as_ref().unwrap();
                data[0] += m.loans;
                data[1] += m.investments;
                data[2] += m.resales;
                data[3] += town
                    .world
                    .plots
                    .keys()
                    .map(|&id| u64::from(m.grade(id)))
                    .sum::<u64>();
            }
            println!("Mortgages, investments, resales, upgrades {data:?}, local rent {local}");
        }
        assert!(events.len() > 1);
        Ok(())
    }
    #[test]
    fn housing_market_move() -> Result<(), String> {
        let mut w = Realm::create(71);
        for price in [7, 2, 7] {
            let mut c = town();
            c.housing_policy(false);
            c.world.finance.price = price;
            c.housing_day();
            w.add(c, None)?;
            let f = &mut w.book.members.last_mut().unwrap().frontier;
            f.migration = true;
            f.voluntary = true;
        }
        let (mut w, mut c) = w.activate(0)?;
        assert_eq!(c.opportunity(), w.town(&c, 1).opportunity());
        assert!(c.living_cost() > w.town(&c, 1).living_cost());
        w.step(&mut c);
        let j = w.book.journeys.first().expect("cheaper lodging");
        assert_eq!((j.from, j.to), (1, 2));
        w.stage(&c)?;
        Ok(())
    }
    #[test]
    fn dynamic_migration() -> Result<(), String> {
        let mut w = Realm::create(71);
        for id in 1..=3 {
            let mut c = town();
            c.finance_action(finance::Action::Markets)?;
            let mut cycle = crisis::Cycle::new(id);
            cycle.toggle_events(id);
            c.world.finance.market.as_mut().unwrap().cycle = Some(cycle);
            w.add(c, None)?;
            let f = &mut w.book.members.last_mut().unwrap().frontier;
            f.migration = true;
            f.voluntary = true;
        }
        let (mut w, mut c) = w.activate(0)?;
        w.step(&mut c);
        assert!(w.book.journeys.is_empty());
        // Map 2 has better prospects than either otherwise identical town.
        for i in [0, 2] {
            let town = w.towns[i].as_mut().unwrap_or(&mut c);
            town.world.finance.hardship = town.world.finance.households.len() as u32;
        }
        w.migrate(&mut c);
        let j = w.book.journeys.first().expect("volunteer");
        assert!(j.voluntary);
        assert_eq!((j.from, j.to), (1, 2));
        let (mut w, mut c) = w.stage(&c)?.activate(1)?;
        for _ in 0..DAY {
            w.step(&mut c);
        }
        assert_eq!(w.book.members[1].frontier.arrived, 1);
        w.stage(&c)?;
        Ok(())
    }
    #[test]
    fn integration_reception_checks_work_and_shelter() -> Result<(), String> {
        let mut c = town();
        let f = Frontier::default();
        assert!(f.reception(&c, (3, 7, 0, 0)).is_some());
        c.crisis_action(crises::Action::Camps)?;
        assert!(f.reception(&c, (3, 7, 60, 0)).is_none());
        c.crisis_action(crises::Action::Camps)?;
        c.finance_action(finance::Action::Hiring)?;
        c.world.finance.firms.clear();
        assert!(f.reception(&c, (3, 7, 59, 6)).is_none());
        assert!(f.reception(&c, (3, 7, 60, 0)).is_some());
        assert!(f.reception(&c, (3, 7, 7, 7)).is_some());
        c.world.finance.arrears = 1;
        assert!(f.reception(&c, (3, 7, 7, 7)).is_none());
        Ok(())
    }
    #[test]
    fn disaster_family_crossing() -> Result<(), String> {
        disaster_crossing(None)
    }
    #[test]
    fn extended_family_crosses_and_reloads() -> Result<(), String> {
        disaster_crossing(Some(0b1111_1000))
    }
    fn disaster_crossing(ancestry: Option<u8>) -> Result<(), String> {
        let mut a = town();
        let home = *a.world.finance.households.keys().next().unwrap();
        let n = a.family(home).0;
        let saved = a.world.finance.households[&home].cash;
        if let Some(roots) = ancestry {
            for resident in a
                .world
                .economy
                .residents
                .values_mut()
                .filter(|r| r.home == home)
            {
                resident.ancestry = roots;
            }
        }
        a.quake(home, false, false);
        assert!(a.world.society.awaiting());
        let mut w = Realm::create(71);
        w.add(a, None)?;
        w.add(town(), None)?;
        for m in &mut w.book.members {
            m.frontier.migration = true;
        }
        let (mut w, mut a) = w.activate(0)?;
        w.step(&mut a);
        assert_eq!(w.book.journeys.len(), 1);
        assert_eq!(w.book.journeys[0].party.savings(), Some(saved));
        let (mut w, mut b) = w.stage(&a)?.activate(1)?;
        if let Some(roots) = ancestry {
            assert_eq!(
                w.book.journeys[0].roots(),
                vec![roots; n as usize].as_slice()
            );
        }
        for _ in 0..720 {
            w.step(&mut b);
        }
        assert_eq!(w.book.members[1].frontier.arrived, u64::from(n));
        w.stage(&b)?;
        Ok(())
    }
    #[test]
    fn frontier_crossing() -> Result<(), String> {
        let mut a = town();
        let mut w = Realm::create(71);
        let (&rid, r) = a.world.economy.residents.iter().next().unwrap();
        let home = r.home;
        let n = a.family(home).0;
        let saved = a.world.finance.households[&home].cash;
        a.edit(home, home, Erase);
        w.add(a, None)?;
        w.add(town(), None)?;
        for m in &mut w.book.members {
            m.frontier.migration = true
        }
        let (mut w, mut a) = w.activate(0)?;
        w.step(&mut a);
        assert_eq!(w.book.journeys.len(), 1);
        assert_eq!(w.book.journeys[0].party.savings(), Some(saved));
        assert!(w.detach(1).is_err());
        assert!(w.book.journeys[0].road(1).is_some());
        let (mut w, mut b) = w.stage(&a)?.activate(1)?;
        let gate = b.world.trade.gate.unwrap();
        b.trade_action(gate, TradeAction::Border)?;
        w.step(&mut b);
        assert_eq!(w.book.journeys[0].elapsed, 0);
        b.trade_action(gate, TradeAction::Border)?;
        for _ in 0..550 {
            w.step(&mut b);
        }
        assert!(w.book.journeys[0].road(2).is_some());
        for _ in 0..170 {
            w.step(&mut b);
        }
        assert!(w.book.journeys.is_empty());
        assert_eq!(w.book.members[1].frontier.arrived, u64::from(n));
        w.stage(&b)?;
        b.edit(tile(61, 47).unwrap(), tile(61, 49).unwrap(), Homes);
        for _ in 0..80 {
            w.step(&mut b);
        }
        assert!(b.world.economy.residents.keys().any(|&i| w
            .citizen(&b, 1, i)
            .is_some_and(|p| p.map == 1 && p.person == rid)));
        for _ in 0..720 {
            w.step(&mut b);
        }
        assert!(b.valid_finance() && w.town(&b, 0).valid_finance());
        w.stage(&b)?;
        Ok(())
    }
}
#[cfg(test)]
mod linked_transport {
    use super::*;
    #[test]
    fn trade_and_resettlement_share_the_border() -> Result<(), String> {
        let mut w = Realm::create(91);
        let mut c = super::tests::town();
        c.world.economy.spares = 100;
        let home = c.world.economy.residents.values().next().unwrap().home;
        let n = c.family(home).0;
        c.edit(home, home, Erase);
        w.add(c, None)?;
        w.add(super::tests::town(), None)?;
        let key = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Tools,
        };
        for i in 0..2 {
            w.book.members[i].frontier.migration = true;
            w.book.active = i;
            w.book.adjust(key, 0, 10)?;
        }
        let (mut w, mut a) = w.activate(0)?;
        w.step(&mut a);
        assert_eq!(w.book.journeys.len(), 1);
        assert!(w.book.line(key).load.is_some());
        let (mut w, mut b) = w.stage(&a)?.activate(1)?;
        let gate = b.world.trade.gate.unwrap();
        b.trade_action(gate, TradeAction::Border)?;
        for _ in 0..8 {
            w.step(&mut b);
        }
        assert!(w.book.journeys[0].held);
        assert_eq!(w.book.journeys[0].elapsed, 0);
        assert_eq!(w.book.line(key).load.unwrap().elapsed, 0);
        let (mut w, mut b) = w.stage(&b)?.activate(1)?;
        b.trade_action(gate, TradeAction::Border)?;
        for _ in 0..DAY {
            w.step(&mut b);
        }
        assert_eq!(w.book.members[1].frontier.arrived, u64::from(n));
        assert!(w.book.journeys.is_empty());
        assert!(w.book.line(key).load.is_none());
        assert_eq!(w.book.members[0].away.outgoing, 10);
        w.stage(&b)?;
        Ok(())
    }
}
#[test]
fn watching_a_different_map_cannot_change_the_economy() -> Result<(), String> {
    let mut realm = Realm::create(93);
    for i in 0..4 {
        let mut c = tests::town();
        if i == 0 {
            let home = c.world.economy.residents.values().next().unwrap().home;
            c.edit(home, home, Erase);
        }
        c.world.economy.spares = 100;
        realm.add(c, None)?;
        realm.book.members[i].frontier.migration = true;
    }
    for i in 0..4 {
        let j = (i + 1) % 4;
        let k = Key {
            from: i as u64 + 1,
            to: j as u64 + 1,
            cargo: Cargo::Tools,
        };
        for member in [i, j] {
            realm.book.active = member;
            realm.book.adjust(k, 0, 10)?;
        }
    }
    let (mut realm, mut live) = realm.activate(0)?;
    let (mut watched, mut city) = realm.stage(&live)?.activate(3)?;
    for tick in 1..=DAY + 20 {
        realm.step(&mut live);
        watched.step(&mut city);
        if tick % 120 == 1 {
            let next = (watched.book.active + 1) % 4;
            (watched, city) = watched.stage(&city)?.activate(next)?;
        }
        if tick == 1 {
            assert_eq!(realm.book.journeys.len(), 1);
            assert!(realm.book.lines.iter().all(|line| line.load.is_some()));
        }
        if tick % 120 == 1 || tick == DAY + 20 {
            for j in 0..4 {
                assert!(
                    realm.town(&live, j).world == watched.town(&city, j).world,
                    "town {j} diverged at {tick}"
                );
            }
            // The report read cursor depends on the observer. Everything
            // else, including people, diplomacy, journeys and cargo, must match.
            let normalized = |mut b: Book| {
                b.active = 0;
                // Only the replay passes through disk and has frame offsets.
                b.sizes.clear();
                for m in &mut b.members {
                    m.away = Report::default();
                    m.report = Report::default();
                }
                serde_json::to_vec(&b).unwrap()
            };
            assert!(
                normalized(realm.book.clone()) == normalized(watched.book.clone()),
                "book diverged at {tick}"
            );
        }
    }
    assert!(realm.book.journeys.is_empty());
    assert!(realm.book.members.iter().any(|m| m.frontier.arrived > 0));
    Ok(())
}
