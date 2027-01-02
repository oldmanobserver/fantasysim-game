//! A second founding travels with the original family and its finite cargo.
use super::*;
mod trail;
mod volunteer;
use settlers::{Camp, Scenario, Stores};
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow::province) struct Column {
    from: u16,
    start: u64,
    due: u64,
    grant: i64,
    party: Camp,
    passport: Option<society::Passport>,
    savings: i64,
    returning: bool,
    vehicle: Option<Conveyance>,
    #[serde(default)]
    trail: Option<trail::Trail>,
}
impl Column {
    pub(in crate::meadow::province) fn headcount(&self) -> u64 {
        self.party.people.len() as u64
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Charter {
    pub family: Option<u64>,
    pub wagon: Option<bool>,
    /// None uses the scenario offer. Zero is an explicit unfunded expedition.
    pub percent: Option<u8>,
}
impl Charter {
    fn grant(self, c: &City, light: bool) -> i64 {
        let cash = c.world.finance.cash.min(c.world.finance.available()).max(0);
        let percent = self.percent.unwrap_or(if light { 10 } else { 20 }).min(100);
        cash / 100 * i64::from(percent) + (cash % 100) * i64::from(percent) / 100
    }
}
impl City {
    pub fn charter_candidates(&self, plan: Charter) -> Vec<(u64, String)> {
        if !self.town_sponsor() {
            return self.expedition_families();
        }
        if !self.world.society.permits_migration() {
            return vec![];
        }
        let offer = (plan.grant(self, false) / 12).min(250) as u32;
        self.willing_volunteers(offer)
            .into_iter()
            .map(|id| (id, self.resident_name(id)))
            .collect()
    }
    pub fn expedition_families(&self) -> Vec<(u64, String)> {
        let Some(camp) = &self.world.camp else {
            return vec![];
        };
        let mut candidates = BTreeMap::new();
        for p in camp
            .people
            .values()
            .filter(|p| p.adult() && p.injured_until <= camp.hours)
        {
            candidates.entry(p.family).or_insert_with(|| p.name.clone());
        }
        candidates.into_iter().collect()
    }
}
impl City {
    pub fn settlement_population(&self) -> u64 {
        u64::from(self.total.people)
            + self
                .world
                .camp
                .as_ref()
                .map_or(0, |c| c.people.len() as u64)
    }
    pub fn founding_arrival(&self, to: u16) -> Option<u64> {
        Some(
            self.province
                .as_ref()?
                .state
                .columns
                .get(&to)?
                .due
                .saturating_sub(self.region_tick())
                * 2,
        )
    }
    pub(in crate::meadow::province) fn columns_valid(&self) -> bool {
        let p = self.province.as_ref().unwrap();
        let mut travelling = std::collections::BTreeSet::new();
        p.state.columns.iter().all(|(&to, x)| {
            let Some(c) = self.regional_city(x.from) else {
                return false;
            };
            let family = &x.party;
            to < p.state.size.side().pow(2)
                && !p.state.epochs.contains_key(&to)
                && x.start <= self.region_tick()
                && x.due > self.region_tick()
                && x.route_valid(p.state.size, to, self.region_tick())
                && (0..finance::LIMIT).contains(&x.grant)
                && (0..finance::LIMIT).contains(&x.savings)
                && x.passport
                    .is_none_or(|p| p.world > 0 && p.map > 0 && p.person > 0 && x.headcount() == 1)
                && x.vehicle.as_ref().is_none_or(|v| {
                    v.sound()
                        && v.rescue.is_none()
                        && !v.private
                        && !v.barge
                        && v.body == economy::production::Good::Wagon
                        && x.passport.is_some()
                })
                && family.valid()
                && family.site < PLANE
                && family.scenario == Scenario::Sponsored
                && family.people.values().any(|s| s.adult())
                && family.people.keys().all(|id| {
                    *id > 0
                        && *id <= c.world.economy.next_id
                        && travelling.insert((x.from, *id))
                        && !c.world.economy.residents.contains_key(id)
                        && c.world
                            .camp
                            .as_ref()
                            .is_none_or(|camp| !camp.people.contains_key(id))
                })
        })
    }
    fn pack(&self, to: u16, light: bool, plan: Charter) -> Result<(Camp, Column), String> {
        let size = self.region_size().ok_or("No region")?;
        let from = self.district_number();
        let n = size.side();
        if !self.region_independent()
            || self.regional_city(to).is_some()
            || self.founding_arrival(to).is_some()
            || to >= n * n
        {
            return Err("Choose unsettled land".into());
        }
        let steps = (from / n).abs_diff(to / n) + (from % n).abs_diff(to % n);
        let mut home = self
            .world
            .camp
            .clone()
            .ok_or("No available founding families")?;
        if home.cargo != Stores::default() {
            return Err("Finish unloading first".into());
        }
        let mut volunteers = home
            .people
            .values()
            .filter(|p| p.adult() && p.injured_until <= home.hours);
        let family = if let Some(family) = plan.family {
            volunteers.find(|p| p.family == family)
        } else if light {
            volunteers.next()
        } else {
            volunteers.next_back()
        }
        .ok_or("No fit adult available")?
        .family;
        let count = home.people.values().filter(|p| p.family == family).count() as u32;
        let team = u32::from(
            plan.wagon.unwrap_or(!light)
                && home.stores.horses > 0
                && home.stores.wagons > 0
                && home.stores.fodder >= 2,
        );
        if plan.wagon == Some(true) && team == 0 {
            return Err("Need a wagon, horse and fodder".into());
        }
        let duration = u64::from(steps) * if team > 0 { 5 } else { 8 };
        let days = duration.div_ceil(720) as u32;
        let travel_food = count * days;
        let travel_water = (count + team * 10) * days;
        if home.pitched > 1 && home.stores.tents == 0 {
            home.pitched -= 1;
            home.stores.tents += 1;
        }
        let cargo = Stores {
            food: travel_food + count * if light { 1 } else { 3 },
            water: travel_water + count,
            tools: 1,
            seed: if light { 1 } else { 2 },
            fuel: 2,
            horses: team,
            wagons: team,
            fodder: team * (days + 1),
            tents: home.stores.tents.min(1),
            ..Default::default()
        };
        let site = tile(38, 48).unwrap();
        let mut party = home.split(family, site, cargo)?;
        // Pack trail rations separately at departure. Only the balance arrives.
        party.cargo.food -= travel_food;
        party.cargo.water -= travel_water;
        party.cargo.fodder -= team * days;
        let now = self.region_tick();
        Ok((
            home,
            Column {
                from,
                start: now,
                due: now + duration,
                grant: plan.grant(self, light),
                passport: None,
                savings: 0,
                returning: false,
                vehicle: None,
                trail: None,
                party,
            },
        ))
    }
    pub fn sponsor_preview(&self, to: u16) -> Result<String, String> {
        self.departure_plan(to, false)
    }
    pub fn departure_plan(&self, to: u16, light: bool) -> Result<String, String> {
        self.preview_charter(to, light, Charter::default())
    }
    pub fn preview_charter(&self, to: u16, light: bool, plan: Charter) -> Result<String, String> {
        if self.town_sponsor() {
            let x = self.clone().mature_party(to, light, plan)?;
            let (&id, adult) = x.party.people.iter().next().unwrap();
            let work = self
                .world
                .economy
                .residents
                .get(&id)
                .and_then(|r| r.job)
                .map_or(String::new(), |j| format!(" -job {j}"));
            return Ok(format!(
                "{}{work} / {} food / {} crowns / {}",
                adult.name,
                x.party.cargo.food,
                x.grant,
                if x.vehicle.is_some() { "wagon" } else { "foot" }
            ));
        }
        let (_, x) = self.pack(to, light, plan)?;
        let name = &x.party.people.values().next().unwrap().name;
        Ok(format!(
            "{name} +{} / {} food / {} crowns / {} min",
            x.headcount() - 1,
            x.party.cargo.food,
            x.grant,
            2 * (x.due - x.start)
        ))
    }
    pub fn sponsor_colony(&mut self, to: u16) -> Result<(), String> {
        self.send_expedition(to, false)
    }
    pub fn send_expedition(&mut self, to: u16, light: bool) -> Result<(), String> {
        self.send_charter(to, light, Charter::default())
    }
    pub fn send_charter(&mut self, to: u16, light: bool, plan: Charter) -> Result<(), String> {
        if !self.region_independent()
            || self.survey(to).is_none()
            || self.regional_city(to).is_some()
            || self.founding_arrival(to).is_some()
        {
            return Err("Select unsettled land".into());
        }
        let route = self.trail_to(to)?;
        let mut column = if self.town_sponsor() {
            self.mature_party(to, light, plan)?
        } else {
            let (home, column) = self.pack(to, light, plan)?;
            self.world.camp = Some(home);
            column
        };
        column.start_trail(route);
        self.world.finance.cash -= column.grant;
        self.world.finance.outside += column.grant;
        self.province
            .as_mut()
            .unwrap()
            .state
            .columns
            .insert(to, column);
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
    pub fn expedition_report(&self, to: u16) -> Option<String> {
        let x = self.province.as_ref()?.state.columns.get(&to)?;
        let (here, paused) = x.place();
        let status = if paused {
            "Resting"
        } else if x.returning {
            "Returning"
        } else {
            "Outbound"
        };
        let cargo = x.party.cargo;
        let mode = if x.vehicle.is_some() || cargo.wagons > 0 {
            "wagon"
        } else {
            "foot"
        };
        Some(format!(
            "{status} #{}/{mode} / {} people / {} food / {} kg / {} tools / {} seed / {} horses / {} crowns",
            here + 1,x.headcount(),cargo.food,cargo.kg(),cargo.tools,cargo.seed,cargo.horses,x.grant+x.savings
        ))
    }
    pub fn expedition_outbound(&self, to: u16) -> bool {
        self.province
            .as_ref()
            .and_then(|p| p.state.columns.get(&to))
            .is_some_and(|x| !x.returning && x.from == self.district_number())
    }
    pub fn recall_expedition(&mut self, to: u16) -> Result<(), String> {
        if !self.expedition_outbound(to) {
            return Err("Recall at the departure town before arrival".into());
        }
        let now = self.region_tick();
        let column = self
            .province
            .as_mut()
            .unwrap()
            .state
            .columns
            .get_mut(&to)
            .unwrap();
        let ticks = column.travelled(now);
        let rations = column.headcount() as u32 * ticks.div_ceil(720) as u32;
        column.party.cargo.food = column
            .party
            .cargo
            .food
            .checked_sub(rations)
            .ok_or("Too little food for a safe return")?;
        column.returning = true;
        column.start = now;
        column.due = now + ticks;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }
    fn repatriate(&mut self, x: Column) {
        let f = &mut self.world.finance;
        f.cash += x.grant + x.savings;
        f.outside -= x.grant + x.savings;
        if let Some(mut v) = x.vehicle {
            v.rest_until = self.region_tick() + 20;
            self.world.creator.depot.push(v);
        }
        let mut party = x.party;
        if let Some(identity) = x.passport {
            let id = *party.people.keys().next().unwrap();
            self.world.society.register_founder(id, identity);
        }
        if let Some(camp) = &mut self.world.camp {
            camp.people.append(&mut party.people);
            camp.village.grain.append(&mut party.village.grain);
            let cargo = party.cargo;
            let home = &mut camp.cargo;
            home.food += cargo.food;
            home.water += cargo.water;
            home.tools += cargo.tools;
            home.seed += cargo.seed;
            home.fuel += cargo.fuel;
            home.horses += cargo.horses;
            home.wagons += cargo.wagons;
            home.livestock += cargo.livestock;
            home.fodder += cargo.fodder;
            home.tents += cargo.tents;
            home.cloth += cargo.cloth;
            home.timber += cargo.timber;
        } else {
            party.winter.late_days = ((self.region_tick() / 720) % 360) as u32;
            self.world.camp = Some(party);
        }
        self.undo.clear();
        self.redo.clear();
    }
    pub(super) fn land_colonies(&mut self) {
        self.advance_trails();
        let active = self.district_number();
        let now = self.region_tick();
        let Some(p) = &mut self.province else {
            return;
        };
        let ready: Vec<_> = p
            .state
            .columns
            .iter()
            .filter_map(|(&k, x)| (x.due <= now).then_some(k))
            .collect();
        for to in ready {
            let column = self
                .province
                .as_mut()
                .unwrap()
                .state
                .columns
                .remove(&to)
                .unwrap();
            if column.returning {
                self.enter_district(column.from)
                    .expect("registered sponsor");
                self.repatriate(column);
                self.enter_district(active).expect("observed district");
                continue;
            }
            let origin = self.regional_city(column.from).unwrap();
            let paced = origin.world.settlement_source.is_some();
            let identities: Vec<_> = column
                .party
                .people
                .keys()
                .map(|&id| {
                    (
                        id,
                        origin.world.society.passport(
                            1 + u64::from(origin.world.seed),
                            1 + u64::from(column.from),
                            id,
                        ),
                    )
                })
                .collect();
            self.enter_district(to).expect("reserved district");
            for (id, identity) in identities {
                self.world.society.register_founder(id, identity);
            }
            let f = &mut self.world.finance;
            let capital = column.grant + column.savings;
            f.outside += f.cash - capital;
            f.cash = capital;
            self.world.economy.next_id = *column.party.people.last_key_value().unwrap().0;
            if let Some(passport) = column.passport {
                self.world
                    .society
                    .register_founder(self.world.economy.next_id, passport);
            }
            if let Some(mut v) = column.vehicle {
                v.rest_until = now + 20;
                v.owner = column.party.site;
                self.world.creator.depot.push(v);
            }
            let mut party = column.party;
            party.winter.late_days = ((now / 720) % 360) as u32;
            if paced {
                self.accept_sponsorship();
            }
            self.world.camp = Some(party);
            self.enter_district(active)
                .expect("return to watching district");
        }
    }
}
#[test]
fn two_foundings_share_people_money_and_travel_time() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let site = tile(38, 48).unwrap();
    c.world.camp = Some(Camp::new(Scenario::Wilderness, &mut c, site, 1)?);
    for _ in 0..120 {
        c.step();
    }
    let from = c.district_number();
    let to = from + 1;
    let cash = c.world.finance.cash;
    let food = c.world.camp.as_ref().unwrap().stores.food;
    c.sponsor_colony(to)?;
    assert!(c.sponsor_colony(to).is_err() && c.enter_district(to).is_err());
    assert_eq!(c.region_totals(), (1, 6));
    assert_eq!(c.settlement_population(), 3);
    c.restore(&c.encode()?)?;
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(c.region_totals(), (2, 6));
    let other = c.regional_city(to).unwrap();
    assert_eq!(other.world.finance.cash + c.world.finance.cash, cash);
    let new = other.world.camp.as_ref().unwrap();
    assert_eq!(new.people.len(), 3);
    assert_eq!(
        new.cargo.food + c.world.camp.as_ref().unwrap().stores.food + 3,
        food
    );
    c.enter_district(to)?;
    c.restore(&c.encode()?)?;
    Ok(())
}

#[test]
fn choose_a_smaller_grant_and_different_family() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    for _ in 0..120 {
        c.step();
    }
    let to = c.district_number() + 1;
    let (_, standard) = c.pack(to, false, Charter::default())?;
    let (_, light) = c.pack(to, true, Charter::default())?;
    assert!(light.grant < standard.grant && light.party.cargo.food < standard.party.cargo.food);
    assert_ne!(light.party.people, standard.party.people);
    let family = light.party.people.values().next().unwrap().family;
    let plan = Charter {
        family: Some(family),
        wagon: Some(false),
        percent: Some(5),
    };
    let before = c.encode()?;
    let (_, x) = c.pack(to, false, plan)?;
    assert_eq!(x.party.people, light.party.people);
    assert_eq!(x.grant, c.world.finance.cash / 20);
    assert!(c
        .send_charter(
            to,
            false,
            Charter {
                family: Some(u64::MAX),
                ..plan
            }
        )
        .is_err());
    assert_eq!(before, c.encode()?);
    c.send_expedition(to, true)?;
    c.restore(&c.encode()?)?;
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(
        c.regional_city(to)
            .unwrap()
            .world
            .camp
            .as_ref()
            .unwrap()
            .cargo,
        light.party.cargo
    );
    Ok(())
}

#[test]
fn recall_keeps_time_population_and_unconsumed_stock() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    for _ in 0..120 {
        c.step();
    }
    let cash = c.world.finance.cash;
    let food = c.world.camp.as_ref().unwrap().stores.food;
    let to = c.district_number() + 1;
    c.sponsor_colony(to)?;
    for _ in 0..3 {
        c.step();
    }
    c.recall_expedition(to)?;
    assert_eq!(c.founding_arrival(to), Some(6));
    assert!(c.recall_expedition(to).is_err());
    c.restore(&c.encode()?)?;
    for _ in 0..3 {
        c.step();
    }
    assert_eq!(c.region_totals(), (1, 6));
    assert!(c.regional_city(to).is_none());
    assert_eq!(c.world.finance.cash, cash);
    let party = c.world.camp.as_ref().unwrap();
    assert_eq!(party.cargo.food + party.stores.food + 6, food);
    c.restore(&c.encode()?)
}

#[test]
fn base_game_review() -> Result<(), String> {
    // Exercise normal placement and clock paths, with one explicitly authored asset set.
    // The Village template supplies two coaches, a freight wagon, a river wagon and their
    // teams. Neither market gets a stock injection. The colony receives no template.
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let at = |x, z| tile(x, z).unwrap();
    let home = c.district_number();
    let to = home + 1;
    c.world.camp = Some(Camp::new(Scenario::Wilderness, &mut c, at(38, 48), 1)?);
    let founders = c.world.camp.as_ref().unwrap().people.clone();
    for _ in 0..120 {
        c.step();
    }
    assert_eq!(c.settlement_population(), founders.len() as u64);
    c.restore(&c.encode()?)?;
    let a = at(94, 46);
    c.author(creator::Action::Village, a, a)?;
    c.edit(at(109, 46), at(123, 46), Road);
    let serial = c
        .world
        .creator
        .depot
        .iter()
        .find(|v| v.body == economy::production::Good::Wagon && !v.barge)
        .ok_or("Template lacks a freight wagon")?
        .team
        .serial;
    let mut outgoing = None;
    for i in 0..720 * 10 {
        c.step();
        if i % 30 != 0 || !c.town_sponsor() {
            continue;
        }
        let Some(market) = terminal(&c, true) else {
            continue;
        };
        let meals = c.world.economy.stock[&market];
        let count = c.region_totals().1;
        if c.sponsor_colony(to).is_ok() {
            assert_eq!(c.region_totals().1, count);
            assert_eq!(c.world.economy.stock[&market] + 6, meals);
            let column = &c.province.as_ref().unwrap().state.columns[&to];
            assert_eq!(column.vehicle.as_ref().unwrap().team.serial, serial);
            let (&who, person) = column.party.people.first_key_value().unwrap();
            assert_eq!(person.ancestry, founders[&who].ancestry);
            assert!(founders[&who].adult());
            assert!(!c.world.economy.residents.contains_key(&who));
            assert!(!c
                .world
                .creator
                .depot
                .iter()
                .any(|v| v.team.serial == serial));
            outgoing = Some((who, person.name.clone()));
            break;
        }
    }
    let (migrant, name) = outgoing.ok_or("No founding volunteer")?;
    assert!(c.enter_district(to).is_err());
    c.restore(&c.encode()?)?;
    for _ in 0..8 {
        c.step();
    }
    c.enter_district(to)?;
    let party = c.world.camp.as_ref().unwrap();
    assert_eq!(party.people[&migrant].name, name);
    assert_eq!(party.cargo.food, 5);
    assert_eq!(c.world.creator.depot.len(), 1);
    assert_eq!(c.world.creator.depot[0].team.serial, serial);
    let passport = c.world.society.passport(999, 999, migrant);
    assert_eq!(
        (passport.map, passport.person),
        (u64::from(home) + 1, migrant)
    );
    for (kind, x, z, end_x, end_z) in [
        (Road, 0, 46, 20, 46),
        (Homes, 6, 47, 12, 48),
        (Farms, 13, 47, 16, 50),
        (Commerce, 17, 47, 18, 48),
        (Industry, 19, 47, 20, 48),
    ] {
        assert!(c.edit(at(x, z), at(end_x, end_z), kind) > 0);
    }
    for i in 0..720 * 10 {
        c.step();
        if i % 30 == 0 && c.quote_grain(home).is_ok() {
            break;
        }
    }
    assert!(c.world.economy.residents.contains_key(&migrant));
    assert!(c.world.economy.produced > 0);
    // Use the game history projection to reach winter, then resume live street ticks.
    for map in [home, to] {
        c.enter_district(map)?;
        c.project(270, None);
        assert!(matches!(c.weather(), "Hard frost" | "Snow"));
    }
    c.restore(&c.encode()?)?;
    let source = terminal(&c, true).ok_or("No source market")?;
    let meals = c.world.economy.stock[&source];
    let received = c.regional_city(home).unwrap().world.economy.realm_in;
    let funds = c.world.finance.cash;
    let buyer = c.regional_city(home).unwrap().world.finance.cash;
    let w = c.send_grain(home)?;
    assert_eq!(c.world.economy.stock[&source] + w.units, meals);
    assert_eq!(c.world.finance.cash, funds + i64::from(w.price));
    assert_eq!(
        c.regional_city(home).unwrap().world.finance.cash,
        buyer - i64::from(w.price)
    );
    let rig = c.rigs().iter().find(|r| r.carrying(w)).unwrap();
    let driver = rig.driver.unwrap();
    assert!(c.world.economy.residents.contains_key(&driver));
    assert_eq!(rig.vehicle.as_ref().unwrap().team.serial, serial);
    let cut = at(0, 46);
    assert!(rig.road.contains(&(to, cut)));
    assert_eq!(c.edit(cut, cut, Erase), 1);
    assert!(c.journey_path(to, home).is_none());
    let mut other = c.clone();
    other.enter_district(home)?;
    while c.region_tick() < w.due + 30 {
        c.step();
        other.step();
    }
    let rig = c.rigs().iter().find(|r| r.carrying(w)).unwrap();
    assert_eq!(rig.road[rig.index + 1], (to, cut));
    assert_eq!(
        c.regional_city(home).unwrap().world.economy.realm_in,
        received
    );
    c.restore(&c.encode()?)?;
    other.enter_district(to)?;
    assert!(
        c.encode()? == other.encode()?,
        "Observer changed the stranded convoy"
    );
    for t in [&mut c, &mut other] {
        assert_eq!(t.edit(cut, cut, Road), 1);
    }
    other.enter_district(home)?;
    for _ in 0..180 {
        c.step();
        other.step();
    }
    other.enter_district(to)?;
    let receipt = c.last_delivery(home).ok_or("No restored delivery")?;
    assert!(receipt.contains(&format!(
        "{} grain from #{} / {} crowns",
        w.units,
        to + 1,
        w.price
    )));
    assert_eq!(
        c.regional_city(home).unwrap().world.economy.realm_in,
        received + u64::from(w.units)
    );
    assert!(!c.world.passengers.contains(&driver));
    assert!(c
        .world
        .creator
        .depot
        .iter()
        .any(|v| v.team.serial == serial));
    for map in [home, to] {
        let town = c.regional_city(map).unwrap();
        assert!(town.world.economy.conserved() && town.valid_finance());
    }
    assert!(c.encode()? == other.encode()?, "Observer changed recovery");
    c.restore(&c.encode()?)?;
    assert_eq!(c.last_delivery(home), Some(receipt));
    Ok(())
}

#[test]
fn phase403_paced_sponsor_transfers_only_its_actual_party() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    c.begin_frontier(0)?;
    for _ in 0..120 {
        c.step();
    }
    let to = c.district_number() + 1;
    c.sponsor_colony(to)?;
    assert_eq!(c.settlement_population(), 3);
    let cargo = c.expedition_report(to).unwrap();
    assert!(cargo.contains("tools") && cargo.contains("seed"));
    c.restore(&c.encode()?)?;
    assert_eq!(c.expedition_report(to).unwrap(), cargo);
    for _ in 0..8 {
        c.step();
    }
    assert_eq!(c.region_totals(), (2, 6));
    let child = c.regional_city(to).unwrap();
    assert_eq!(child.world.settlement_source.as_ref().unwrap().waiting(), 0);
    assert!(child.world.works.is_some());
    c.restore(&c.encode()?)?;
    recall_keeps_time_population_and_unconsumed_stock()
}

#[test]
fn phase404_sponsored_supply_review() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    c.begin_frontier(0)?;
    for _ in 0..120 {
        c.step();
    }
    let to = c.district_number() + 1;
    let plan = Charter {
        family: None,
        wagon: Some(false),
        percent: Some(5),
    };
    let (home, column) = c.pack(to, false, plan)?;
    let opening = c.world.finance.cash;
    c.send_charter(to, false, plan)?;
    assert_eq!(c.world.camp.as_ref().unwrap().stores, home.stores);
    assert_eq!(c.world.finance.cash + column.grant, opening);
    c.restore(&c.encode()?)?;
    for _ in 0..8 {
        c.step();
    }
    let child = c.regional_city(to).ok_or("Did not reach colony")?;
    let arrived = child.world.camp.as_ref().unwrap();
    assert_eq!(arrived.people, column.party.people);
    assert_eq!(arrived.cargo, column.party.cargo);
    assert_eq!(child.world.finance.cash, column.grant);
    assert!(c.recall_expedition(to).is_err());
    assert_eq!(c.region_totals(), (2, 6));
    Ok(())
}
