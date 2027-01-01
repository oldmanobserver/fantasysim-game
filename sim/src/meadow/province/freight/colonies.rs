//! A second founding travels with the original family and its finite cargo.
use super::*;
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
}
impl Column {
    pub(in crate::meadow::province) fn headcount(&self) -> u64 {
        self.party.people.len() as u64
    }
}
fn grant(c: &City, light: bool) -> i64 {
    (c.world.finance.cash.min(c.world.finance.available()) / if light { 10 } else { 5 }).max(0)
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
                && x.due.saturating_sub(x.start) <= u64::from(p.state.size.side()) * 16
                && (0..finance::LIMIT).contains(&x.grant)
                && (0..finance::LIMIT).contains(&x.savings)
                && x.passport
                    .is_none_or(|p| p.world > 0 && p.map > 0 && p.person > 0 && x.headcount() == 1)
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
    fn pack(&self, to: u16, light: bool) -> Result<(Camp, Column), String> {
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
        let family = if light {
            volunteers.next()
        } else {
            volunteers.next_back()
        }
        .ok_or("No fit adult available")?
        .family;
        let count = home.people.values().filter(|p| p.family == family).count() as u32;
        let team = u32::from(
            !light && home.stores.horses > 0 && home.stores.wagons > 0 && home.stores.fodder >= 2,
        );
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
                grant: grant(self, light),
                passport: None,
                savings: 0,
                party,
            },
        ))
    }
    pub fn sponsor_preview(&self, to: u16) -> Result<String, String> {
        self.departure_plan(to, false)
    }
    pub fn departure_plan(&self, to: u16, light: bool) -> Result<String, String> {
        if self.town_sponsor() {
            self.reserve_food(light)?;
            return Ok(format!(
                "Volunteer / {} meals / {} crowns",
                if light { 4 } else { 6 },
                grant(self, light)
            ));
        }
        let (_, x) = self.pack(to, light)?;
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
        if !self.region_independent()
            || self.survey(to).is_none()
            || self.regional_city(to).is_some()
            || self.founding_arrival(to).is_some()
        {
            return Err("Select unsettled land".into());
        }
        let column = if self.town_sponsor() {
            self.mature_party(to, light)?
        } else {
            let (home, column) = self.pack(to, light)?;
            self.world.camp = Some(home);
            column
        };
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
    pub(super) fn land_colonies(&mut self) {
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
            self.enter_district(to).expect("reserved district");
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
            let mut party = column.party;
            party.winter.late_days = ((now / 720) % 360) as u32;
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
    let (_, standard) = c.pack(to, false)?;
    let (_, light) = c.pack(to, true)?;
    assert!(light.grant < standard.grant && light.party.cargo.food < standard.party.cargo.food);
    assert_ne!(light.party.people, standard.party.people);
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
