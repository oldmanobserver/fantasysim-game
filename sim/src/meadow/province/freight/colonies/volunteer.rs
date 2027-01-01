//! Settlement sponsorship by an established town. Migration uses the existing
//! adult eligibility and kinship checks. A rejected offer has no side effects.
use super::*;
use economy::production::Good;

impl City {
    pub fn town_sponsor(&self) -> bool {
        self.total.people > 0 && self.world.camp.as_ref().is_none_or(|c| c.people.is_empty())
    }
    pub(super) fn reserve_food(&self, light: bool) -> Result<Id, String> {
        terminal(self, true)
            .filter(|i| {
                self.world.economy.stock[i] >= (if light { 4 } else { 6 }) + self.total.people
            })
            .ok_or_else(|| "Keep local meals in reserve".into())
    }
    fn pull_equipment(&mut self, g: Good) -> u32 {
        let p = &mut self.world.economy.production;
        let source = p
            .lots
            .values()
            .find(|l| l.good == g && p.available(l.place, g) > 0)
            .map(|l| l.place);
        u32::from(source.is_some_and(|site| p.take_goods(site, g, 1)))
    }
    pub(super) fn mature_party(
        &mut self,
        to: u16,
        light: bool,
        plan: Charter,
    ) -> Result<Column, String> {
        let source = self.reserve_food(light)?;
        let provisions = if light { 4 } else { 6 };
        let from = self.district_number();
        let side = self.region_size().ok_or("Select a region")?.side();
        let steps = (from / side).abs_diff(to / side) + (from % side).abs_diff(to % side);
        let now = self.region_tick();
        let grant = plan.grant(self, light);
        if !self.world.society.permits_migration() {
            return Err("Migration is closed".into());
        }
        // Dry run on just this town. Preserve the real name before the
        // potential migrant's original household releases their local ID.
        let atlas = self.province.take();
        let mut trial = self.clone();
        self.province = atlas;
        let score = (grant / 12).min(250) as u32;
        let migrant = trial
            .invite_volunteer(
                1 + u64::from(self.world.seed),
                1 + u64::from(from),
                score,
                plan.family,
            )
            .ok_or("No adult volunteered for this offer")?;
        let (id, age_days, savings) = migrant.frontier_member();
        let ancestry = migrant.roots()[0];
        let job = self
            .world
            .economy
            .residents
            .get(&id)
            .and_then(|p| p.job)
            .and_then(|j| self.world.lots.get(&j))
            .map(|l| l.kind);
        let settler = settlers::Settler {
            family: id,
            name: self.resident_name(id),
            ancestry,
            age_days,
            skill: match job {
                Some(Farms) => settlers::Skill::Gardening,
                Some(Industry) => settlers::Skill::Carpentry,
                _ => settlers::Skill::Foraging,
            },
            tradition: settlers::Tradition::inherited(ancestry, 0),
            clothing: true,
            duty: Default::default(),
            fatigue: 0,
            injured_until: 0,
        };
        *trial
            .world
            .economy
            .stock
            .get_mut(&source)
            .ok_or("Market unavailable")? -= provisions;
        trial.world.economy.realm_out += u64::from(provisions);
        // The original wagon and horse remain one asset across the frontier.
        // They enter the new depot rather than being duplicated in camp stock.
        let mut vehicle = if !plan.wagon.unwrap_or(!light) {
            None
        } else {
            trial.checkout(trial.district_number(), false, false)
        };
        if plan.wagon == Some(true) && vehicle.is_none() {
            return Err("Need an available wagon team".into());
        }
        if let Some(v) = &mut vehicle {
            trial.fit_canopy(v);
        }
        let duration = u64::from(steps) * if vehicle.is_some() { 5 } else { 8 };
        let days = duration.div_ceil(720) as u32;
        let cargo = Stores {
            food: provisions - days,
            tools: trial.pull_equipment(Good::Axe),
            tents: trial.pull_equipment(Good::Tent),
            seed: trial.pull_equipment(Good::Seed),
            water: trial.pull_equipment(Good::Water),
            fuel: trial.pull_equipment(Good::Timber),
            ..Default::default()
        };
        let party = Camp::party(
            Scenario::Sponsored,
            tile(38, 48).unwrap(),
            BTreeMap::from([(id, settler)]),
            cargo,
        )?;
        trial.province = self.province.take();
        *self = trial;
        Ok(Column {
            from,
            start: now,
            due: now + duration,
            vehicle,
            trail: None,
            grant,
            party,
            passport: Some(migrant.identities[0]),
            savings,
            returning: false,
        })
    }
}

#[test]
fn established_town_sends_an_eligible_adult() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 {
        c.step();
    }
    let from = c.district_number();
    let to = from + 1;
    let market = terminal(&c, true).ok_or("Market missing")?;
    *c.world.economy.stock.get_mut(&market).unwrap() += 200;
    c.world.economy.produced += 200;
    let before = c.region_totals().1;
    let meals = c.world.economy.stock[&market];
    let team = c
        .world
        .creator
        .depot
        .iter()
        .find(|v| v.body == Good::Wagon && !v.barge)
        .unwrap()
        .team
        .serial;
    let before_offer = c.encode()?;
    let mut charter = Charter {
        family: Some(u64::MAX),
        ..Default::default()
    };
    assert!(c.send_charter(to, false, charter).is_err());
    assert_eq!(c.encode()?, before_offer);
    let (invited, name) = c
        .charter_candidates(Charter::default())
        .pop()
        .ok_or("No volunteers")?;
    charter.family = Some(invited);
    assert!(c.preview_charter(to, false, charter)?.contains(&name));
    c.send_charter(to, false, charter)?;
    assert!(!c.world.economy.residents.contains_key(&invited));
    assert!(!c.world.creator.depot.iter().any(|v| v.team.serial == team));
    assert!(c.expedition_report(to).unwrap().contains("wagon"));
    assert_eq!(c.world.economy.stock[&market] + 6, meals);
    assert_eq!(c.region_totals().1, before);
    assert_eq!(c.settlement_population(), before - 1);

    c.restore(&c.encode()?)
        .map_err(|e| format!("After dispatch: {e}"))?;
    for _ in 0..8 {
        c.step();
    }
    c.enter_district(to)?;
    assert_eq!(c.world.creator.depot.len(), 1);
    assert_eq!(c.world.creator.depot[0].team.serial, team);
    let camp = c.world.camp.as_ref().unwrap();
    let id = *camp.people.keys().next().unwrap();
    assert_eq!(id, invited);
    assert_eq!(camp.people[&id].name, name);
    assert_eq!(camp.cargo.food, 5);
    assert_eq!(
        c.world.society.passport(999, 999, id).map,
        u64::from(from) + 1
    );

    c.restore(&c.encode()?)
        .map_err(|e| format!("After landing: {e}"))?;
    Ok(())
}
